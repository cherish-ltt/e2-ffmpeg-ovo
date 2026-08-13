//! 领域模型与操作配置。

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// 媒体流类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MediaKind {
    Video,
    Audio,
    Subtitle,
    Data,
}

/// 单个媒体流信息。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StreamInfo {
    pub index: usize,
    pub kind: MediaKind,
    pub codec: String,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub sample_rate: Option<u32>,
    pub channels: Option<u32>,
    pub bit_rate: Option<u64>,
    pub duration_secs: Option<f64>,
    pub language: Option<String>,
}

/// 媒体文件完整信息。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaInfo {
    pub path: String,
    pub container: String,
    pub duration_secs: Option<f64>,
    pub size_bytes: u64,
    pub bit_rate: Option<u64>,
    pub streams: Vec<StreamInfo>,
    pub tags: std::collections::HashMap<String, String>,
}

impl MediaInfo {
    /// 取首个视频流时长，供进度计算使用。
    pub fn video_duration_secs(&self) -> Option<f64> {
        self.streams
            .iter()
            .find(|stream| stream.kind == MediaKind::Video)
            .and_then(|stream| stream.duration_secs)
            .or(self.duration_secs)
    }
}

/// 码率模式。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BitrateMode {
    Cbr,
    Vbr,
}

/// 编码预设。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EncodePreset {
    Ultrafast,
    Superfast,
    Veryfast,
    Faster,
    Fast,
    Medium,
    Slow,
    Slower,
    Veryslow,
}

impl EncodePreset {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Ultrafast => "ultrafast",
            Self::Superfast => "superfast",
            Self::Veryfast => "veryfast",
            Self::Faster => "faster",
            Self::Fast => "fast",
            Self::Medium => "medium",
            Self::Slow => "slow",
            Self::Slower => "slower",
            Self::Veryslow => "veryslow",
        }
    }
}

/// 格式转换配置。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConvertConfig {
    pub video_codec: String,
    pub audio_codec: String,
    pub container: String,
    pub bitrate_mode: BitrateMode,
    pub video_bitrate_kbps: u64,
    pub audio_bitrate_kbps: u64,
    pub fps: Option<f64>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub keep_aspect_ratio: bool,
    pub pixel_format: String,
    pub preset: EncodePreset,
    pub hardware_accel: bool,
}

impl Default for ConvertConfig {
    fn default() -> Self {
        Self {
            video_codec: "libx264".into(),
            audio_codec: "aac".into(),
            container: "mp4".into(),
            bitrate_mode: BitrateMode::Vbr,
            video_bitrate_kbps: 8000,
            audio_bitrate_kbps: 192,
            fps: None,
            width: None,
            height: None,
            keep_aspect_ratio: true,
            pixel_format: "yuv420p".into(),
            preset: EncodePreset::Medium,
            hardware_accel: false,
        }
    }
}

/// 单个剪辑片段。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrimSegment {
    pub start_secs: f64,
    pub duration_secs: f64,
    pub output_name: String,
}

/// 剪辑配置。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrimConfig {
    pub input: String,
    pub output_dir: String,
    pub segments: Vec<TrimSegment>,
    pub lossless: bool,
}

/// 合并配置。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MergeConfig {
    pub inputs: Vec<String>,
    pub output: String,
    pub normalize: bool,
}

/// 画中画或水印叠加配置。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OverlayConfig {
    pub overlay_path: String,
    pub x: String,
    pub y: String,
    pub opacity: f64,
    pub start_secs: Option<f64>,
    pub end_secs: Option<f64>,
}

/// 滤镜配置。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FilterConfig {
    pub scale_width: Option<u32>,
    pub scale_height: Option<u32>,
    pub keep_aspect_ratio: bool,
    pub crop_x: Option<u32>,
    pub crop_y: Option<u32>,
    pub crop_width: Option<u32>,
    pub crop_height: Option<u32>,
    pub rotate_degrees: f64,
    pub horizontal_flip: bool,
    pub vertical_flip: bool,
    pub brightness: f64,
    pub contrast: f64,
    pub saturation: f64,
    pub hue: f64,
    pub denoise: bool,
    pub sharpen: bool,
    pub blur: bool,
    pub overlay: Option<OverlayConfig>,
    pub watermark_text: Option<String>,
    pub watermark_position: String,
    pub watermark_opacity: f64,
    pub watermark_start_secs: Option<f64>,
    pub watermark_end_secs: Option<f64>,
    pub speed: f64,
    pub reverse: bool,
}

impl Default for FilterConfig {
    fn default() -> Self {
        Self {
            scale_width: None,
            scale_height: None,
            keep_aspect_ratio: true,
            crop_x: None,
            crop_y: None,
            crop_width: None,
            crop_height: None,
            rotate_degrees: 0.0,
            horizontal_flip: false,
            vertical_flip: false,
            brightness: 0.0,
            contrast: 1.0,
            saturation: 1.0,
            hue: 0.0,
            denoise: false,
            sharpen: false,
            blur: false,
            overlay: None,
            watermark_text: None,
            watermark_position: "bottom_right".into(),
            watermark_opacity: 0.6,
            watermark_start_secs: None,
            watermark_end_secs: None,
            speed: 1.0,
            reverse: false,
        }
    }
}

/// 音频操作模式。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AudioMode {
    Extract,
    Replace,
    Volume,
    Convert,
    Mix,
}

/// 音频处理配置。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioConfig {
    pub mode: AudioMode,
    pub input: String,
    pub secondary_input: Option<String>,
    pub output: String,
    pub codec: String,
    pub sample_rate: Option<u32>,
    pub channels: Option<u32>,
    pub gain_db: f64,
    pub normalize: bool,
    pub denoise: bool,
    pub echo_removal: bool,
    pub equalizer_presets: Vec<String>,
}

impl Default for AudioConfig {
    fn default() -> Self {
        Self {
            mode: AudioMode::Extract,
            input: String::new(),
            secondary_input: None,
            output: String::new(),
            codec: "aac".into(),
            sample_rate: None,
            channels: None,
            gain_db: 0.0,
            normalize: false,
            denoise: false,
            echo_removal: false,
            equalizer_presets: Vec::new(),
        }
    }
}

/// 字幕样式。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SubtitleStyle {
    pub font_name: String,
    pub font_size: u32,
    pub primary_color: String,
    pub position: String,
}

/// 字幕处理配置。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubtitleConfig {
    pub input: String,
    pub subtitle_path: String,
    pub output: String,
    pub burn: bool,
    pub style: Option<SubtitleStyle>,
}

/// 元数据编辑配置。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MetadataEdit {
    pub title: Option<String>,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub year: Option<String>,
    pub comment: Option<String>,
}

/// 批量操作种类。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BatchKind {
    Convert,
    Trim,
    Filter,
    Audio,
}

/// 批量处理配置。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchConfig {
    pub inputs: Vec<String>,
    pub output_dir: String,
    pub kind: BatchKind,
    pub convert: Option<ConvertConfig>,
    pub filter: Option<FilterConfig>,
    pub audio: Option<AudioConfig>,
    pub trim: Option<TrimSegment>,
    pub trim_lossless: bool,
    pub max_concurrency: usize,
}

/// 高级功能模式。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AdvancedMode {
    Screenshot,
    Gif,
    RemoveWatermark,
    Stabilize,
    Waveform,
}

/// 高级功能配置。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdvancedConfig {
    pub mode: AdvancedMode,
    pub input: String,
    pub output: String,
    pub time_secs: f64,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub fps: f64,
    pub start_secs: f64,
    pub duration_secs: f64,
    pub watermark_x: Option<u32>,
    pub watermark_y: Option<u32>,
    pub watermark_width: Option<u32>,
    pub watermark_height: Option<u32>,
}

impl Default for AdvancedConfig {
    fn default() -> Self {
        Self {
            mode: AdvancedMode::Screenshot,
            input: String::new(),
            output: String::new(),
            time_secs: 1.0,
            width: None,
            height: None,
            fps: 12.0,
            start_secs: 0.0,
            duration_secs: 2.0,
            watermark_x: None,
            watermark_y: None,
            watermark_width: None,
            watermark_height: None,
        }
    }
}

/// 前端提交给任务队列的完整操作请求。
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum OperationRequest {
    Convert {
        input: String,
        output: String,
        config: ConvertConfig,
    },
    Trim {
        config: TrimConfig,
    },
    Merge {
        config: MergeConfig,
    },
    Filter {
        input: String,
        output: String,
        config: FilterConfig,
    },
    Audio {
        config: AudioConfig,
    },
    Subtitle {
        config: SubtitleConfig,
    },
    Metadata {
        input: String,
        output: String,
        edits: MetadataEdit,
        clear_metadata: bool,
    },
    Batch {
        config: BatchConfig,
    },
    Advanced {
        config: AdvancedConfig,
    },
}

impl OperationRequest {
    /// 返回操作的人类可读名称。
    pub fn label(&self) -> &'static str {
        match self {
            Self::Convert { .. } => "格式转换",
            Self::Trim { .. } => "剪辑切割",
            Self::Merge { .. } => "合并连接",
            Self::Filter { .. } => "滤镜特效",
            Self::Audio { .. } => "音频处理",
            Self::Subtitle { .. } => "字幕处理",
            Self::Metadata { .. } => "元数据编辑",
            Self::Batch { .. } => "批量处理",
            Self::Advanced { .. } => "高级功能",
        }
    }

    /// 返回操作涉及的主输入路径，供进度查询使用。
    pub fn primary_input(&self) -> Option<&str> {
        match self {
            Self::Convert { input, .. } => Some(input),
            Self::Trim { config } => Some(&config.input),
            Self::Filter { input, .. } => Some(input),
            Self::Audio { config } => Some(&config.input),
            Self::Subtitle { config } => Some(&config.input),
            Self::Metadata { input, .. } => Some(input),
            Self::Advanced { config } => Some(&config.input),
            Self::Merge { config } => config.inputs.first().map(String::as_str),
            Self::Batch { config } => config.inputs.first().map(String::as_str),
        }
    }
}

/// 任务状态。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum JobStatus {
    Queued,
    Running { progress: u8, stage: String },
    Completed { output: String, duration_ms: u64 },
    Failed { message: String },
    Cancelled,
}

/// 任务进度快照。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobSnapshot {
    pub id: Uuid,
    pub label: String,
    pub status: JobStatus,
    pub created_at_ms: u64,
}

/// 运行时信息。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuntimeInfo {
    pub ffmpeg_path: String,
    pub ffprobe_path: String,
    pub source: String,
    pub version: String,
    pub hardware_accel: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 默认转换配置为通用兼容组合() {
        let config = ConvertConfig::default();
        assert_eq!(config.video_codec, "libx264");
        assert_eq!(config.container, "mp4");
        assert_eq!(config.preset, EncodePreset::Medium);
    }

    #[test]
    fn 操作标签可读() {
        let request = OperationRequest::Convert {
            input: "a.mp4".into(),
            output: "b.mkv".into(),
            config: ConvertConfig::default(),
        };
        assert_eq!(request.label(), "格式转换");
        assert_eq!(request.primary_input(), Some("a.mp4"));
    }

    #[test]
    fn 视频时长优先于容器时长() {
        let info = MediaInfo {
            path: "a.mp4".into(),
            container: "mp4".into(),
            duration_secs: Some(100.0),
            size_bytes: 1,
            bit_rate: None,
            streams: vec![StreamInfo {
                index: 0,
                kind: MediaKind::Video,
                codec: "h264".into(),
                width: Some(1920),
                height: Some(1080),
                sample_rate: None,
                channels: None,
                bit_rate: Some(8_000_000),
                duration_secs: Some(42.0),
                language: None,
            }],
            tags: Default::default(),
        };
        assert_eq!(info.video_duration_secs(), Some(42.0));
    }

    #[test]
    fn 滤镜默认值保持中性() {
        let config = FilterConfig::default();
        assert_eq!(config.speed, 1.0);
        assert_eq!(config.contrast, 1.0);
        assert_eq!(config.saturation, 1.0);
    }

    #[test]
    fn 编码预设字符串稳定() {
        assert_eq!(EncodePreset::Ultrafast.as_str(), "ultrafast");
        assert_eq!(EncodePreset::Veryslow.as_str(), "veryslow");
    }
}
