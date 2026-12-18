mod layout;
mod nrbf;

use crate::video::process::{ENCODE_TIMEOUT, PROBE_TIMEOUT};
use crate::PreparationControl;
use anyhow::{ensure, Context, Result};
use lianli_shared::media::{decrypt_lgbl, is_lgbl};
use lianli_shared::theme3d::load_manifest;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

const MAX_VIDEO: u64 = 512 * 1024 * 1024;
const MAX_THEMES: usize = 64;

#[derive(Default, Debug)]
pub struct ImportReport {
    pub imported: usize,
    pub skipped: usize,
    pub failed: usize,
}

fn files(folder: &Path, extension: &str) -> Result<Vec<PathBuf>> {
    ensure!(
        folder.symlink_metadata()?.is_dir(),
        "Expected a theme source folder"
    );
    let mut files = Vec::new();
    for (index, entry) in fs::read_dir(folder)?.enumerate() {
        ensure!(index < 4096, "Too many files in theme source folder");
        let entry = entry?;
        let path = entry.path();
        if entry.file_type()?.is_file()
            && path
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case(extension))
            && path
                .file_stem()
                .is_some_and(|id| id.as_encoded_bytes().starts_with(b"3D"))
        {
            files.push(path);
        }
    }
    files.sort();
    Ok(files)
}

// Templates can name unrelated generic videos, so never follow their embedded path.
fn matching_video<'a>(id: &str, videos: &'a [PathBuf]) -> Option<&'a Path> {
    let prefix = format!("{}_", id.to_ascii_lowercase());
    videos
        .iter()
        .find(|video| {
            video
                .file_stem()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.to_ascii_lowercase().starts_with(&prefix))
        })
        .map(PathBuf::as_path)
}

fn copy_video(source: &Path, target: &Path, remaining: &mut u64) -> Result<()> {
    let mut file = lianli_shared::media::open_regular_file(source)?;
    let info = file.metadata()?;
    ensure!(
        (2048..=MAX_VIDEO.min(*remaining)).contains(&info.len()),
        "Invalid theme video size"
    );
    *remaining -= info.len();
    // Only the first 2 KiB of an LGBL theme video are obfuscated.
    let mut header = [0; 2048];
    file.read_exact(&mut header)?;
    if is_lgbl(&header) {
        let decoded = decrypt_lgbl(&header);
        header.copy_from_slice(&decoded);
    }
    ensure!(
        header.starts_with(&[0, 0, 0, 1]),
        "Expected an Annex B H.264 stream"
    );
    let mut output = File::create_new(target)?;
    output.write_all(&header)?;
    let tail = info.len() - header.len() as u64;
    ensure!(
        std::io::copy(&mut file.take(tail), &mut output)? == tail,
        "Truncated theme video"
    );
    Ok(())
}

fn prepare_video(dir: &Path, fps: f32, control: &PreparationControl) -> Result<()> {
    let mut probe = Command::new("ffprobe");
    probe.current_dir(dir).args([
        "-v",
        "error",
        "-max_alloc",
        "67108864",
        "-max_pixels",
        "4194304",
        "-threads",
        "1",
        "-f",
        "h264",
        "-show_entries",
        "stream=width,height,pix_fmt",
        "-of",
        "json",
        "video.h264",
    ]);
    let output = control.output(probe, PROBE_TIMEOUT)?;
    ensure!(output.status.success(), "Could not read H.264 metadata");
    let metadata: serde_json::Value = serde_json::from_slice(&output.stdout)?;
    let stream = &metadata["streams"][0];
    ensure!(
        stream["width"] == 1080 && stream["height"] == 2288 && stream["pix_fmt"] == "yuv420p",
        "Unsupported Curve video format"
    );

    let run = |args: &[&str]| -> Result<()> {
        let mut cmd = Command::new("ffmpeg");
        cmd.current_dir(dir)
            .args([
                "-nostdin",
                "-n",
                "-v",
                "error",
                "-xerror",
                "-max_alloc",
                "67108864",
                "-max_pixels",
                "4194304",
                "-threads",
                "2",
                "-protocol_whitelist",
                "file",
            ])
            .args(args);
        let output = control.output(cmd, ENCODE_TIMEOUT)?;
        ensure!(
            output.status.success(),
            "Could not prepare the theme with FFmpeg"
        );
        Ok(())
    };
    run(&[
        "-r",
        &fps.to_string(),
        "-f",
        "h264",
        "-i",
        "video.h264",
        "-c",
        "copy",
        "video.mp4",
    ])?;
    run(&[
        "-ss",
        "2",
        "-i",
        "video.mp4",
        "-frames:v",
        "1",
        "-vf",
        "transpose=cclock,scale=572:270",
        "preview.jpg",
    ])?;
    ensure!(
        dir.join("preview.jpg").is_file(),
        "Could not generate the theme preview"
    );
    Ok(())
}

fn add_theme(
    template: &Path,
    id: &str,
    video: &Path,
    library: &Path,
    remaining: &mut u64,
    control: &PreparationControl,
) -> Result<()> {
    let stage = tempfile::Builder::new()
        .prefix(".import-")
        .permissions(fs::Permissions::from_mode(0o700))
        .tempdir_in(library)?;
    let manifest = layout::convert(template, stage.path(), id)?;
    let json = stage.path().join("theme.json");
    fs::write(&json, serde_json::to_vec_pretty(&manifest)?)?;
    load_manifest(&json)?;
    copy_video(video, &stage.path().join("video.h264"), remaining)?;
    prepare_video(stage.path(), manifest.fps, control)?;
    let dest = library.join(id);
    ensure!(!dest.try_exists()?, "Theme already exists");
    fs::rename(stage.path(), dest)?;
    Ok(())
}

pub fn import(source: &Path, library: &Path, control: &PreparationControl) -> Result<ImportReport> {
    let templates = files(&source.join("template"), "template")
        .context("Choose the hydroshift-ii-oled-curve folder")?;
    ensure!(
        (1..=MAX_THEMES).contains(&templates.len()),
        "Expected 1 to 64 Curve templates"
    );
    let videos = files(&source.join("video"), "h264")?;
    ensure!(!videos.is_empty(), "No Curve videos found");
    fs::create_dir_all(library)?;
    ensure!(
        library.symlink_metadata()?.is_dir(),
        "Expected a local theme library"
    );
    let mut report = ImportReport::default();
    let mut remaining = 2 * 1024 * 1024 * 1024;
    let count = lianli_shared::theme3d::list_themes(library).len();
    for template in templates {
        let control = control.next_asset();
        control.check()?;
        let Some(id) = template
            .file_stem()
            .and_then(|stem| stem.to_str())
            .filter(|id| {
                id.len() <= 128
                    && id
                        .bytes()
                        .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-'))
            })
        else {
            report.failed += 1;
            continue;
        };
        let Some(video) = matching_video(id, &videos) else {
            report.skipped += 1;
            continue;
        };
        if library.join(id).try_exists()? {
            report.skipped += 1;
            continue;
        }
        if count + report.imported >= MAX_THEMES {
            report.failed += 1;
            continue;
        }
        match add_theme(&template, id, video, library, &mut remaining, &control) {
            Ok(()) => report.imported += 1,
            Err(error) => {
                tracing::warn!(theme = id, "Curve theme import failed: {error:#}");
                report.failed += 1;
            }
        }
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn video_selection_requires_the_exact_theme_prefix() {
        let videos = ["2.h264", "3D2pirate_a.h264", "3DFLOWER_b.h264"].map(PathBuf::from);
        assert_eq!(matching_video("3D2", &videos), None);
        assert_eq!(
            matching_video("3Dflower", &videos),
            Some(videos[2].as_path())
        );
    }

    #[test]
    fn import_decodes_only_the_header_and_leaves_plain_streams_unchanged() {
        let tmp = tempfile::tempdir().unwrap();
        let input = tmp.path().join("source");
        let mut plain = vec![0x56; 2057];
        plain[..4].copy_from_slice(&[0, 0, 0, 1]);
        let mut encrypted = decrypt_lgbl(&plain[..2048]);
        encrypted.extend_from_slice(&plain[2048..]);
        for (n, data) in [&plain, &encrypted].into_iter().enumerate() {
            fs::write(&input, data).unwrap();
            let dest = tmp.path().join(n.to_string());
            let mut budget = plain.len() as u64;
            copy_video(&input, &dest, &mut budget).unwrap();
            assert_eq!(fs::read(&dest).unwrap(), plain);
            assert_eq!(budget, 0);
        }
    }

    fn run(source: &Path, library: &Path) -> Result<ImportReport> {
        import(source, library, &PreparationControl::new(false))
    }

    fn broken_source(source: &Path, library: &Path) {
        fs::create_dir(source.join("template")).unwrap();
        fs::create_dir(source.join("video")).unwrap();
        for id in ["3Da", "3Db"] {
            fs::write(source.join(format!("template/{id}.template")), b"broken").unwrap();
            fs::write(source.join(format!("video/{id}_x.h264")), b"broken").unwrap();
        }
        fs::create_dir_all(library.join("3Da")).unwrap();
        fs::write(library.join("3Da/original"), b"keep").unwrap();
    }

    #[test]
    fn invalid_input_leaves_existing_themes_and_no_partial_imports() {
        let tmp = tempfile::tempdir().unwrap();
        let source = tmp.path();
        let library = source.join("out");
        assert!(run(source, &library).is_err());
        assert!(!library.exists());
        broken_source(source, &library);
        let result = run(source, &library).unwrap();
        assert_eq!((result.imported, result.skipped, result.failed), (0, 1, 1));
        assert_eq!(fs::read(library.join("3Da/original")).unwrap(), b"keep");
        assert_eq!(fs::read_dir(&library).unwrap().count(), 1);
    }

    #[test]
    fn cancelled_import_stops_without_touching_the_library() {
        let tmp = tempfile::tempdir().unwrap();
        let library = tmp.path().join("out");
        broken_source(tmp.path(), &library);
        let control = PreparationControl::new(false);
        control.cancel();
        assert!(import(tmp.path(), &library, &control).is_err());
        assert_eq!(fs::read(library.join("3Da/original")).unwrap(), b"keep");
        assert_eq!(fs::read_dir(&library).unwrap().count(), 1);
    }

    #[test]
    #[ignore = "requires HS2_THEME_SOURCE_DIR and FFmpeg"]
    fn imports_curve_library_without_overwriting_existing_files() {
        let root = tempfile::tempdir().unwrap();
        let source = PathBuf::from(std::env::var_os("HS2_THEME_SOURCE_DIR").unwrap());
        let result = run(&source, root.path()).unwrap();
        assert!(result.imported > 0 && result.failed == 0, "{result:?}");
        let themes = lianli_shared::theme3d::list_themes(root.path());
        assert_eq!(themes.len(), result.imported);
        for (dir, manifest) in themes {
            crate::Theme3dAsset::load(&dir.join("theme.json"), None, &[]).unwrap();
            assert_eq!(dir.metadata().unwrap().permissions().mode() & 0o077, 0);
            assert!(dir.join(manifest.video_mp4).is_file());
            assert!(dir.join(manifest.preview).is_file());
        }
        let again = run(&source, root.path()).unwrap();
        assert_eq!((again.imported, again.failed), (0, 0));
        assert_eq!(again.skipped, result.imported + result.skipped);
    }
}
