//! Configs written by this build must still load in v1.3.5. Its `MediaType`
//! has no 3D theme variant, and an unknown type fails the whole file.

use lianli_shared::config::LcdConfig;
use serde::Deserialize;
use serde_json::json;
use std::path::PathBuf;

#[derive(Debug, PartialEq, Deserialize)]
#[serde(rename_all = "lowercase")]
enum ReleasedMediaType {
    Image,
    Video,
    Color,
    Gif,
    Sensor,
    Doublegauge,
    Cooler,
    Custom,
}

#[derive(Debug, Deserialize)]
struct ReleasedLcd {
    #[serde(rename = "type")]
    media_type: ReleasedMediaType,
    path: Option<PathBuf>,
}

#[derive(Debug, Deserialize)]
struct ReleasedConfig {
    lcds: Vec<ReleasedLcd>,
}

#[test]
fn theme3d_entry_reads_as_a_video_in_the_released_schema() {
    let entry: LcdConfig = serde_json::from_value(json!({
        "index": 0, "type": "video", "path": "/library/3D9tech/video.mp4",
        "theme3d": {"theme": "3D9tech", "slots": [{"metric": "CPUTEMP", "source": null, "bar_max": null}]}
    }))
    .unwrap();
    let written = json!({"lcds": [entry]});
    let config: ReleasedConfig = serde_json::from_value(written).unwrap();
    let lcd = &config.lcds[0];
    assert_eq!(lcd.media_type, ReleasedMediaType::Video);
    assert!(lcd.path.as_ref().unwrap().ends_with("video.mp4"));
}
