use crate::media_publication::Directory;
use crate::media_staging::CopyControl;
use anyhow::{ensure, Context, Result};
use lianli_shared::theme3d::{load_manifest, THEME3D_DIR_NAME};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::os::fd::AsRawFd;
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt};
use std::path::{Component, Path, PathBuf};

pub(crate) const STAGE: &str = "3d-themes";
pub(crate) const MAX_THEMES: usize = 16;
pub(crate) const MAX_FILES: usize = 2048;
pub(crate) const MAX_BYTES: u64 = 4 * 1024 * 1024 * 1024;
const MAX_THEME_BYTES: u64 = 1536 * 1024 * 1024;
const MAX_DEPTH: usize = 3;

pub(crate) struct SourceFile {
    pub theme: String,
    pub path: PathBuf,
    pub bytes: u64,
}

pub(crate) struct Staged {
    pub themes: Vec<String>,
    pub files: usize,
    pub bytes: u64,
    pub generation: String,
}

pub(crate) fn valid_id(id: &str) -> bool {
    (1..=128).contains(&id.len())
        && id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
}

fn valid_name(name: &str) -> bool {
    (1..=128).contains(&name.len())
        && !name.starts_with('.')
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b'.'))
}

pub(crate) fn valid_path(path: &Path) -> bool {
    let components: Vec<_> = path.components().collect();
    (1..=MAX_DEPTH).contains(&components.len())
        && components.iter().all(|component| {
            matches!(component, Component::Normal(name) if name.to_str().is_some_and(valid_name))
        })
}

pub(crate) fn referenced(config: &[u8]) -> BTreeSet<String> {
    serde_json::from_slice::<lianli_shared::config::AppConfig>(config)
        .map(|config| {
            config
                .lcds
                .iter()
                .filter_map(|lcd| lcd.theme3d_settings())
                .map(|settings| settings.theme.clone())
                .filter(|theme| valid_id(theme))
                .collect()
        })
        .unwrap_or_default()
}

fn required_files(theme: &Path) -> Result<[String; 4]> {
    let manifest = load_manifest(&theme.join("theme.json"))?;
    Ok([
        "theme.json".into(),
        manifest.video,
        manifest.video_mp4,
        manifest.preview,
    ])
}

fn list(theme: &Path) -> Result<Vec<(PathBuf, u64)>> {
    ensure!(
        fs::symlink_metadata(theme)?.is_dir(),
        "3D theme is not a directory"
    );
    let required = required_files(theme)?;
    let mut files = Vec::new();
    let mut pending = vec![PathBuf::new()];
    while let Some(relative) = pending.pop() {
        for entry in fs::read_dir(theme.join(&relative))? {
            let entry = entry?;
            let path = relative.join(entry.file_name());
            ensure!(valid_path(&path), "Unexpected 3D theme entry");
            let metadata = fs::symlink_metadata(entry.path())?;
            if metadata.is_dir() && path.components().count() < MAX_DEPTH {
                pending.push(path);
            } else {
                ensure!(metadata.is_file(), "3D themes may only hold regular files");
                files.push((path, metadata.len()));
            }
            ensure!(files.len() <= MAX_FILES, "3D theme has too many files");
        }
    }
    ensure!(
        files.iter().map(|(_, bytes)| bytes).sum::<u64>() <= MAX_THEME_BYTES,
        "3D theme exceeds its transfer size limit"
    );
    for name in required {
        ensure!(
            files.iter().any(|(path, _)| path == Path::new(&name)),
            "3D theme is missing {name}"
        );
    }
    files.sort();
    Ok(files)
}

// Themes that fail to load stay behind; their entries then play the video without readings.
pub(crate) fn collect(library: &Path, themes: &BTreeSet<String>) -> Vec<SourceFile> {
    let mut collected = Vec::new();
    let mut bytes = 0u64;
    for theme in themes.iter().take(MAX_THEMES) {
        let Ok(files) = list(&library.join(theme)) else {
            tracing::warn!(theme, "3D theme is not transferred because it is invalid");
            continue;
        };
        let size: u64 = files.iter().map(|(_, size)| size).sum();
        if collected.len() + files.len() > MAX_FILES || bytes + size > MAX_BYTES {
            tracing::warn!(
                theme,
                "3D theme is not transferred because the budget is full"
            );
            continue;
        }
        bytes += size;
        collected.extend(files.into_iter().map(|(path, bytes)| SourceFile {
            theme: theme.clone(),
            path,
            bytes,
        }));
    }
    collected
}

pub(crate) fn open_source(library: &Path, file: &SourceFile) -> Result<File> {
    let opened = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK | libc::O_CLOEXEC)
        .open(library.join(&file.theme).join(&file.path))?;
    let metadata = opened.metadata()?;
    ensure!(
        metadata.is_file() && metadata.len() == file.bytes,
        "3D theme file changed during transfer"
    );
    Ok(opened)
}

pub(crate) struct Staging {
    root: PathBuf,
    themes: BTreeMap<String, u64>,
    files: usize,
    bytes: u64,
}

impl Staging {
    pub fn new(stage: &Path) -> Self {
        Self {
            root: stage.join(STAGE),
            themes: BTreeMap::new(),
            files: 0,
            bytes: 0,
        }
    }

    pub fn add(
        &mut self,
        theme: &str,
        path: &Path,
        bytes: u64,
        source: &File,
        control: &CopyControl,
    ) -> Result<()> {
        ensure!(
            valid_id(theme) && valid_path(path),
            "Invalid 3D theme transfer path"
        );
        let theme_bytes = self.themes.get(theme).copied().unwrap_or(0);
        ensure!(
            (self.themes.contains_key(theme) || self.themes.len() < MAX_THEMES)
                && self.files < MAX_FILES
                && bytes <= MAX_THEME_BYTES - theme_bytes
                && bytes <= MAX_BYTES - self.bytes,
            "3D themes exceed their transfer budget"
        );
        let metadata = source.metadata()?;
        ensure!(
            metadata.is_file() && metadata.len() == bytes,
            "Transferred 3D theme file has an unexpected size"
        );
        let target = self.root.join(theme).join(path);
        fs::DirBuilder::new()
            .mode(0o700)
            .recursive(true)
            .create(target.parent().context("Invalid 3D theme path")?)?;
        let mut output = OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .custom_flags(libc::O_NOFOLLOW | libc::O_CLOEXEC)
            .open(&target)?;
        let mut input = source.take(bytes + 1);
        let mut buffer = vec![0; 1024 * 1024];
        let mut copied = 0u64;
        loop {
            control.check()?;
            let read = input.read(&mut buffer)?;
            if read == 0 {
                break;
            }
            copied += read as u64;
            ensure!(copied <= bytes, "Transferred 3D theme file grew");
            output.write_all(&buffer[..read])?;
        }
        ensure!(copied == bytes, "Transferred 3D theme file was truncated");
        output.sync_all()?;
        self.themes.insert(theme.into(), theme_bytes + bytes);
        self.files += 1;
        self.bytes += bytes;
        Ok(())
    }

    pub fn finish(self) -> Result<Option<Staged>> {
        if self.themes.is_empty() {
            return Ok(None);
        }
        for theme in self.themes.keys() {
            let directory = self.root.join(theme);
            for name in required_files(&directory)
                .with_context(|| format!("Transferred 3D theme {theme} is invalid"))?
            {
                ensure!(
                    fs::symlink_metadata(directory.join(&name))?.is_file(),
                    "Transferred 3D theme {theme} is missing {name}"
                );
            }
        }
        Ok(Some(Staged {
            themes: self.themes.into_keys().collect(),
            files: self.files,
            bytes: self.bytes,
            generation: fingerprint(&self.root)?,
        }))
    }
}

pub(crate) fn fingerprint(root: &Path) -> Result<String> {
    let mut hash = Sha256::new();
    hash.update(b"lianli-theme-identity-v1\0");
    let mut pending = vec![PathBuf::new()];
    let mut entries = 0usize;
    while let Some(relative) = pending.pop() {
        let mut names: Vec<_> = fs::read_dir(root.join(&relative))?
            .map(|entry| entry.map(|entry| entry.file_name()))
            .collect::<std::io::Result<_>>()?;
        names.sort();
        for name in names {
            entries += 1;
            ensure!(
                entries <= MAX_FILES + 512,
                "Staged 3D themes have too many entries"
            );
            let path = relative.join(name);
            let metadata = fs::symlink_metadata(root.join(&path))?;
            ensure!(
                metadata.is_dir() || metadata.is_file(),
                "Staged 3D themes may only hold directories and regular files"
            );
            let bytes = path.as_os_str().as_encoded_bytes();
            hash.update((bytes.len() as u64).to_le_bytes());
            hash.update(bytes);
            for value in [
                metadata.ino(),
                metadata.len(),
                u64::from(metadata.uid()),
                u64::from(metadata.mode()),
                metadata.mtime() as u64,
                metadata.mtime_nsec() as u64,
                metadata.ctime() as u64,
                metadata.ctime_nsec() as u64,
            ] {
                hash.update(value.to_le_bytes());
            }
            if metadata.is_dir() {
                pending.push(path);
            }
        }
    }
    Ok(format!("{:x}", hash.finalize()))
}

// Add-only: an existing destination theme wins and a repeated call changes nothing.
pub(crate) fn publish(root: &Directory, stage: &Directory, themes: &[String]) -> Result<()> {
    match fs::symlink_metadata(stage.path().join(STAGE)) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error.into()),
        Ok(_) => {}
    }
    let staged = stage.child(STAGE, false)?;
    let library = root.child(THEME3D_DIR_NAME, true)?;
    for theme in themes {
        ensure!(valid_id(theme), "Invalid staged 3D theme name");
        match fs::symlink_metadata(staged.path().join(theme)) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => return Err(error.into()),
            Ok(metadata) => ensure!(metadata.is_dir(), "Staged 3D theme is not a directory"),
        }
        let name = std::ffi::CString::new(theme.as_bytes())?;
        let renamed = unsafe {
            libc::renameat2(
                staged.0.as_raw_fd(),
                name.as_ptr(),
                library.0.as_raw_fd(),
                name.as_ptr(),
                libc::RENAME_NOREPLACE,
            )
        };
        if renamed != 0 {
            let error = std::io::Error::last_os_error();
            ensure!(
                error.kind() == std::io::ErrorKind::AlreadyExists,
                "Publishing 3D theme {theme}: {error}"
            );
        }
    }
    library.0.sync_all()?;
    staged.0.sync_all()?;
    Ok(())
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::time::Duration;

    const MANIFEST: &str = r#"{"version":1,"id":"sample","name":"Sample","fps":25,
        "video":"video.h264","video_mp4":"video.mp4","preview":"preview.jpg",
        "labels":[],"units":[],"slots":[]}"#;

    pub(crate) fn write_theme(library: &Path, theme: &str) {
        let directory = library.join(theme);
        fs::create_dir_all(directory.join("sprites/label")).unwrap();
        fs::write(directory.join("theme.json"), MANIFEST).unwrap();
        for name in [
            "video.h264",
            "video.mp4",
            "preview.jpg",
            "sprites/label/CPU.png",
        ] {
            fs::write(directory.join(name), name).unwrap();
        }
    }

    fn stage(staging: &mut Staging, library: &Path, theme: &str) -> Result<()> {
        let control = CopyControl::new(Duration::from_secs(5));
        let themes = BTreeSet::from([theme.to_string()]);
        for file in collect(library, &themes) {
            let source = open_source(library, &file)?;
            staging.add(&file.theme, &file.path, file.bytes, &source, &control)?;
        }
        Ok(())
    }

    #[test]
    fn only_referenced_video_entries_name_themes() {
        let config = br#"{"lcds":[
            {"index":0,"type":"video","path":"a.mp4","theme3d":{"theme":"3Dtech"}},
            {"index":1,"type":"image","path":"b.png","theme3d":{"theme":"3Dstale"}},
            {"index":2,"type":"video","path":"c.mp4","theme3d":{"theme":"../escape"}}
        ]}"#;
        assert_eq!(referenced(config), BTreeSet::from(["3Dtech".to_string()]));
        assert!(referenced(b"not json").is_empty());
    }

    #[test]
    fn staging_copies_nested_files_and_rejects_oversize_or_unsafe_input() {
        let root = tempfile::tempdir().unwrap();
        let library = root.path().join("library");
        write_theme(&library, "sample");
        let mut staging = Staging::new(&root.path().join("stage"));
        stage(&mut staging, &library, "sample").unwrap();
        let control = CopyControl::new(Duration::from_secs(5));
        let source = File::open(library.join("sample/theme.json")).unwrap();
        let size = source.metadata().unwrap().len();
        assert!(staging
            .add("sample", Path::new("../x"), size, &source, &control)
            .is_err());
        assert!(staging
            .add(
                "sample",
                Path::new("extra.json"),
                size + 1,
                &source,
                &control
            )
            .is_err());
        assert!(staging
            .add(
                "sample",
                Path::new("big"),
                MAX_THEME_BYTES + 1,
                &source,
                &control
            )
            .is_err());
        let staged = staging.finish().unwrap().unwrap();
        assert_eq!(staged.themes, ["sample"]);
        assert_eq!(staged.files, 5);
        assert_eq!(
            fs::read(
                root.path()
                    .join("stage/3d-themes/sample/sprites/label/CPU.png")
            )
            .unwrap(),
            b"sprites/label/CPU.png"
        );
    }

    #[test]
    fn malformed_manifests_are_neither_sent_nor_accepted() {
        let root = tempfile::tempdir().unwrap();
        let library = root.path().join("library");
        write_theme(&library, "sample");
        fs::write(library.join("sample/theme.json"), r#"{"version":1}"#).unwrap();
        let themes = BTreeSet::from(["sample".to_string()]);
        assert!(collect(&library, &themes).is_empty());

        let mut staging = Staging::new(&root.path().join("stage"));
        let control = CopyControl::new(Duration::from_secs(5));
        let source = File::open(library.join("sample/theme.json")).unwrap();
        let size = source.metadata().unwrap().len();
        staging
            .add("sample", Path::new("theme.json"), size, &source, &control)
            .unwrap();
        assert!(staging.finish().is_err());
    }

    #[test]
    fn publish_skips_existing_destination_themes_and_repeats_safely() {
        let root = tempfile::tempdir().unwrap();
        let library = root.path().join("library");
        write_theme(&library, "fresh");
        write_theme(&library, "kept");
        let state = root.path().join("state");
        fs::DirBuilder::new().mode(0o700).create(&state).unwrap();
        let stage_path = state.join("prep");
        fs::DirBuilder::new()
            .mode(0o700)
            .create(&stage_path)
            .unwrap();
        let mut staging = Staging::new(&stage_path);
        stage(&mut staging, &library, "fresh").unwrap();
        stage(&mut staging, &library, "kept").unwrap();
        let staged = staging.finish().unwrap().unwrap();
        assert_eq!(
            fingerprint(&stage_path.join(STAGE)).unwrap(),
            staged.generation
        );
        let destination = state.join(THEME3D_DIR_NAME).join("kept");
        fs::create_dir_all(&destination).unwrap();
        fs::write(destination.join("theme.json"), b"original").unwrap();

        let root_dir = Directory::open(&state).unwrap();
        let stage_dir = root_dir.child("prep", false).unwrap();
        for _ in 0..2 {
            publish(&root_dir, &stage_dir, &staged.themes).unwrap();
            assert!(state
                .join("3d-themes/fresh/sprites/label/CPU.png")
                .is_file());
            assert_eq!(
                fs::read(destination.join("theme.json")).unwrap(),
                b"original"
            );
        }
        assert!(!stage_path.join("3d-themes/fresh").exists());
        assert!(stage_path.join("3d-themes/kept").is_dir());
        let empty = state.join("empty");
        fs::DirBuilder::new().mode(0o700).create(&empty).unwrap();
        publish(
            &root_dir,
            &root_dir.child("empty", false).unwrap(),
            &staged.themes,
        )
        .unwrap();
    }
}
