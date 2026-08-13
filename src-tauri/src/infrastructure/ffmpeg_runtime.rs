//! 基于 FFmpeg 可执行文件的运行时适配器。

#[cfg(target_os = "linux")]
use std::fs::File;
#[cfg(target_os = "linux")]
use std::io::Write;
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
#[cfg(target_os = "linux")]
use std::sync::Mutex;

use serde_json::Value;
use tracing::{debug, info, warn};

use crate::domain::error::AppError;
use crate::domain::models::{MediaInfo, MediaKind, RuntimeInfo, StreamInfo};
use crate::domain::traits::{FFmpegRuntime, ProgressCallback};

#[cfg(target_os = "linux")]
static EXTRACT_LOCK: Mutex<()> = Mutex::new(());

/// FFmpeg 运行时，优先使用项目内置包，缺失时回退到系统命令。
#[derive(Clone)]
pub struct FfmpegRuntime {
    ffmpeg_bin: PathBuf,
    ffprobe_bin: PathBuf,
    version: String,
    source: String,
    hardware_accel: Vec<String>,
}

impl FfmpegRuntime {
    /// 自动检测并构造运行时。
    pub fn detect() -> Result<Self, AppError> {
        let resource_dir = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        Self::detect_with_resource_dir(&resource_dir)
    }

    /// 基于 Tauri 资源目录自动检测并构造运行时。
    pub fn detect_with_resource_dir(resource_dir: &Path) -> Result<Self, AppError> {
        if let Some(bundled) = locate_bundled_runtime(resource_dir)? {
            info!("使用内置 FFmpeg: {}", bundled.0.display());
            match version_of(&bundled.0, &bundled.1) {
                Ok(version) => {
                    return Ok(Self {
                        ffmpeg_bin: bundled.0.clone(),
                        ffprobe_bin: bundled.1.clone(),
                        version,
                        source: "bundled".into(),
                        hardware_accel: detect_hardware_accel(&bundled.0),
                    });
                }
                Err(err) => {
                    warn!("内置 FFmpeg 校验失败，清理后回退系统命令: {err}");
                    let _ = std::fs::remove_file(&bundled.0);
                    let _ = std::fs::remove_file(&bundled.1);
                }
            }
        }

        let ffmpeg_bin = PathBuf::from("ffmpeg");
        let ffprobe_bin = PathBuf::from("ffprobe");
        let version = version_of(&ffmpeg_bin, &ffprobe_bin)?;
        info!("使用系统 FFmpeg: {}", version);
        Ok(Self {
            ffmpeg_bin: ffmpeg_bin.clone(),
            ffprobe_bin: ffprobe_bin.clone(),
            version,
            source: "system".into(),
            hardware_accel: detect_hardware_accel(&ffmpeg_bin),
        })
    }

    pub fn info(&self) -> RuntimeInfo {
        RuntimeInfo {
            ffmpeg_path: self.ffmpeg_bin.to_string_lossy().into_owned(),
            ffprobe_path: self.ffprobe_bin.to_string_lossy().into_owned(),
            version: self.version.clone(),
            source: self.source.clone(),
            hardware_accel: self.hardware_accel.clone(),
        }
    }
}

impl FFmpegRuntime for FfmpegRuntime {
    fn probe(&self, path: &Path) -> Result<MediaInfo, AppError> {
        debug!("探测媒体信息: {}", path.display());
        let output = Command::new(&self.ffprobe_bin)
            .arg("-v")
            .arg("error")
            .arg("-print_format")
            .arg("json")
            .arg("-show_format")
            .arg("-show_streams")
            .arg(path)
            .output()?;
        if !output.status.success() {
            return Err(AppError::Ffmpeg(stderr_message(&output.stderr)));
        }
        parse_probe_json(path, &output.stdout)
    }

    fn run(&self, args: &[String]) -> Result<std::process::Output, AppError> {
        info!("执行 FFmpeg 命令，参数数量: {}", args.len());
        let mut command = Command::new(&self.ffmpeg_bin);
        command
            .arg("-hide_banner")
            .arg("-nostdin")
            .arg("-y")
            .args(args);
        let output = command.output()?;
        if !output.status.success() {
            return Err(AppError::Ffmpeg(stderr_message(&output.stderr)));
        }
        Ok(output)
    }

    fn run_with_progress(
        &self,
        args: &[String],
        duration_hint: Option<f64>,
        on_progress: &mut ProgressCallback,
        cancelled: &AtomicBool,
    ) -> Result<(), AppError> {
        let mut command = Command::new(&self.ffmpeg_bin);
        command
            .arg("-hide_banner")
            .arg("-nostdin")
            .arg("-y")
            .arg("-progress")
            .arg("pipe:1")
            .arg("-nostats")
            .args(args)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());

        let mut child = command.spawn()?;
        let stderr = child.stderr.take().expect("stderr 已启用");
        let stderr_thread = std::thread::spawn(move || {
            let mut buffer = String::new();
            let _ = BufReader::new(stderr).read_to_string(&mut buffer);
            buffer
        });
        let stdout = child.stdout.take().expect("stdout 已启用");
        let mut reader = BufReader::new(stdout);
        let mut line = String::new();
        let mut last_percent = 0u8;

        loop {
            line.clear();
            let read = reader.read_line(&mut line)?;
            if read == 0 {
                break;
            }
            if cancelled.load(Ordering::Relaxed) {
                let _ = child.kill();
                let _ = child.wait();
                return Err(AppError::TaskCancelled);
            }
            let trimmed = line.trim();
            if let Some(value) = trimmed.strip_prefix("out_time_us=") {
                if let Ok(micros) = value.parse::<f64>() {
                    if let Some(hint) = duration_hint.filter(|value| *value > 0.0) {
                        let percent =
                            ((micros / 1_000_000.0 / hint) * 100.0).clamp(0.0, 100.0) as u8;
                        if percent != last_percent {
                            on_progress(percent, "编码中");
                            last_percent = percent;
                        }
                    }
                }
            } else if let Some(value) = trimmed.strip_prefix("out_time_ms=") {
                if let Ok(millis) = value.parse::<f64>() {
                    if let Some(hint) = duration_hint.filter(|value| *value > 0.0) {
                        let percent = ((millis / 1000.0 / hint) * 100.0).clamp(0.0, 100.0) as u8;
                        if percent != last_percent {
                            on_progress(percent, "编码中");
                            last_percent = percent;
                        }
                    }
                }
            } else if trimmed == "progress=end" {
                on_progress(100, "收尾中");
            }
        }

        let status = child.wait()?;
        let stderr_text = stderr_thread.join().unwrap_or_default();
        if !status.success() {
            return Err(AppError::Ffmpeg(truncate(&stderr_text, 4000)));
        }
        on_progress(100, "完成");
        Ok(())
    }
}

fn parse_probe_json(path: &Path, bytes: &[u8]) -> Result<MediaInfo, AppError> {
    let value: Value = serde_json::from_slice(bytes)?;
    let format = value.get("format").cloned().unwrap_or(Value::Null);
    let streams = value
        .get("streams")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut parsed_streams = Vec::new();
    for (index, stream) in streams.iter().enumerate() {
        let kind = match stream.get("codec_type").and_then(Value::as_str) {
            Some("video") => MediaKind::Video,
            Some("audio") => MediaKind::Audio,
            Some("subtitle") => MediaKind::Subtitle,
            _ => MediaKind::Data,
        };
        parsed_streams.push(StreamInfo {
            index,
            kind,
            codec: stream
                .get("codec_name")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string(),
            width: stream
                .get("width")
                .and_then(Value::as_u64)
                .map(|v| v as u32),
            height: stream
                .get("height")
                .and_then(Value::as_u64)
                .map(|v| v as u32),
            sample_rate: stream
                .get("sample_rate")
                .and_then(Value::as_str)
                .and_then(|value| value.parse().ok()),
            channels: stream
                .get("channels")
                .and_then(Value::as_u64)
                .map(|value| value as u32),
            bit_rate: stream
                .get("bit_rate")
                .and_then(Value::as_str)
                .and_then(|value| value.parse().ok()),
            duration_secs: stream
                .get("duration")
                .and_then(Value::as_str)
                .and_then(|value| value.parse().ok()),
            language: stream
                .get("tags")
                .and_then(|tags| tags.get("language"))
                .and_then(Value::as_str)
                .map(str::to_string),
        });
    }

    let tags = format
        .get("tags")
        .and_then(Value::as_object)
        .map(|object| {
            object
                .iter()
                .map(|(key, value)| {
                    (
                        key.clone(),
                        value
                            .as_str()
                            .map(str::to_string)
                            .unwrap_or_else(|| value.to_string()),
                    )
                })
                .collect()
        })
        .unwrap_or_default();

    Ok(MediaInfo {
        path: path.to_string_lossy().into_owned(),
        container: format
            .get("format_name")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string(),
        duration_secs: format
            .get("duration")
            .and_then(Value::as_str)
            .and_then(|value| value.parse().ok()),
        size_bytes: format
            .get("size")
            .and_then(Value::as_str)
            .and_then(|value| value.parse().ok())
            .unwrap_or_default(),
        bit_rate: format
            .get("bit_rate")
            .and_then(Value::as_str)
            .and_then(|value| value.parse().ok()),
        streams: parsed_streams,
        tags,
    })
}

fn version_of(ffmpeg: &Path, ffprobe: &Path) -> Result<String, AppError> {
    let output = Command::new(ffmpeg).arg("-version").output().map_err(|_| {
        AppError::Unsupported("未找到可用的 FFmpeg，请安装 FFmpeg 或检查内置包".into())
    })?;
    let _ = ffprobe;
    let first_line = String::from_utf8_lossy(&output.stdout)
        .lines()
        .next()
        .unwrap_or("unknown")
        .to_string();
    Ok(first_line)
}

fn stderr_message(stderr: &[u8]) -> String {
    truncate(&String::from_utf8_lossy(stderr), 4000)
}

fn truncate(value: &str, max: usize) -> String {
    if value.chars().count() <= max {
        value.to_string()
    } else {
        let mut result: String = value.chars().take(max).collect();
        result.push_str("\n...（输出已截断）");
        result
    }
}

fn detect_hardware_accel(ffmpeg: &Path) -> Vec<String> {
    let output = Command::new(ffmpeg)
        .arg("-hide_banner")
        .arg("-hwaccels")
        .output()
        .ok();
    output
        .map(|output| {
            String::from_utf8_lossy(&output.stdout)
                .lines()
                .skip(1)
                .map(str::trim)
                .filter(|line| !line.is_empty())
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}

/// 根据当前平台定位内置 FFmpeg 运行时。
fn locate_bundled_runtime(resource_dir: &Path) -> Result<Option<(PathBuf, PathBuf)>, AppError> {
    #[cfg(target_os = "linux")]
    {
        extract_bundled_if_needed(resource_dir)
    }
    #[cfg(target_os = "windows")]
    {
        locate_bundled_binary(resource_dir, "ffmpeg.exe", "ffprobe.exe")
    }
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    {
        locate_bundled_binary(resource_dir, "ffmpeg", "ffprobe")
    }
    #[cfg(all(target_os = "macos", target_arch = "x86_64"))]
    {
        locate_bundled_binary(resource_dir, "ffmpeg", "ffprobe")
    }
    #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
    {
        let _ = resource_dir;
        warn!("当前平台不支持内置 FFmpeg 包，回退到系统命令");
        Ok(None)
    }
}

/// 返回当前平台在 `resources/ffmpeg` 下可能使用的目录名。
fn platform_folder_names() -> Vec<&'static str> {
    let mut names = Vec::new();
    if let Some(name) = option_env!("FFMPEG_STUDIO_PLATFORM_DIR") {
        if !name.is_empty() {
            names.push(name);
        }
    }
    #[cfg(target_os = "linux")]
    {
        names.extend(["linux-x86-64", "linux-x86_64"]);
    }
    #[cfg(target_os = "windows")]
    {
        names.extend(["windows-x86_64", "windows-x64"]);
    }
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    {
        names.extend(["darwin-arm", "darwin-aarch64"]);
    }
    #[cfg(all(target_os = "macos", target_arch = "x86_64"))]
    {
        names.extend(["darwin-x86-64", "darwin-x86_64"]);
    }
    names
}

/// 收集 Tauri 资源目录、项目目录和可执行文件目录中的 FFmpeg 平台目录。
fn platform_resource_dirs(resource_dir: &Path) -> Vec<PathBuf> {
    let current = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let mut roots = vec![resource_dir.to_path_buf(), current.clone()];
    if let Some(parent) = current.parent() {
        roots.push(parent.to_path_buf());
    }
    if let Some(parent) = resource_dir.parent() {
        roots.push(parent.to_path_buf());
    }
    if let Some(exe_dir) = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(Path::to_path_buf))
    {
        roots.push(exe_dir);
    }

    let mut dirs = Vec::new();
    for root in roots {
        for name in platform_folder_names() {
            let direct = root.join("ffmpeg").join(name);
            let nested = root.join("resources").join("ffmpeg").join(name);
            for candidate in [direct, nested] {
                if !dirs.contains(&candidate) {
                    dirs.push(candidate);
                }
            }
        }
    }
    dirs
}

/// Linux 优先解压内置 tar.xz；如果已提供解压后的文件则直接使用。
#[cfg(target_os = "linux")]
fn extract_bundled_if_needed(resource_dir: &Path) -> Result<Option<(PathBuf, PathBuf)>, AppError> {
    let _guard = EXTRACT_LOCK
        .lock()
        .unwrap_or_else(|error| error.into_inner());
    let cache_dir = dirs::cache_dir()
        .unwrap_or_else(std::env::temp_dir)
        .join("e2-ffmpeg-ovo");
    let bin_dir = cache_dir.join("bin");
    let ffmpeg_bin = bin_dir.join("ffmpeg");
    let ffprobe_bin = bin_dir.join("ffprobe");
    if ffmpeg_bin.exists() && ffprobe_bin.exists() {
        return Ok(Some((ffmpeg_bin, ffprobe_bin)));
    }

    let mut archives = Vec::new();
    let mut extracted = None;
    for directory in platform_resource_dirs(resource_dir) {
        let candidate_ffmpeg = directory.join("ffmpeg");
        let candidate_ffprobe = directory.join("ffprobe");
        if candidate_ffmpeg.exists() && candidate_ffprobe.exists() {
            extracted = Some((candidate_ffmpeg, candidate_ffprobe));
        }
        if let Ok(entries) = std::fs::read_dir(&directory) {
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().to_string();
                if name.starts_with("ffmpeg") && name.ends_with(".tar.xz") {
                    archives.push(entry.path());
                }
            }
        }
    }
    if let Some(extracted) = extracted {
        return Ok(Some(extracted));
    }

    archives.sort_by_key(|path| std::cmp::Reverse(archive_rank(path)));
    let Some(archive_path) = archives.into_iter().next() else {
        warn!("未找到内置 FFmpeg 压缩包，回退到系统命令");
        return Ok(None);
    };

    std::fs::create_dir_all(&bin_dir)?;
    let file = File::open(archive_path)?;
    let decoder = xz2::read::XzDecoder::new(file);
    let mut archive = tar::Archive::new(decoder);
    for entry in archive.entries()? {
        let mut entry = entry?;
        let entry_path = entry.path()?.into_owned();
        let file_name = entry_path
            .file_name()
            .map(|name| name.to_string_lossy().to_string())
            .unwrap_or_default();
        let is_ffmpeg = entry_path.ends_with("bin/ffmpeg");
        let is_ffprobe = entry_path.ends_with("bin/ffprobe");
        if !is_ffmpeg && !is_ffprobe {
            continue;
        }
        let target = if is_ffmpeg { &ffmpeg_bin } else { &ffprobe_bin };
        let mut output = File::create(target)?;
        std::io::copy(&mut entry, &mut output)?;
        output.flush()?;
        make_executable(target)?;
        info!("解压 {} 到 {}", file_name, target.display());
    }
    if !ffmpeg_bin.exists() || !ffprobe_bin.exists() {
        return Err(AppError::Unsupported(
            "内置 FFmpeg 压缩包缺少可执行文件".into(),
        ));
    }
    Ok(Some((ffmpeg_bin, ffprobe_bin)))
}

/// Windows/macOS 直接从平台目录读取内置 FFmpeg 文件。
#[cfg(any(target_os = "windows", target_os = "macos"))]
fn locate_bundled_binary(
    resource_dir: &Path,
    ffmpeg_name: &str,
    ffprobe_name: &str,
) -> Result<Option<(PathBuf, PathBuf)>, AppError> {
    for directory in platform_resource_dirs(resource_dir) {
        let ffmpeg_bin = directory.join(ffmpeg_name);
        let ffprobe_bin = directory.join(ffprobe_name);
        if ffmpeg_bin.exists() && ffprobe_bin.exists() {
            return Ok(Some((ffmpeg_bin, ffprobe_bin)));
        }
    }
    warn!("未找到内置 FFmpeg 文件，回退到系统命令");
    Ok(None)
}

#[cfg(target_os = "linux")]
fn archive_rank(path: &Path) -> u8 {
    let name = path
        .file_name()
        .map(|value| value.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    if name.contains("8.") || name.starts_with("ffmpeg-n") {
        2
    } else if name.contains("master") || name.contains("latest") {
        1
    } else {
        0
    }
}

#[cfg(target_os = "linux")]
fn make_executable(path: &Path) -> Result<(), AppError> {
    use std::os::unix::fs::PermissionsExt;
    let mut permissions = std::fs::metadata(path)?.permissions();
    permissions.set_mode(0o755);
    std::fs::set_permissions(path, permissions)?;
    Ok(())
}

#[cfg(not(target_os = "linux"))]
fn make_executable(_path: &Path) -> Result<(), AppError> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 截断保持长度上限() {
        let text = "a".repeat(5000);
        assert!(truncate(&text, 100).len() <= 200);
    }

    #[test]
    fn 解析空探测结果不崩溃() {
        let result = parse_probe_json(Path::new("x.mp4"), b"{}");
        assert!(result.is_ok());
        assert!(result.unwrap().streams.is_empty());
    }

    #[test]
    fn 解析完整媒体信息() {
        let json = r#"{
            "format": {
                "format_name": "mov,mp4",
                "duration": "12.5",
                "size": "1024",
                "bit_rate": "800000",
                "tags": {"title": "示例"}
            },
            "streams": [{
                "codec_type": "video",
                "codec_name": "h264",
                "width": 1920,
                "height": 1080,
                "bit_rate": "700000",
                "duration": "12.0"
            }]
        }"#;
        let info = parse_probe_json(Path::new("x.mp4"), json.as_bytes()).unwrap();
        assert_eq!(info.container, "mov,mp4");
        assert_eq!(info.duration_secs, Some(12.5));
        assert_eq!(info.tags["title"], "示例");
        assert_eq!(info.streams[0].width, Some(1920));
        assert_eq!(
            info.streams[0].kind,
            crate::domain::models::MediaKind::Video
        );
    }

    #[test]
    fn 内置包版本排序优先() {
        assert!(
            archive_rank(Path::new("ffmpeg-n8.1.2.tar.xz"))
                > archive_rank(Path::new("ffmpeg-master.tar.xz"))
        );
        assert!(archive_rank(Path::new("ffmpeg-n8.1.2.tar.xz")) > 0);
    }
}
