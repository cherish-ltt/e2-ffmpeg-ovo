//! 使用真实 FFmpeg 生成的短视频验证核心用例。

use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

use e2_ffmpeg_ovo_lib::application::use_cases::OperationRunner;
use e2_ffmpeg_ovo_lib::domain::models::{ConvertConfig, MediaKind, OperationRequest, TrimConfig};
use e2_ffmpeg_ovo_lib::domain::traits::FFmpegRuntime;
use e2_ffmpeg_ovo_lib::infrastructure::ffmpeg_runtime::FfmpegRuntime;

fn generate_source(runtime: &FfmpegRuntime, path: &Path) {
    let args = vec![
        "-f".into(),
        "lavfi".into(),
        "-i".into(),
        "color=c=blue:s=160x90:d=2".into(),
        "-f".into(),
        "lavfi".into(),
        "-i".into(),
        "sine=frequency=440:duration=2".into(),
        "-c:v".into(),
        "libx264".into(),
        "-preset".into(),
        "ultrafast".into(),
        "-c:a".into(),
        "aac".into(),
        path.to_string_lossy().into_owned(),
    ];
    runtime.run(&args).expect("生成测试媒体失败");
}

#[test]
fn 真实媒体转换与剪辑() {
    let dir = tempfile::tempdir().expect("创建临时目录失败");
    let input = dir.path().join("input.mp4");
    let converted = dir.path().join("converted.mkv");
    let trimmed = dir.path().join("trim.mp4");
    let runtime = FfmpegRuntime::detect().expect("检测 FFmpeg 失败");
    generate_source(&runtime, &input);

    let info = runtime.probe(&input).expect("探测失败");
    assert!(info
        .streams
        .iter()
        .any(|stream| stream.kind == MediaKind::Video));

    let request = OperationRequest::Convert {
        input: input.to_string_lossy().into_owned(),
        output: converted.to_string_lossy().into_owned(),
        config: ConvertConfig {
            container: "mkv".into(),
            video_bitrate_kbps: 1200,
            audio_bitrate_kbps: 128,
            ..ConvertConfig::default()
        },
    };
    let runner = OperationRunner::new(Arc::new(runtime.clone()));
    let mut progress = |_percent: u8, _stage: &str| {};
    runner
        .execute(&request, &mut progress, &AtomicBool::new(false))
        .expect("转换失败");
    assert!(converted.exists());

    let trim_request = OperationRequest::Trim {
        config: TrimConfig {
            input: input.to_string_lossy().into_owned(),
            output_dir: dir.path().to_string_lossy().into_owned(),
            segments: vec![e2_ffmpeg_ovo_lib::domain::models::TrimSegment {
                start_secs: 0.2,
                duration_secs: 1.0,
                output_name: "trim.mp4".into(),
            }],
            lossless: false,
        },
    };
    runner
        .execute(&trim_request, &mut progress, &AtomicBool::new(false))
        .expect("剪辑失败");
    assert!(trimmed.exists());

    let trimmed_info = runtime.probe(&trimmed).expect("探测剪辑结果失败");
    assert!(trimmed_info.duration_secs.unwrap_or(0.0) > 0.5);
}

#[test]
fn 截图与元数据编辑可执行() {
    let dir = tempfile::tempdir().expect("创建临时目录失败");
    let input = dir.path().join("input.mp4");
    let screenshot = dir.path().join("frame.png");
    let tagged = dir.path().join("tagged.mp4");
    let runtime = FfmpegRuntime::detect().expect("检测 FFmpeg 失败");
    generate_source(&runtime, &input);

    let screenshot_request = OperationRequest::Advanced {
        config: e2_ffmpeg_ovo_lib::domain::models::AdvancedConfig {
            input: input.to_string_lossy().into_owned(),
            output: screenshot.to_string_lossy().into_owned(),
            time_secs: 1.0,
            ..e2_ffmpeg_ovo_lib::domain::models::AdvancedConfig::default()
        },
    };
    let runner = OperationRunner::new(Arc::new(runtime.clone()));
    let mut progress = |_percent: u8, _stage: &str| {};
    runner
        .execute(&screenshot_request, &mut progress, &AtomicBool::new(false))
        .expect("截图失败");
    assert!(screenshot.exists());

    let metadata_request = OperationRequest::Metadata {
        input: input.to_string_lossy().into_owned(),
        output: tagged.to_string_lossy().into_owned(),
        edits: e2_ffmpeg_ovo_lib::domain::models::MetadataEdit {
            title: Some("集成测试".into()),
            ..Default::default()
        },
        clear_metadata: false,
    };
    runner
        .execute(&metadata_request, &mut progress, &AtomicBool::new(false))
        .expect("元数据编辑失败");
    let tagged_info = runtime.probe(&tagged).expect("探测标签失败");
    assert_eq!(
        tagged_info.tags.get("title").map(String::as_str),
        Some("集成测试")
    );
}
