//! 媒体处理用例。

use std::io::Write;
use std::path::Path;
use std::sync::atomic::AtomicBool;

use crate::domain::error::AppError;
use crate::domain::models::{
    AdvancedConfig, AdvancedMode, AudioConfig, AudioMode, BitrateMode, FilterConfig, MergeConfig,
    OperationRequest, TrimConfig,
};
use crate::domain::traits::{FFmpegRuntime, ProgressCallback};

/// 将 FFmpeg 配置转换为命令行参数。
pub struct CommandBuilder;

impl CommandBuilder {
    /// 为单个操作请求生成完整 FFmpeg 参数。
    pub fn build(
        request: &OperationRequest,
        runtime: &dyn FFmpegRuntime,
    ) -> Result<Vec<String>, AppError> {
        match request {
            OperationRequest::Convert {
                input,
                output,
                config,
            } => Self::convert(input, output, config),
            OperationRequest::Trim { config } => Self::trim(config, runtime),
            OperationRequest::Merge { config } => Self::merge(config),
            OperationRequest::Filter {
                input,
                output,
                config,
            } => Self::filter(input, output, config),
            OperationRequest::Audio { config } => Self::audio(config),
            OperationRequest::Subtitle { config } => Self::subtitle(config),
            OperationRequest::Metadata {
                input,
                output,
                edits,
                clear_metadata,
            } => Self::metadata(input, output, edits, *clear_metadata),
            OperationRequest::Batch { config } => Self::batch(config),
            OperationRequest::Advanced { config } => Self::advanced(config),
        }
    }

    fn convert(
        input: &str,
        output: &str,
        config: &crate::domain::models::ConvertConfig,
    ) -> Result<Vec<String>, AppError> {
        validate_paths(&[input, output])?;
        let mut args = Vec::new();
        if config.hardware_accel {
            args.extend(["-hwaccel".into(), "auto".into()]);
        }
        args.extend(["-i".into(), input.into()]);
        args.extend(["-map".into(), "0".into()]);
        args.push("-c:v".into());
        args.push(config.video_codec.clone());
        args.push("-preset".into());
        args.push(config.preset.as_str().into());
        args.push("-b:v".into());
        args.push(format!("{}k", config.video_bitrate_kbps));
        if config.bitrate_mode == BitrateMode::Cbr {
            args.extend([
                "-minrate".into(),
                format!("{}k", config.video_bitrate_kbps),
                "-maxrate".into(),
                format!("{}k", config.video_bitrate_kbps),
                "-bufsize".into(),
                format!("{}k", config.video_bitrate_kbps * 2),
            ]);
        }
        if let Some(fps) = config.fps {
            args.extend(["-r".into(), fps.to_string()]);
        }
        let mut video_filters = Vec::new();
        if let (Some(width), Some(height)) = (config.width, config.height) {
            if config.keep_aspect_ratio {
                video_filters.push(format!(
                    "scale={width}:{height}:force_original_aspect_ratio=decrease"
                ));
            } else {
                video_filters.push(format!("scale={width}:{height}"));
            }
        }
        if !video_filters.is_empty() {
            args.extend(["-vf".into(), video_filters.join(",")]);
        }
        args.push("-pix_fmt".into());
        args.push(config.pixel_format.clone());
        args.push("-c:a".into());
        args.push(config.audio_codec.clone());
        args.push("-b:a".into());
        args.push(format!("{}k", config.audio_bitrate_kbps));
        args.push("-movflags".into());
        args.push("+faststart".into());
        args.push("-f".into());
        args.push(muxer_name(&config.container));
        args.push(output.into());
        Ok(args)
    }

    fn trim(config: &TrimConfig, runtime: &dyn FFmpegRuntime) -> Result<Vec<String>, AppError> {
        validate_paths(&[&config.input, &config.output_dir])?;
        if config.segments.is_empty() {
            return Err(AppError::InvalidInput("至少需要一个剪辑片段".into()));
        }
        std::fs::create_dir_all(&config.output_dir)?;
        let duration_hint = runtime
            .probe(Path::new(&config.input))?
            .video_duration_secs();
        let mut args = Vec::new();
        for (index, segment) in config.segments.iter().enumerate() {
            if segment.duration_secs <= 0.0 {
                return Err(AppError::InvalidInput(format!(
                    "片段 {} 的时长必须大于 0",
                    index + 1
                )));
            }
            let output_name = if segment.output_name.trim().is_empty() {
                format!("segment-{}.{}", index + 1, output_extension(&config.input))
            } else {
                segment.output_name.clone()
            };
            let output = Path::new(&config.output_dir).join(output_name);
            args.extend([
                "-i".into(),
                config.input.clone(),
                "-ss".into(),
                segment.start_secs.to_string(),
                "-t".into(),
                segment.duration_secs.to_string(),
            ]);
            if config.lossless {
                args.extend([
                    "-c".into(),
                    "copy".into(),
                    "-avoid_negative_ts".into(),
                    "make_zero".into(),
                ]);
            } else {
                args.extend([
                    "-c:v".into(),
                    "libx264".into(),
                    "-preset".into(),
                    "medium".into(),
                    "-c:a".into(),
                    "aac".into(),
                    "-movflags".into(),
                    "+faststart".into(),
                ]);
            }
            args.push(path_str(&output));
            let _ = duration_hint;
        }
        Ok(args)
    }

    fn merge(config: &MergeConfig) -> Result<Vec<String>, AppError> {
        validate_paths(&config.inputs)?;
        validate_paths(&[&config.output])?;
        if config.inputs.is_empty() {
            return Err(AppError::InvalidInput("合并列表不能为空".into()));
        }
        let mut list = tempfile::NamedTempFile::new()?;
        for input in &config.inputs {
            writeln!(list, "file '{}'", escape_single_quote(input))?;
        }
        list.flush()?;
        let mut args = vec![
            "-f".into(),
            "concat".into(),
            "-safe".into(),
            "0".into(),
            "-i".into(),
            path_str(list.path()),
        ];
        if config.normalize {
            args.extend([
                "-c:v".into(),
                "libx264".into(),
                "-preset".into(),
                "medium".into(),
                "-c:a".into(),
                "aac".into(),
            ]);
        } else {
            args.extend(["-c".into(), "copy".into()]);
        }
        args.push(config.output.clone());
        Ok(args)
    }

    fn filter(input: &str, output: &str, config: &FilterConfig) -> Result<Vec<String>, AppError> {
        validate_paths(&[input, output])?;
        let mut args = vec!["-i".into(), input.into()];
        let mut video_filters: Vec<String> = Vec::new();

        if let (Some(width), Some(height)) = (config.scale_width, config.scale_height) {
            if config.keep_aspect_ratio {
                video_filters.push(format!(
                    "scale={width}:{height}:force_original_aspect_ratio=decrease"
                ));
            } else {
                video_filters.push(format!("scale={width}:{height}"));
            }
        }
        if let (Some(width), Some(height), Some(x), Some(y)) = (
            config.crop_width,
            config.crop_height,
            config.crop_x,
            config.crop_y,
        ) {
            video_filters.push(format!("crop={width}:{height}:{x}:{y}"));
        }
        if config.rotate_degrees == 90.0 {
            video_filters.push("transpose=1".into());
        } else if config.rotate_degrees == 180.0 {
            video_filters.push("transpose=1,transpose=1".into());
        } else if config.rotate_degrees == 270.0 {
            video_filters.push("transpose=2".into());
        } else if config.rotate_degrees != 0.0 {
            let radians = config.rotate_degrees.to_radians();
            video_filters.push(format!("rotate={radians}:ow=iw:oh=ih"));
        }
        if config.horizontal_flip {
            video_filters.push("hflip".into());
        }
        if config.vertical_flip {
            video_filters.push("vflip".into());
        }
        if config.brightness != 0.0
            || config.contrast != 1.0
            || config.saturation != 1.0
            || config.hue != 0.0
        {
            video_filters.push(format!(
                "eq=brightness={}:contrast={}:saturation={}:hue={}",
                config.brightness, config.contrast, config.saturation, config.hue
            ));
        }
        if config.denoise {
            video_filters.push("hqdn3d".into());
        }
        if config.sharpen {
            video_filters.push("unsharp=5:5:1.0:5:5:0.0".into());
        }
        if config.blur {
            video_filters.push("gblur=sigma=2".into());
        }
        if let Some(overlay) = &config.overlay {
            args.extend(["-i".into(), overlay.overlay_path.clone()]);
            let mut complex = String::from("[0:v]");
            if !video_filters.is_empty() {
                complex.push_str(&video_filters.join(","));
            }
            complex.push_str("[base];[base][1:v]overlay=");
            complex.push_str(&overlay.x);
            complex.push(':');
            complex.push_str(&overlay.y);
            if overlay.opacity < 1.0 {
                complex.push_str(&format!(":format=auto:alpha={}", overlay.opacity));
            }
            if let Some(start) = overlay.start_secs {
                complex.push_str(&format!(
                    ":enable='between(t,{start},{}')",
                    overlay.end_secs.unwrap_or(f64::MAX)
                ));
            }
            args.extend(["-filter_complex".into(), complex]);
            args.extend(["-map".into(), "[base]".into()]);
        } else if let Some(text) = &config.watermark_text {
            let escaped = escape_filter_text(text);
            let (x, y) = position_expr(&config.watermark_position);
            let mut drawtext = format!(
                "drawtext=text='{}':fontsize=24:fontcolor=white@{}:x={}:y={}",
                escaped, config.watermark_opacity, x, y
            );
            if let Some(start) = config.watermark_start_secs {
                drawtext.push_str(&format!(
                    ":enable='between(t,{},{})'",
                    start,
                    config.watermark_end_secs.unwrap_or(f64::MAX)
                ));
            }
            video_filters.push(drawtext);
            args.extend(["-vf".into(), video_filters.join(",")]);
        } else if !video_filters.is_empty() {
            args.extend(["-vf".into(), video_filters.join(",")]);
        }

        let mut audio_filters: Vec<String> = Vec::new();
        if config.speed != 1.0 && config.speed > 0.0 {
            video_filters.push(format!("setpts=PTS/{}", config.speed));
            audio_filters.push(format!("atempo={}", clamp_atempo(config.speed)));
        }
        if config.reverse {
            video_filters.push("reverse".into());
            audio_filters.push("areverse".into());
        }
        if !video_filters.is_empty() {
            args.extend(["-vf".into(), video_filters.join(",")]);
        }
        if !audio_filters.is_empty() {
            args.extend(["-af".into(), audio_filters.join(",")]);
        }
        args.extend([
            "-c:v".into(),
            "libx264".into(),
            "-preset".into(),
            "medium".into(),
            "-c:a".into(),
            "aac".into(),
            "-movflags".into(),
            "+faststart".into(),
            output.into(),
        ]);
        Ok(args)
    }

    fn audio(config: &AudioConfig) -> Result<Vec<String>, AppError> {
        validate_paths(&[&config.input, &config.output])?;
        let mut args = Vec::new();
        match config.mode {
            AudioMode::Extract => {
                args.extend(["-i".into(), config.input.clone(), "-vn".into()]);
            }
            AudioMode::Replace => {
                let secondary = config
                    .secondary_input
                    .as_ref()
                    .ok_or_else(|| AppError::InvalidInput("替换音频需要选择新音频文件".into()))?;
                validate_paths(&[secondary])?;
                args.extend([
                    "-i".into(),
                    config.input.clone(),
                    "-i".into(),
                    secondary.clone(),
                    "-map".into(),
                    "0:v".into(),
                    "-map".into(),
                    "1:a".into(),
                    "-c:v".into(),
                    "copy".into(),
                ]);
            }
            AudioMode::Volume | AudioMode::Convert => {
                args.extend(["-i".into(), config.input.clone()]);
            }
            AudioMode::Mix => {
                let secondary = config.secondary_input.as_ref().ok_or_else(|| {
                    AppError::InvalidInput("音频混合需要选择第二个音频文件".into())
                })?;
                validate_paths(&[secondary])?;
                args.extend([
                    "-i".into(),
                    config.input.clone(),
                    "-i".into(),
                    secondary.clone(),
                    "-filter_complex".into(),
                    "amix=inputs=2:duration=longest".into(),
                    "-map".into(),
                    "0:v?".into(),
                    "-map".into(),
                    "[a]".into(),
                    "-c:v".into(),
                    "copy".into(),
                ]);
            }
        }

        let mut audio_filters: Vec<String> = Vec::new();
        if config.mode == AudioMode::Volume {
            if config.normalize {
                audio_filters.push("loudnorm=I=-16:TP=-1.5:LRA=11".into());
            } else if config.gain_db != 0.0 {
                audio_filters.push(format!("volume={}dB", config.gain_db));
            }
        }
        if config.denoise {
            audio_filters.push("afftdn=nf=-25".into());
        }
        if config.echo_removal {
            audio_filters.push("anlmdn".into());
        }
        if !config.equalizer_presets.is_empty() {
            audio_filters.extend(config.equalizer_presets.iter().map(|preset| {
                let value: f64 = preset.parse().unwrap_or(0.0);
                format!("equalizer=f=1000:t=q:w=200:g={value}")
            }));
        }
        if config.mode == AudioMode::Mix {
            audio_filters.push("amix=inputs=2:duration=longest".into());
        }
        if !audio_filters.is_empty() && config.mode != AudioMode::Mix {
            args.extend(["-af".into(), audio_filters.join(",")]);
        }

        if config.mode != AudioMode::Replace {
            args.extend(["-c:a".into(), config.codec.clone()]);
        }
        if let Some(sample_rate) = config.sample_rate {
            args.extend(["-ar".into(), sample_rate.to_string()]);
        }
        if let Some(channels) = config.channels {
            args.extend(["-ac".into(), channels.to_string()]);
        }
        if config.mode == AudioMode::Replace && config.codec != "copy" {
            args.extend(["-c:a".into(), config.codec.clone()]);
        }
        args.push(config.output.clone());
        Ok(args)
    }

    fn subtitle(config: &crate::domain::models::SubtitleConfig) -> Result<Vec<String>, AppError> {
        validate_paths(&[&config.input, &config.subtitle_path, &config.output])?;
        let mut args = vec!["-i".into(), config.input.clone()];
        if config.burn {
            let path = escape_filter_path(&config.subtitle_path);
            let mut filter = format!("subtitles=filename={path}");
            if let Some(style) = &config.style {
                let mut options = Vec::new();
                if !style.font_name.is_empty() {
                    options.push(format!("FontName={}", escape_filter_text(&style.font_name)));
                }
                if style.font_size > 0 {
                    options.push(format!("FontSize={}", style.font_size));
                }
                if !style.primary_color.is_empty() {
                    options.push(format!("PrimaryColour={}", style.primary_color));
                }
                if !style.position.is_empty() {
                    options.push(format!("Alignment={}", style.position));
                }
                if !options.is_empty() {
                    filter.push_str(&format!(":force_style='{}'", options.join(",")));
                }
            }
            args.extend([
                "-vf".into(),
                filter,
                "-c:v".into(),
                "libx264".into(),
                "-preset".into(),
                "medium".into(),
                "-c:a".into(),
                "copy".into(),
            ]);
        } else {
            args.extend([
                "-i".into(),
                config.subtitle_path.clone(),
                "-map".into(),
                "0".into(),
                "-map".into(),
                "1:s".into(),
                "-c".into(),
                "copy".into(),
                "-c:s".into(),
                "mov_text".into(),
            ]);
        }
        args.push(config.output.clone());
        Ok(args)
    }

    fn metadata(
        input: &str,
        output: &str,
        edits: &crate::domain::models::MetadataEdit,
        clear_metadata: bool,
    ) -> Result<Vec<String>, AppError> {
        validate_paths(&[input, output])?;
        let mut args = vec!["-i".into(), input.into(), "-map".into(), "0".into()];
        if clear_metadata {
            args.push("-map_metadata".into());
            args.push("-1".into());
        }
        if let Some(title) = &edits.title {
            args.extend(["-metadata".into(), format!("title={title}")]);
        }
        if let Some(artist) = &edits.artist {
            args.extend(["-metadata".into(), format!("artist={artist}")]);
        }
        if let Some(album) = &edits.album {
            args.extend(["-metadata".into(), format!("album={album}")]);
        }
        if let Some(year) = &edits.year {
            args.extend(["-metadata".into(), format!("date={year}")]);
        }
        if let Some(comment) = &edits.comment {
            args.extend(["-metadata".into(), format!("comment={comment}")]);
        }
        args.extend(["-c".into(), "copy".into(), output.into()]);
        Ok(args)
    }

    fn batch(_config: &crate::domain::models::BatchConfig) -> Result<Vec<String>, AppError> {
        Err(AppError::InvalidInput("批量任务由执行器逐文件调度".into()))
    }

    fn advanced(config: &AdvancedConfig) -> Result<Vec<String>, AppError> {
        validate_paths(&[&config.input, &config.output])?;
        let mut args = Vec::new();
        match config.mode {
            AdvancedMode::Screenshot => {
                args.extend([
                    "-ss".into(),
                    config.time_secs.to_string(),
                    "-i".into(),
                    config.input.clone(),
                    "-frames:v".into(),
                    "1".into(),
                    "-q:v".into(),
                    "2".into(),
                ]);
            }
            AdvancedMode::Gif => {
                args.extend([
                    "-ss".into(),
                    config.start_secs.to_string(),
                    "-t".into(),
                    config.duration_secs.to_string(),
                    "-i".into(),
                    config.input.clone(),
                    "-vf".into(),
                    format!(
                        "fps={},scale={}:{}",
                        config.fps,
                        config.width.unwrap_or(640),
                        config.height.unwrap_or(360)
                    ),
                    "-loop".into(),
                    "0".into(),
                ]);
            }
            AdvancedMode::RemoveWatermark => {
                args.extend(["-i".into(), config.input.clone(), "-vf".into()]);
                args.push(format!(
                    "delogo=x={}:y={}:w={}:h={}",
                    config.watermark_x.unwrap_or(0),
                    config.watermark_y.unwrap_or(0),
                    config.watermark_width.unwrap_or(100),
                    config.watermark_height.unwrap_or(40)
                ));
            }
            AdvancedMode::Stabilize => {
                args.extend([
                    "-i".into(),
                    config.input.clone(),
                    "-vf".into(),
                    "deshake".into(),
                ]);
            }
            AdvancedMode::Waveform => {
                args.extend([
                    "-i".into(),
                    config.input.clone(),
                    "-filter_complex".into(),
                    "showwavespic=s=1280x240:colors=white".into(),
                    "-frames:v".into(),
                    "1".into(),
                ]);
            }
        }
        if config.mode == AdvancedMode::Gif
            || config.mode == AdvancedMode::RemoveWatermark
            || config.mode == AdvancedMode::Stabilize
        {
            args.extend([
                "-c:v".into(),
                "libx264".into(),
                "-preset".into(),
                "medium".into(),
                "-c:a".into(),
                "aac".into(),
            ]);
        }
        args.push(config.output.clone());
        Ok(args)
    }
}

#[cfg(test)]
struct NoopRuntime;

#[cfg(test)]
impl FFmpegRuntime for NoopRuntime {
    fn probe(&self, _path: &Path) -> Result<crate::domain::models::MediaInfo, AppError> {
        Ok(crate::domain::models::MediaInfo {
            path: "fake.mp4".into(),
            container: "mp4".into(),
            duration_secs: Some(10.0),
            size_bytes: 0,
            bit_rate: None,
            streams: Vec::new(),
            tags: Default::default(),
        })
    }

    fn run(&self, _args: &[String]) -> Result<std::process::Output, AppError> {
        Err(AppError::Unsupported("批量参数构建不需要执行".into()))
    }

    fn run_with_progress(
        &self,
        _args: &[String],
        _duration_hint: Option<f64>,
        _on_progress: &mut ProgressCallback,
        _cancelled: &AtomicBool,
    ) -> Result<(), AppError> {
        Err(AppError::Unsupported("批量参数构建不需要执行".into()))
    }
}

/// 操作执行器：负责根据请求构建命令并驱动 FFmpeg 运行时。
pub struct OperationRunner {
    runtime: std::sync::Arc<dyn FFmpegRuntime>,
}

impl OperationRunner {
    pub fn new(runtime: std::sync::Arc<dyn FFmpegRuntime>) -> Self {
        Self { runtime }
    }

    /// 执行请求并回调进度。
    pub fn execute(
        &self,
        request: &OperationRequest,
        on_progress: &mut ProgressCallback,
        cancelled: &AtomicBool,
    ) -> Result<(), AppError> {
        match request {
            OperationRequest::Trim { config } => {
                if config.segments.is_empty() {
                    return Err(AppError::InvalidInput("至少需要一个剪辑片段".into()));
                }
                std::fs::create_dir_all(&config.output_dir)?;
                let duration_hint = self
                    .runtime
                    .probe(Path::new(&config.input))?
                    .video_duration_secs();
                for (index, segment) in config.segments.iter().enumerate() {
                    if cancelled.load(std::sync::atomic::Ordering::Relaxed) {
                        return Err(AppError::TaskCancelled);
                    }
                    if segment.duration_secs <= 0.0 {
                        return Err(AppError::InvalidInput(format!(
                            "片段 {} 的时长必须大于 0",
                            index + 1
                        )));
                    }
                    let output_name = if segment.output_name.trim().is_empty() {
                        format!("segment-{}.{}", index + 1, output_extension(&config.input))
                    } else {
                        segment.output_name.clone()
                    };
                    let output = Path::new(&config.output_dir).join(output_name);
                    let mut args = vec![
                        "-i".into(),
                        config.input.clone(),
                        "-ss".into(),
                        segment.start_secs.to_string(),
                        "-t".into(),
                        segment.duration_secs.to_string(),
                    ];
                    if config.lossless {
                        args.extend([
                            "-c".into(),
                            "copy".into(),
                            "-avoid_negative_ts".into(),
                            "make_zero".into(),
                        ]);
                    } else {
                        args.extend([
                            "-c:v".into(),
                            "libx264".into(),
                            "-preset".into(),
                            "medium".into(),
                            "-c:a".into(),
                            "aac".into(),
                            "-movflags".into(),
                            "+faststart".into(),
                        ]);
                    }
                    args.push(path_str(&output));
                    on_progress(
                        ((index as f64 + 1.0) / config.segments.len() as f64 * 100.0) as u8,
                        &format!("剪辑片段 {}/{}", index + 1, config.segments.len()),
                    );
                    self.runtime
                        .run_with_progress(&args, duration_hint, on_progress, cancelled)?;
                }
                Ok(())
            }
            OperationRequest::Batch { config } => {
                let count = config.inputs.len();
                for (index, input) in config.inputs.iter().enumerate() {
                    if cancelled.load(std::sync::atomic::Ordering::Relaxed) {
                        return Err(AppError::TaskCancelled);
                    }
                    let percent = ((index as f64 + 1.0) / count as f64 * 100.0) as u8;
                    on_progress(percent, &format!("处理 {}/{}", index + 1, count));
                    let operation = batch_operation(config, input, index)?;
                    let args = CommandBuilder::build(&operation, self.runtime.as_ref())?;
                    let duration_hint = self.runtime.probe(Path::new(input))?.video_duration_secs();
                    self.runtime
                        .run_with_progress(&args, duration_hint, on_progress, cancelled)?;
                    let _ = input;
                }
                Ok(())
            }
            _ => {
                let args = CommandBuilder::build(request, self.runtime.as_ref())?;
                let duration_hint = request
                    .primary_input()
                    .map(|input| self.runtime.probe(Path::new(input)))
                    .transpose()?
                    .and_then(|info| info.video_duration_secs());
                self.runtime
                    .run_with_progress(&args, duration_hint, on_progress, cancelled)
            }
        }
    }
}

fn batch_operation(
    config: &crate::domain::models::BatchConfig,
    input: &str,
    index: usize,
) -> Result<OperationRequest, AppError> {
    let path = Path::new(input);
    let stem = path
        .file_stem()
        .map(|value| value.to_string_lossy().to_string())
        .unwrap_or_else(|| format!("output-{}", index + 1));
    let extension = match config.kind {
        crate::domain::models::BatchKind::Convert => config
            .convert
            .as_ref()
            .map(|convert| convert.container.clone())
            .unwrap_or_else(|| "mp4".into()),
        _ => "mp4".into(),
    };
    let output = Path::new(&config.output_dir).join(format!("{stem}.{extension}"));
    match config.kind {
        crate::domain::models::BatchKind::Convert => Ok(OperationRequest::Convert {
            input: input.into(),
            output: path_str(&output),
            config: config.convert.clone().unwrap_or_default(),
        }),
        crate::domain::models::BatchKind::Filter => Ok(OperationRequest::Filter {
            input: input.into(),
            output: path_str(&output),
            config: config.filter.clone().unwrap_or_default(),
        }),
        crate::domain::models::BatchKind::Audio => Ok(OperationRequest::Audio {
            config: AudioConfig {
                input: input.into(),
                output: path_str(&output),
                ..config.audio.clone().unwrap_or_default()
            },
        }),
        crate::domain::models::BatchKind::Trim => {
            let segment = config
                .trim
                .clone()
                .ok_or_else(|| AppError::InvalidInput("批量剪辑需要设置起止时间".into()))?;
            let mut segment = segment;
            if segment.output_name.trim().is_empty() {
                segment.output_name = format!("{stem}.mp4");
            }
            Ok(OperationRequest::Trim {
                config: crate::domain::models::TrimConfig {
                    input: input.into(),
                    output_dir: config.output_dir.clone(),
                    segments: vec![segment],
                    lossless: config.trim_lossless,
                },
            })
        }
    }
}

fn validate_paths<T: AsRef<str>>(paths: &[T]) -> Result<(), AppError> {
    for path in paths {
        if path.as_ref().trim().is_empty() {
            return Err(AppError::InvalidInput("文件路径不能为空".into()));
        }
    }
    Ok(())
}

fn path_str(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

fn output_extension(input: &str) -> String {
    Path::new(input)
        .extension()
        .map(|value| value.to_string_lossy().to_string())
        .unwrap_or_else(|| "mp4".into())
}

fn muxer_name(container: &str) -> String {
    match container {
        "mkv" => "matroska".into(),
        other => other.into(),
    }
}

fn escape_single_quote(value: &str) -> String {
    value.replace('\'', "'\\''")
}

fn escape_filter_text(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace(':', "\\:")
        .replace('\'', "\\'")
}

fn escape_filter_path(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace('\'', "\\'")
        .replace(':', "\\:")
}

fn position_expr(position: &str) -> (&'static str, &'static str) {
    match position {
        "top_left" => ("10", "10"),
        "top_right" => ("w-tw-10", "10"),
        "bottom_left" => ("10", "h-th-10"),
        "center" => ("(w-tw)/2", "(h-th)/2"),
        _ => ("w-tw-10", "h-th-10"),
    }
}

fn clamp_atempo(speed: f64) -> f64 {
    speed.clamp(0.5, 100.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::models::{
        AdvancedMode, AudioMode, BatchKind, ConvertConfig, MergeConfig, SubtitleConfig, TrimConfig,
    };

    #[test]
    fn 转换命令包含关键编码参数() {
        let request = OperationRequest::Convert {
            input: "in.mp4".into(),
            output: "out.mkv".into(),
            config: ConvertConfig {
                container: "mkv".into(),
                ..ConvertConfig::default()
            },
        };
        let args = CommandBuilder::build(&request, &NoopRuntime).unwrap();
        let joined = args.join(" ");
        assert!(joined.contains("-i in.mp4"));
        assert!(joined.contains("-c:v libx264"));
        assert!(joined.contains("-preset medium"));
        assert!(joined.contains("-f matroska"));
        assert!(joined.contains("out.mkv"));
    }

    #[test]
    fn 滤镜命令包含缩放与颜色参数() {
        let config = FilterConfig {
            scale_width: Some(1280),
            scale_height: Some(720),
            brightness: 0.1,
            ..FilterConfig::default()
        };
        let args = CommandBuilder::build(
            &OperationRequest::Filter {
                input: "in.mp4".into(),
                output: "out.mp4".into(),
                config,
            },
            &NoopRuntime,
        )
        .unwrap();
        assert!(args.join(" ").contains("scale=1280:720"));
        assert!(args.join(" ").contains("eq=brightness=0.1"));
    }

    #[test]
    fn 剪辑命令支持无损复制() {
        let request = OperationRequest::Trim {
            config: TrimConfig {
                input: "in.mp4".into(),
                output_dir: "out".into(),
                segments: vec![crate::domain::models::TrimSegment {
                    start_secs: 1.0,
                    duration_secs: 2.0,
                    output_name: "clip.mp4".into(),
                }],
                lossless: true,
            },
        };
        let args = CommandBuilder::build(&request, &NoopRuntime).unwrap();
        let joined = args.join(" ");
        assert!(joined.contains("-ss 1"));
        assert!(joined.contains("-t 2"));
        assert!(joined.contains("-c copy"));
    }

    #[test]
    fn 合并命令使用concat复用器() {
        let request = OperationRequest::Merge {
            config: MergeConfig {
                inputs: vec!["a.mp4".into(), "b.mp4".into()],
                output: "out.mp4".into(),
                normalize: false,
            },
        };
        let args = CommandBuilder::build(&request, &NoopRuntime).unwrap();
        let joined = args.join(" ");
        assert!(joined.contains("-f concat"));
        assert!(joined.contains("-c copy"));
    }

    #[test]
    fn 滤镜支持水印速度和反转() {
        let config = FilterConfig {
            watermark_text: Some("test:logo".into()),
            speed: 2.0,
            reverse: true,
            ..FilterConfig::default()
        };
        let args = CommandBuilder::build(
            &OperationRequest::Filter {
                input: "in.mp4".into(),
                output: "out.mp4".into(),
                config,
            },
            &NoopRuntime,
        )
        .unwrap();
        let joined = args.join(" ");
        assert!(joined.contains("drawtext="));
        assert!(joined.contains("setpts=PTS/2"));
        assert!(joined.contains("reverse"));
    }

    #[test]
    fn 音频模式生成对应命令() {
        let extract = CommandBuilder::build(
            &OperationRequest::Audio {
                config: AudioConfig {
                    mode: AudioMode::Extract,
                    input: "a.mp4".into(),
                    output: "a.m4a".into(),
                    ..AudioConfig::default()
                },
            },
            &NoopRuntime,
        )
        .unwrap();
        assert!(extract.join(" ").contains("-vn"));

        let replace = CommandBuilder::build(
            &OperationRequest::Audio {
                config: AudioConfig {
                    mode: AudioMode::Replace,
                    input: "a.mp4".into(),
                    secondary_input: Some("new.m4a".into()),
                    output: "out.mp4".into(),
                    ..AudioConfig::default()
                },
            },
            &NoopRuntime,
        )
        .unwrap();
        let joined = replace.join(" ");
        assert!(joined.contains("-map 1:a"));
        assert!(joined.contains("new.m4a"));

        let mix = CommandBuilder::build(
            &OperationRequest::Audio {
                config: AudioConfig {
                    mode: AudioMode::Mix,
                    input: "a.mp4".into(),
                    secondary_input: Some("b.m4a".into()),
                    output: "mix.mp4".into(),
                    ..AudioConfig::default()
                },
            },
            &NoopRuntime,
        )
        .unwrap();
        assert!(mix.join(" ").contains("amix"));
    }

    #[test]
    fn 字幕支持硬编码与封装() {
        let burn = CommandBuilder::build(
            &OperationRequest::Subtitle {
                config: SubtitleConfig {
                    input: "a.mp4".into(),
                    subtitle_path: "sub.srt".into(),
                    output: "burn.mp4".into(),
                    burn: true,
                    style: Some(crate::domain::models::SubtitleStyle::default()),
                },
            },
            &NoopRuntime,
        )
        .unwrap();
        assert!(burn.join(" ").contains("subtitles"));

        let embed = CommandBuilder::build(
            &OperationRequest::Subtitle {
                config: SubtitleConfig {
                    input: "a.mp4".into(),
                    subtitle_path: "sub.ass".into(),
                    output: "embed.mp4".into(),
                    burn: false,
                    style: None,
                },
            },
            &NoopRuntime,
        )
        .unwrap();
        assert!(embed.join(" ").contains("-c:s mov_text"));
    }

    #[test]
    fn 元数据支持清空与标签() {
        let args = CommandBuilder::build(
            &OperationRequest::Metadata {
                input: "a.mp4".into(),
                output: "out.mp4".into(),
                edits: crate::domain::models::MetadataEdit {
                    title: Some("标题".into()),
                    ..Default::default()
                },
                clear_metadata: true,
            },
            &NoopRuntime,
        )
        .unwrap();
        let joined = args.join(" ");
        assert!(joined.contains("-map_metadata -1"));
        assert!(joined.contains("title=标题"));
    }

    #[test]
    fn 高级功能生成对应滤镜() {
        let screenshot = CommandBuilder::build(
            &OperationRequest::Advanced {
                config: crate::domain::models::AdvancedConfig {
                    mode: AdvancedMode::Screenshot,
                    input: "a.mp4".into(),
                    output: "a.png".into(),
                    time_secs: 3.0,
                    ..Default::default()
                },
            },
            &NoopRuntime,
        )
        .unwrap();
        assert!(screenshot.join(" ").contains("-frames:v 1"));

        let gif = CommandBuilder::build(
            &OperationRequest::Advanced {
                config: crate::domain::models::AdvancedConfig {
                    mode: AdvancedMode::Gif,
                    input: "a.mp4".into(),
                    output: "a.gif".into(),
                    fps: 10.0,
                    ..Default::default()
                },
            },
            &NoopRuntime,
        )
        .unwrap();
        assert!(gif.join(" ").contains("fps=10"));

        let stabilize = CommandBuilder::build(
            &OperationRequest::Advanced {
                config: crate::domain::models::AdvancedConfig {
                    mode: AdvancedMode::Stabilize,
                    input: "a.mp4".into(),
                    output: "stable.mp4".into(),
                    ..Default::default()
                },
            },
            &NoopRuntime,
        )
        .unwrap();
        assert!(stabilize.join(" ").contains("deshake"));
    }

    #[test]
    fn 批量参数生成逐文件操作() {
        let config = crate::domain::models::BatchConfig {
            inputs: vec!["a.mp4".into(), "b.mp4".into()],
            output_dir: "out".into(),
            kind: BatchKind::Convert,
            convert: Some(ConvertConfig::default()),
            filter: None,
            audio: None,
            trim: None,
            trim_lossless: true,
            max_concurrency: 2,
        };
        let operation = batch_operation(&config, "a.mp4", 0).unwrap();
        assert!(matches!(
            operation,
            OperationRequest::Convert {
                output,
                ..
            } if output.ends_with("a.mp4")
        ));
    }

    #[test]
    fn 路径校验拒绝空值() {
        assert!(validate_paths(&["in.mp4", ""]).is_err());
        assert_eq!(muxer_name("mkv"), "matroska");
        assert_eq!(position_expr("center"), ("(w-tw)/2", "(h-th)/2"));
    }

    #[test]
    fn cbr模式生成码率约束() {
        let args = CommandBuilder::build(
            &OperationRequest::Convert {
                input: "in.mp4".into(),
                output: "out.mp4".into(),
                config: ConvertConfig {
                    bitrate_mode: crate::domain::models::BitrateMode::Cbr,
                    ..ConvertConfig::default()
                },
            },
            &NoopRuntime,
        )
        .unwrap();
        let joined = args.join(" ");
        assert!(joined.contains("-minrate"));
        assert!(joined.contains("-maxrate"));
        assert!(joined.contains("-bufsize"));
    }

    #[test]
    fn 画中画使用复杂滤镜图() {
        let config = FilterConfig {
            overlay: Some(crate::domain::models::OverlayConfig {
                overlay_path: "logo.png".into(),
                x: "10".into(),
                y: "10".into(),
                opacity: 0.8,
                start_secs: Some(0.0),
                end_secs: Some(5.0),
            }),
            ..FilterConfig::default()
        };
        let args = CommandBuilder::build(
            &OperationRequest::Filter {
                input: "in.mp4".into(),
                output: "out.mp4".into(),
                config,
            },
            &NoopRuntime,
        )
        .unwrap();
        let joined = args.join(" ");
        assert!(joined.contains("-filter_complex"));
        assert!(joined.contains("overlay="));
    }

    #[test]
    fn 音量归一化与音频滤镜完整() {
        let args = CommandBuilder::build(
            &OperationRequest::Audio {
                config: AudioConfig {
                    mode: AudioMode::Volume,
                    input: "a.mp4".into(),
                    output: "a.m4a".into(),
                    sample_rate: Some(48000),
                    channels: Some(2),
                    normalize: true,
                    denoise: true,
                    echo_removal: true,
                    equalizer_presets: vec!["-2".into()],
                    ..AudioConfig::default()
                },
            },
            &NoopRuntime,
        )
        .unwrap();
        let joined = args.join(" ");
        assert!(joined.contains("loudnorm"));
        assert!(joined.contains("afftdn"));
        assert!(joined.contains("equalizer"));
        assert!(joined.contains("-ar 48000"));
        assert!(joined.contains("-ac 2"));
    }

    #[test]
    fn 字幕样式生成force_style() {
        let args = CommandBuilder::build(
            &OperationRequest::Subtitle {
                config: SubtitleConfig {
                    input: "a.mp4".into(),
                    subtitle_path: "sub.ass".into(),
                    output: "burn.mp4".into(),
                    burn: true,
                    style: Some(crate::domain::models::SubtitleStyle {
                        font_name: "Noto Sans".into(),
                        font_size: 28,
                        primary_color: "&H00FFFFFF".into(),
                        position: "2".into(),
                    }),
                },
            },
            &NoopRuntime,
        )
        .unwrap();
        let joined = args.join(" ");
        assert!(joined.contains("force_style"));
        assert!(joined.contains("FontSize=28"));
    }

    #[test]
    fn 去水印生成delogo参数() {
        let args = CommandBuilder::build(
            &OperationRequest::Advanced {
                config: crate::domain::models::AdvancedConfig {
                    mode: AdvancedMode::RemoveWatermark,
                    input: "a.mp4".into(),
                    output: "clean.mp4".into(),
                    watermark_x: Some(20),
                    watermark_y: Some(30),
                    watermark_width: Some(120),
                    watermark_height: Some(40),
                    ..Default::default()
                },
            },
            &NoopRuntime,
        )
        .unwrap();
        assert!(args.join(" ").contains("delogo=x=20:y=30:w=120:h=40"));
    }

    #[test]
    fn 批量剪辑生成单片段请求() {
        let config = crate::domain::models::BatchConfig {
            inputs: vec!["a.mp4".into()],
            output_dir: "out".into(),
            kind: BatchKind::Trim,
            convert: None,
            filter: None,
            audio: None,
            trim: Some(crate::domain::models::TrimSegment {
                start_secs: 1.0,
                duration_secs: 2.0,
                output_name: String::new(),
            }),
            trim_lossless: true,
            max_concurrency: 1,
        };
        let operation = batch_operation(&config, "a.mp4", 0).unwrap();
        assert!(matches!(
            operation,
            OperationRequest::Trim { config } if config.segments[0].output_name == "a.mp4"
        ));
    }
}
