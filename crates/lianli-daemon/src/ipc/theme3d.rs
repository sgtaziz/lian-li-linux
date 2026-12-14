use lianli_shared::ipc::IpcResponse;
use lianli_shared::theme3d::{
    list_themes, Theme3dLibrary, Theme3dManifest, Theme3dSlotSummary, Theme3dSummary,
};
use std::path::{Path, PathBuf};

pub fn list(library: &Path, user: bool) -> IpcResponse {
    let themes = list_themes(library)
        .into_iter()
        .map(|(folder, manifest)| summarize(folder, manifest))
        .collect();
    IpcResponse::ok(Theme3dLibrary {
        can_import: user && lianli_shared::theme3d::user_library().as_deref() == Some(library),
        folder: library.to_path_buf(),
        themes,
    })
}

fn summarize(folder: PathBuf, manifest: Theme3dManifest) -> Theme3dSummary {
    let preview_jpeg_base64 =
        lianli_shared::theme3d::read_regular(&folder.join(&manifest.preview), 96 * 1024)
            .map(|bytes| super::server::base64_encode(&bytes))
            .unwrap_or_default();
    Theme3dSummary {
        theme_json: folder.join("theme.json"),
        video_mp4: folder.join(&manifest.video_mp4),
        id: manifest.id,
        name: manifest.name,
        labels: manifest.labels,
        slots: manifest
            .slots
            .iter()
            .map(|slot| Theme3dSlotSummary {
                metric: slot.metric.clone(),
                has_bar: slot.bar.is_some(),
            })
            .collect(),
        preview_jpeg_base64,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lianli_shared::theme3d::library_folder;

    const MANIFEST: &str = r#"{"version":1,"id":"3D9tech","name":"3D9tech","fps":25.0,"video":"video.h264",
      "video_mp4":"video.mp4","preview":"preview.jpg","hide_ranges":[[150,308]],
      "labels":["CPULOAD","CPUTEMP"],"units":["PERCENT","C"],
      "slots":[{"metric":"CPULOAD","label_center":[940,349],"value_center":[860,349],"unit_center":[770,349]}]}"#;

    #[test]
    fn list_returns_library_and_empty_when_missing() {
        let config = tempfile::tempdir().unwrap();
        let library = library_folder(&config.path().join("config.json"));
        assert_eq!(library, config.path().join("3d-themes"));
        let expected_folder = serde_json::json!(library);
        let empty = list(&library, false);
        assert!(matches!(&empty, IpcResponse::Ok { data }
            if data == &serde_json::json!({"folder": expected_folder, "themes": [], "can_import": false})));

        let folder = library.join("3D9tech");
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("theme.json"), MANIFEST).unwrap();
        std::fs::write(folder.join("preview.jpg"), b"\xff\xd8x").unwrap();

        let IpcResponse::Ok { data } = list(&library, false) else {
            panic!("expected ok");
        };
        assert_eq!(data["folder"], expected_folder);
        let summaries = data["themes"].as_array().unwrap();
        assert_eq!(summaries.len(), 1);
        let summary = &summaries[0];
        assert_eq!(summary["id"], "3D9tech");
        assert_eq!(summary["preview_jpeg_base64"], "/9h4");
        assert!(summary["theme_json"]
            .as_str()
            .unwrap()
            .ends_with("3D9tech/theme.json"));
        assert!(summary["video_mp4"]
            .as_str()
            .unwrap()
            .ends_with("3D9tech/video.mp4"));
        assert_eq!(summary["slots"][0]["metric"], "CPULOAD");
        assert_eq!(summary["slots"][0]["has_bar"], false);
    }
}
