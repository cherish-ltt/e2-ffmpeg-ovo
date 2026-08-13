export type MediaKind = "video" | "audio" | "subtitle" | "data";

export interface StreamInfo {
  index: number;
  kind: MediaKind;
  codec: string;
  width?: number;
  height?: number;
  sample_rate?: number;
  channels?: number;
  bit_rate?: number;
  duration_secs?: number;
  language?: string;
}

export interface MediaInfo {
  path: string;
  container: string;
  duration_secs?: number;
  size_bytes: number;
  bit_rate?: number;
  streams: StreamInfo[];
  tags: Record<string, string>;
}

export type BitrateMode = "cbr" | "vbr";
export type EncodePreset =
  | "ultrafast"
  | "superfast"
  | "veryfast"
  | "faster"
  | "fast"
  | "medium"
  | "slow"
  | "slower"
  | "veryslow";

export interface ConvertConfig {
  video_codec: string;
  audio_codec: string;
  container: string;
  bitrate_mode: BitrateMode;
  video_bitrate_kbps: number;
  audio_bitrate_kbps: number;
  fps?: number;
  width?: number;
  height?: number;
  keep_aspect_ratio: boolean;
  pixel_format: string;
  preset: EncodePreset;
  hardware_accel: boolean;
}

export interface TrimSegment {
  start_secs: number;
  duration_secs: number;
  output_name: string;
}

export interface TrimConfig {
  input: string;
  output_dir: string;
  segments: TrimSegment[];
  lossless: boolean;
}

export interface MergeConfig {
  inputs: string[];
  output: string;
  normalize: boolean;
}

export interface OverlayConfig {
  overlay_path: string;
  x: string;
  y: string;
  opacity: number;
  start_secs?: number;
  end_secs?: number;
}

export interface FilterConfig {
  scale_width?: number;
  scale_height?: number;
  keep_aspect_ratio: boolean;
  crop_x?: number;
  crop_y?: number;
  crop_width?: number;
  crop_height?: number;
  rotate_degrees: number;
  horizontal_flip: boolean;
  vertical_flip: boolean;
  brightness: number;
  contrast: number;
  saturation: number;
  hue: number;
  denoise: boolean;
  sharpen: boolean;
  blur: boolean;
  overlay?: OverlayConfig;
  watermark_text?: string;
  watermark_position: string;
  watermark_opacity: number;
  watermark_start_secs?: number;
  watermark_end_secs?: number;
  speed: number;
  reverse: boolean;
}

export type AudioMode = "extract" | "replace" | "volume" | "convert" | "mix";

export interface AudioConfig {
  mode: AudioMode;
  input: string;
  secondary_input?: string;
  output: string;
  codec: string;
  sample_rate?: number;
  channels?: number;
  gain_db: number;
  normalize: boolean;
  denoise: boolean;
  echo_removal: boolean;
  equalizer_presets: string[];
}

export interface SubtitleStyle {
  font_name: string;
  font_size: number;
  primary_color: string;
  position: string;
}

export interface SubtitleConfig {
  input: string;
  subtitle_path: string;
  output: string;
  burn: boolean;
  style?: SubtitleStyle;
}

export interface MetadataEdit {
  title?: string;
  artist?: string;
  album?: string;
  year?: string;
  comment?: string;
}

export type BatchKind = "convert" | "trim" | "filter" | "audio";

export interface BatchConfig {
  inputs: string[];
  output_dir: string;
  kind: BatchKind;
  convert?: ConvertConfig;
  filter?: FilterConfig;
  audio?: AudioConfig;
  trim?: TrimSegment;
  trim_lossless: boolean;
  max_concurrency: number;
}

export type AdvancedMode = "screenshot" | "gif" | "remove_watermark" | "stabilize" | "waveform";

export interface AdvancedConfig {
  mode: AdvancedMode;
  input: string;
  output: string;
  time_secs: number;
  width?: number;
  height?: number;
  fps: number;
  start_secs: number;
  duration_secs: number;
  watermark_x?: number;
  watermark_y?: number;
  watermark_width?: number;
  watermark_height?: number;
}

export type OperationRequest =
  | { type: "convert"; input: string; output: string; config: ConvertConfig }
  | { type: "trim"; config: TrimConfig }
  | { type: "merge"; config: MergeConfig }
  | { type: "filter"; input: string; output: string; config: FilterConfig }
  | { type: "audio"; config: AudioConfig }
  | { type: "subtitle"; config: SubtitleConfig }
  | {
      type: "metadata";
      input: string;
      output: string;
      edits: MetadataEdit;
      clear_metadata: boolean;
    }
  | { type: "batch"; config: BatchConfig }
  | { type: "advanced"; config: AdvancedConfig };

export type JobStatus =
  | { state: "queued" }
  | { state: "running"; progress: number; stage: string }
  | { state: "completed"; output: string; duration_ms: number }
  | { state: "failed"; message: string }
  | { state: "cancelled" };

export interface JobSnapshot {
  id: string;
  label: string;
  status: JobStatus;
  created_at_ms: number;
}

export interface RuntimeInfo {
  ffmpeg_path: string;
  ffprobe_path: string;
  source: string;
  version: string;
  hardware_accel: string[];
}
