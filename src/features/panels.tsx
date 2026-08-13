import { useEffect, useState } from "react";
import { Plus } from "lucide-react";

import { Button } from "../components/ui/button";
import { Input } from "../components/ui/input";
import { Progress } from "../components/ui/progress";
import { Separator } from "../components/ui/separator";
import { Textarea } from "../components/ui/textarea";
import { cancelJob, clearCompleted, listJobs, probeMedia, submitJob } from "../lib/tauri";
import { useAppStore } from "../store/useAppStore";
import type {
  AdvancedConfig,
  AdvancedMode,
  AudioConfig,
  AudioMode,
  BatchConfig,
  BatchKind,
  ConvertConfig,
  FilterConfig,
  MediaInfo,
  SubtitleConfig,
  SubtitleStyle,
  TrimSegment,
} from "../types";
import {
  DirectoryPicker,
  Field,
  FilePicker,
  NumberField,
  PanelHeader,
  pickFiles,
  RemoveButton,
  RunButton,
  SavePicker,
  SelectField,
  SliderField,
  SwitchField,
  TextField,
} from "./common";

const VIDEO_FORMATS = [
  { value: "mp4", label: "MP4" },
  { value: "mkv", label: "MKV" },
  { value: "avi", label: "AVI" },
  { value: "mov", label: "MOV" },
  { value: "wmv", label: "WMV" },
  { value: "flv", label: "FLV" },
  { value: "webm", label: "WebM" },
  { value: "mpeg", label: "MPEG" },
];

const VIDEO_CODECS = [
  { value: "libx264", label: "H.264" },
  { value: "libx265", label: "H.265" },
  { value: "libvpx-vp9", label: "VP9" },
  { value: "libaom-av1", label: "AV1" },
];

const AUDIO_CODECS = [
  { value: "aac", label: "AAC" },
  { value: "mp3", label: "MP3" },
  { value: "flac", label: "FLAC" },
  { value: "opus", label: "Opus" },
  { value: "pcm_s16le", label: "WAV" },
];

const PRESETS = [
  { value: "ultrafast", label: "ultrafast" },
  { value: "superfast", label: "superfast" },
  { value: "veryfast", label: "veryfast" },
  { value: "faster", label: "faster" },
  { value: "fast", label: "fast" },
  { value: "medium", label: "medium" },
  { value: "slow", label: "slow" },
  { value: "slower", label: "slower" },
  { value: "veryslow", label: "veryslow" },
];

function defaultConvert(): ConvertConfig {
  return {
    video_codec: "libx264",
    audio_codec: "aac",
    container: "mp4",
    bitrate_mode: "vbr",
    video_bitrate_kbps: 8000,
    audio_bitrate_kbps: 192,
    fps: undefined,
    width: undefined,
    height: undefined,
    keep_aspect_ratio: true,
    pixel_format: "yuv420p",
    preset: "medium",
    hardware_accel: false,
  };
}

function defaultFilter(): FilterConfig {
  return {
    keep_aspect_ratio: true,
    rotate_degrees: 0,
    horizontal_flip: false,
    vertical_flip: false,
    brightness: 0,
    contrast: 1,
    saturation: 1,
    hue: 0,
    denoise: false,
    sharpen: false,
    blur: false,
    watermark_position: "bottom_right",
    watermark_opacity: 0.6,
    speed: 1,
    reverse: false,
  };
}

function defaultAudio(): AudioConfig {
  return {
    mode: "extract",
    input: "",
    output: "",
    codec: "aac",
    sample_rate: 48000,
    channels: 2,
    gain_db: 0,
    normalize: false,
    denoise: false,
    echo_removal: false,
    equalizer_presets: [],
  };
}

function defaultSubtitle(): SubtitleConfig {
  return {
    input: "",
    subtitle_path: "",
    output: "",
    burn: true,
    style: {
      font_name: "PingFang SC",
      font_size: 24,
      primary_color: "&H00FFFFFF",
      position: "2",
    },
  };
}

function defaultAdvanced(): AdvancedConfig {
  return {
    mode: "screenshot",
    input: "",
    output: "",
    time_secs: 1,
    fps: 12,
    start_secs: 0,
    duration_secs: 2,
    width: 640,
    height: 360,
  };
}

function usePrimaryInput(): [string, (value: string) => void] {
  const files = useAppStore((state) => state.files);
  const [input, setInput] = useState(files[0] ?? "");
  useEffect(() => {
    if (files[0]) setInput(files[0]);
  }, [files]);
  return [input, setInput];
}

export function ConvertPanel() {
  const [input, setInput] = usePrimaryInput();
  const [output, setOutput] = useState("");
  const [config, setConfig] = useState<ConvertConfig>(defaultConvert);
  const update = <K extends keyof ConvertConfig>(key: K, value: ConvertConfig[K]) =>
    setConfig((current) => ({ ...current, [key]: value }));

  const run = async () => {
    await submitJob({ type: "convert", input, output, config });
  };

  return (
    <div className="space-y-5">
      <PanelHeader title="格式转换" description="转换视频或音频容器、编码器与质量参数。" />
      <div className="grid gap-4 md:grid-cols-2">
        <Field label="输入文件">
          <FilePicker value={input} onSelect={setInput} />
        </Field>
        <Field label="输出文件">
          <SavePicker value={output} onSelect={setOutput} extensions={[config.container]} />
        </Field>
        <Field label="容器格式" hint="MP4 + H.264 兼容性最高，适合通用播放。">
          <SelectField
            value={config.container}
            onChange={(value) => update("container", value)}
            options={VIDEO_FORMATS}
          />
        </Field>
        <Field
          label="视频编码器"
          hint="H.265 在同等画质下码率约为 H.264 的一半，AV1 压缩率更高但编码更慢。"
        >
          <SelectField
            value={config.video_codec}
            onChange={(value) => update("video_codec", value)}
            options={VIDEO_CODECS}
          />
        </Field>
        <Field label="音频编码器">
          <SelectField
            value={config.audio_codec}
            onChange={(value) => update("audio_codec", value)}
            options={AUDIO_CODECS}
          />
        </Field>
        <Field label="编码预设" hint="medium 平衡画质与速度，slow 压缩率更高但耗时更长。">
          <SelectField
            value={config.preset}
            onChange={(value) => update("preset", value as ConvertConfig["preset"])}
            options={PRESETS}
          />
        </Field>
        <Field label="码率模式">
          <SelectField
            value={config.bitrate_mode}
            onChange={(value) => update("bitrate_mode", value as ConvertConfig["bitrate_mode"])}
            options={[
              { value: "vbr", label: "VBR 可变码率" },
              { value: "cbr", label: "CBR 固定码率" },
            ]}
          />
        </Field>
        <Field label="视频码率 (kbps)" hint="1080p H.264 建议 8000-12000。">
          <NumberField
            value={config.video_bitrate_kbps}
            min={100}
            step={100}
            onChange={(value) => update("video_bitrate_kbps", value)}
          />
        </Field>
        <Field label="音频码率 (kbps)" hint="192kbps 以上可保证较稳定音质。">
          <NumberField
            value={config.audio_bitrate_kbps}
            min={32}
            step={32}
            onChange={(value) => update("audio_bitrate_kbps", value)}
          />
        </Field>
        <Field label="输出帧率" hint="留空表示保持源帧率。">
          <NumberField
            value={config.fps ?? 0}
            min={1}
            max={120}
            onChange={(value) => update("fps", value > 0 ? value : undefined)}
          />
        </Field>
        <Field label="像素格式" hint="通用播放建议使用 yuv420p。">
          <SelectField
            value={config.pixel_format}
            onChange={(value) => update("pixel_format", value)}
            options={[
              { value: "yuv420p", label: "yuv420p" },
              { value: "yuv422p", label: "yuv422p" },
              { value: "yuv444p", label: "yuv444p" },
              { value: "nv12", label: "nv12" },
            ]}
          />
        </Field>
        <Field label="分辨率">
          <div className="grid grid-cols-2 gap-2">
            <NumberField
              value={config.width ?? 0}
              min={0}
              onChange={(value) => update("width", value > 0 ? value : undefined)}
            />
            <NumberField
              value={config.height ?? 0}
              min={0}
              onChange={(value) => update("height", value > 0 ? value : undefined)}
            />
          </div>
        </Field>
        <Field label="保持宽高比" hint="关闭后可能产生拉伸变形。">
          <SwitchField
            checked={config.keep_aspect_ratio}
            onChange={(checked) => update("keep_aspect_ratio", checked)}
          />
        </Field>
        <Field label="硬件加速" hint="检测到 CUDA/QSV/AMF 时自动启用。">
          <SwitchField
            checked={config.hardware_accel}
            onChange={(checked) => update("hardware_accel", checked)}
          />
        </Field>
      </div>
      <RunButton onClick={run} disabled={!input || !output} />
    </div>
  );
}

export function TrimPanel() {
  const [input, setInput] = usePrimaryInput();
  const [outputDir, setOutputDir] = useState("");
  const [lossless, setLossless] = useState(true);
  const [segments, setSegments] = useState<TrimSegment[]>([
    { start_secs: 0, duration_secs: 10, output_name: "" },
  ]);
  const updateSegment = (index: number, patch: Partial<TrimSegment>) => {
    setSegments((current) =>
      current.map((segment, itemIndex) =>
        itemIndex === index ? { ...segment, ...patch } : segment,
      ),
    );
  };

  const run = async () => {
    await submitJob({
      type: "trim",
      config: { input, output_dir: outputDir, segments, lossless },
    });
  };

  return (
    <div className="space-y-5">
      <PanelHeader title="剪辑与切割" description="按时间点提取一个或多个片段，支持无损复制。" />
      <div className="grid gap-4 md:grid-cols-2">
        <Field label="输入文件">
          <FilePicker value={input} onSelect={setInput} />
        </Field>
        <Field label="输出目录">
          <DirectoryPicker value={outputDir} onSelect={setOutputDir} />
        </Field>
        <Field label="无损切割" hint="不重新编码，速度快且画质零损失，适合去除片头片尾。">
          <SwitchField
            checked={lossless}
            onChange={setLossless}
            label={lossless ? "copy 模式" : "重新编码"}
          />
        </Field>
      </div>
      <div className="space-y-2">
        {segments.map((segment, index) => (
          <div
            key={index}
            className="grid gap-2 rounded-md border bg-card p-3 md:grid-cols-[1fr_1fr_1.4fr_auto]"
          >
            <Field label={`片段 ${index + 1} 起始秒`}>
              <NumberField
                value={segment.start_secs}
                min={0}
                step={0.1}
                onChange={(value) => updateSegment(index, { start_secs: value })}
              />
            </Field>
            <Field label="持续时间">
              <NumberField
                value={segment.duration_secs}
                min={0.1}
                step={0.1}
                onChange={(value) => updateSegment(index, { duration_secs: value })}
              />
            </Field>
            <Field label="输出文件名" className="min-w-0">
              <TextField
                value={segment.output_name}
                onChange={(value) => updateSegment(index, { output_name: value })}
                placeholder="留空自动命名"
              />
            </Field>
            <div className="flex items-end justify-end pb-0.5">
              <RemoveButton
                onClick={() =>
                  setSegments((current) => current.filter((_, itemIndex) => itemIndex !== index))
                }
              />
            </div>
          </div>
        ))}
      </div>
      <Button
        variant="outline"
        onClick={() =>
          setSegments((current) => [
            ...current,
            { start_secs: 0, duration_secs: 10, output_name: "" },
          ])
        }
      >
        <Plus className="h-4 w-4" />
        添加片段
      </Button>
      <RunButton onClick={run} disabled={!input || !outputDir || segments.length === 0} />
    </div>
  );
}

export function MergePanel() {
  const files = useAppStore((state) => state.files);
  const [inputs, setInputs] = useState<string[]>([]);
  const [output, setOutput] = useState("");
  const [normalize, setNormalize] = useState(false);

  const addFiles = async () => {
    const selected = await pickFiles(true, [
      "mp4",
      "mkv",
      "avi",
      "mov",
      "wmv",
      "flv",
      "webm",
      "mpeg",
    ]);
    setInputs((current) => Array.from(new Set([...current, ...selected])));
  };

  const run = async () => {
    await submitJob({ type: "merge", config: { inputs, output, normalize } });
  };

  return (
    <div className="space-y-5">
      <PanelHeader title="合并与连接" description="按顺序合并多个媒体文件，必要时统一编码参数。" />
      <div className="grid gap-4 md:grid-cols-2">
        <Field label="合并列表" hint="不同格式合并会自动转码为统一参数，画质可能略有损失。">
          <div className="space-y-2">
            {inputs.map((input) => (
              <div key={input} className="flex items-center gap-2">
                <Input value={input} readOnly className="min-w-0 flex-1" />
                <RemoveButton
                  onClick={() => setInputs((current) => current.filter((item) => item !== input))}
                />
              </div>
            ))}
            <Button variant="outline" onClick={addFiles}>
              <Plus className="h-4 w-4" />
              添加文件
            </Button>
          </div>
        </Field>
        <div className="space-y-4">
          <Field label="输出文件">
            <SavePicker value={output} onSelect={setOutput} extensions={["mp4", "mkv"]} />
          </Field>
          <Field label="统一参数" hint="关闭时直接复制流，仅适用于编码参数一致的文件。">
            <SwitchField checked={normalize} onChange={setNormalize} />
          </Field>
        </div>
      </div>
      {files.length > 0 && inputs.length === 0 ? (
        <Button
          variant="outline"
          onClick={() => setInputs((current) => Array.from(new Set([...current, ...files])))}
        >
          使用文件列表
        </Button>
      ) : null}
      <RunButton onClick={run} disabled={inputs.length < 2 || !output} />
    </div>
  );
}

export function FilterPanel() {
  const [input, setInput] = usePrimaryInput();
  const [output, setOutput] = useState("");
  const [config, setConfig] = useState<FilterConfig>(defaultFilter);
  const [overlayPath, setOverlayPath] = useState("");
  const update = <K extends keyof FilterConfig>(key: K, value: FilterConfig[K]) =>
    setConfig((current) => ({ ...current, [key]: value }));

  const run = async () => {
    await submitJob({
      type: "filter",
      input,
      output,
      config: {
        ...config,
        overlay: overlayPath
          ? {
              overlay_path: overlayPath,
              x: "main_w-overlay_w-20",
              y: "main_h-overlay_h-20",
              opacity: 1,
            }
          : undefined,
      },
    });
  };

  return (
    <div className="space-y-5">
      <PanelHeader
        title="视频滤镜与特效"
        description="缩放、裁剪、旋转、颜色、去噪、锐化、水印与时间特效。"
      />
      <div className="grid gap-4 md:grid-cols-2">
        <Field label="输入文件">
          <FilePicker value={input} onSelect={setInput} />
        </Field>
        <Field label="输出文件">
          <SavePicker value={output} onSelect={setOutput} extensions={["mp4", "mkv"]} />
        </Field>
        <Field label="缩放宽度">
          <NumberField
            value={config.scale_width ?? 0}
            min={0}
            onChange={(value) => update("scale_width", value > 0 ? value : undefined)}
          />
        </Field>
        <Field label="缩放高度">
          <NumberField
            value={config.scale_height ?? 0}
            min={0}
            onChange={(value) => update("scale_height", value > 0 ? value : undefined)}
          />
        </Field>
        <Field label="裁剪 X">
          <NumberField
            value={config.crop_x ?? 0}
            min={0}
            onChange={(value) => update("crop_x", value)}
          />
        </Field>
        <Field label="裁剪 Y">
          <NumberField
            value={config.crop_y ?? 0}
            min={0}
            onChange={(value) => update("crop_y", value)}
          />
        </Field>
        <Field label="裁剪宽">
          <NumberField
            value={config.crop_width ?? 0}
            min={0}
            onChange={(value) => update("crop_width", value > 0 ? value : undefined)}
          />
        </Field>
        <Field label="裁剪高">
          <NumberField
            value={config.crop_height ?? 0}
            min={0}
            onChange={(value) => update("crop_height", value > 0 ? value : undefined)}
          />
        </Field>
        <Field label="旋转角度">
          <SelectField
            value={String(config.rotate_degrees)}
            onChange={(value) => update("rotate_degrees", Number(value))}
            options={[
              { value: "0", label: "0°" },
              { value: "90", label: "90°" },
              { value: "180", label: "180°" },
              { value: "270", label: "270°" },
              { value: "15", label: "15°" },
              { value: "45", label: "45°" },
            ]}
          />
        </Field>
        <Field label="水平翻转">
          <SwitchField
            checked={config.horizontal_flip}
            onChange={(value) => update("horizontal_flip", value)}
          />
        </Field>
        <Field label="垂直翻转">
          <SwitchField
            checked={config.vertical_flip}
            onChange={(value) => update("vertical_flip", value)}
          />
        </Field>
        <Field label="亮度" hint="建议微调，过度调整会导致失真。">
          <SliderField
            value={config.brightness}
            min={-1}
            max={1}
            step={0.05}
            onChange={(value) => update("brightness", value)}
          />
        </Field>
        <Field label="对比度">
          <SliderField
            value={config.contrast}
            min={0.1}
            max={2}
            step={0.05}
            onChange={(value) => update("contrast", value)}
          />
        </Field>
        <Field label="饱和度">
          <SliderField
            value={config.saturation}
            min={0}
            max={2}
            step={0.05}
            onChange={(value) => update("saturation", value)}
          />
        </Field>
        <Field label="色相">
          <SliderField
            value={config.hue}
            min={-180}
            max={180}
            step={5}
            onChange={(value) => update("hue", value)}
          />
        </Field>
        <Field label="去噪">
          <SwitchField checked={config.denoise} onChange={(value) => update("denoise", value)} />
        </Field>
        <Field label="锐化">
          <SwitchField checked={config.sharpen} onChange={(value) => update("sharpen", value)} />
        </Field>
        <Field label="模糊">
          <SwitchField checked={config.blur} onChange={(value) => update("blur", value)} />
        </Field>
        <Field label="播放速度" hint="0.5x-2x 可直接处理，更快需叠加 atempo。">
          <SliderField
            value={config.speed}
            min={0.5}
            max={2}
            step={0.05}
            onChange={(value) => update("speed", value)}
          />
        </Field>
        <Field label="反向播放">
          <SwitchField checked={config.reverse} onChange={(value) => update("reverse", value)} />
        </Field>
        <Field label="叠加图片或视频" hint="用于画中画，默认放置在右下角。">
          <FilePicker value={overlayPath} onSelect={setOverlayPath} placeholder="选择叠加素材" />
        </Field>
        <Field label="文字水印" hint="透明度建议 0.3-0.6，位置建议右下角。">
          <TextField
            value={config.watermark_text ?? ""}
            onChange={(value) => update("watermark_text", value || undefined)}
            placeholder="输入水印文字"
          />
        </Field>
        <Field label="水印位置">
          <SelectField
            value={config.watermark_position}
            onChange={(value) => update("watermark_position", value)}
            options={[
              { value: "top_left", label: "左上" },
              { value: "top_right", label: "右上" },
              { value: "bottom_left", label: "左下" },
              { value: "bottom_right", label: "右下" },
              { value: "center", label: "居中" },
            ]}
          />
        </Field>
        <Field label="水印透明度">
          <SliderField
            value={config.watermark_opacity}
            min={0.1}
            max={1}
            step={0.05}
            onChange={(value) => update("watermark_opacity", value)}
          />
        </Field>
      </div>
      <RunButton onClick={run} disabled={!input || !output} />
    </div>
  );
}

export function AudioPanel() {
  const [input, setInput] = usePrimaryInput();
  const [secondary, setSecondary] = useState("");
  const [output, setOutput] = useState("");
  const [config, setConfig] = useState<AudioConfig>(defaultAudio);
  const update = <K extends keyof AudioConfig>(key: K, value: AudioConfig[K]) =>
    setConfig((current) => ({ ...current, [key]: value }));

  useEffect(() => {
    update("input", input);
    update("secondary_input", secondary || undefined);
  }, [input, secondary]);

  const run = async () => {
    await submitJob({
      type: "audio",
      config: {
        ...config,
        input,
        secondary_input: secondary || undefined,
        output,
      },
    });
  };

  return (
    <div className="space-y-5">
      <PanelHeader title="音频处理" description="提取、替换、音量、格式转换与音频混合。" />
      <div className="grid gap-4 md:grid-cols-2">
        <Field label="输入文件">
          <FilePicker value={input} onSelect={setInput} />
        </Field>
        <Field label="输出文件">
          <SavePicker
            value={output}
            onSelect={setOutput}
            extensions={["m4a", "mp3", "wav", "flac"]}
          />
        </Field>
        <Field label="操作模式">
          <SelectField
            value={config.mode}
            onChange={(value) => update("mode", value as AudioMode)}
            options={[
              { value: "extract", label: "提取音频" },
              { value: "replace", label: "替换音频" },
              { value: "volume", label: "音量调整" },
              { value: "convert", label: "格式转换" },
              { value: "mix", label: "音频混合" },
            ]}
          />
        </Field>
        {(config.mode === "replace" || config.mode === "mix") && (
          <Field label="第二音轨">
            <FilePicker value={secondary} onSelect={setSecondary} placeholder="选择音频" />
          </Field>
        )}
        <Field label="音频编码">
          <SelectField
            value={config.codec}
            onChange={(value) => update("codec", value)}
            options={AUDIO_CODECS}
          />
        </Field>
        <Field label="采样率" hint="44.1kHz 或 48kHz 是常见选择。">
          <SelectField
            value={String(config.sample_rate ?? 0)}
            onChange={(value) => update("sample_rate", Number(value) || undefined)}
            options={[
              { value: "44100", label: "44.1 kHz" },
              { value: "48000", label: "48 kHz" },
              { value: "96000", label: "96 kHz" },
            ]}
          />
        </Field>
        <Field label="声道">
          <SelectField
            value={String(config.channels ?? 2)}
            onChange={(value) => update("channels", Number(value))}
            options={[
              { value: "1", label: "单声道" },
              { value: "2", label: "双声道" },
              { value: "6", label: "5.1" },
            ]}
          />
        </Field>
        {config.mode === "volume" && (
          <>
            <Field label="增益 (dB)">
              <NumberField
                value={config.gain_db}
                min={-30}
                max={30}
                step={0.5}
                onChange={(value) => update("gain_db", value)}
              />
            </Field>
            <Field label="自动归一化" hint="让不同视频音量保持一致，适合制作合集。">
              <SwitchField
                checked={config.normalize}
                onChange={(value) => update("normalize", value)}
              />
            </Field>
          </>
        )}
        <Field label="降噪">
          <SwitchField checked={config.denoise} onChange={(value) => update("denoise", value)} />
        </Field>
        <Field label="回声消除">
          <SwitchField
            checked={config.echo_removal}
            onChange={(value) => update("echo_removal", value)}
          />
        </Field>
      </div>
      <RunButton
        onClick={run}
        disabled={!input || !output || (["replace", "mix"].includes(config.mode) && !secondary)}
      />
    </div>
  );
}

export function SubtitlePanel() {
  const [input, setInput] = usePrimaryInput();
  const [config, setConfig] = useState<SubtitleConfig>(defaultSubtitle);
  const update = <K extends keyof SubtitleConfig>(key: K, value: SubtitleConfig[K]) =>
    setConfig((current) => ({ ...current, [key]: value }));
  const updateStyle = (patch: Partial<SubtitleStyle>) => {
    const current = config.style ?? {
      font_name: "PingFang SC",
      font_size: 24,
      primary_color: "&H00FFFFFF",
      position: "2",
    };
    update("style", { ...current, ...patch });
  };

  useEffect(() => {
    update("input", input);
  }, [input]);

  const run = async () => {
    await submitJob({ type: "subtitle", config });
  };

  return (
    <div className="space-y-5">
      <PanelHeader
        title="字幕处理"
        description="硬编码烧录或封装外挂字幕，支持 SRT、ASS、SSA、VTT。"
      />
      <div className="grid gap-4 md:grid-cols-2">
        <Field label="视频文件">
          <FilePicker value={input} onSelect={setInput} />
        </Field>
        <Field label="字幕文件">
          <FilePicker
            value={config.subtitle_path}
            onSelect={(value) => update("subtitle_path", value)}
            placeholder="选择 SRT/ASS/VTT"
            extensions={["srt", "ass", "ssa", "vtt"]}
          />
        </Field>
        <Field label="输出文件">
          <SavePicker
            value={config.output}
            onSelect={(value) => update("output", value)}
            extensions={["mp4", "mkv"]}
          />
        </Field>
        <Field label="嵌入方式" hint="硬编码会永久烧录到画面，外挂字幕可关闭。">
          <SwitchField
            checked={config.burn}
            onChange={(value) => update("burn", value)}
            label={config.burn ? "硬编码" : "外挂封装"}
          />
        </Field>
        <Field label="字体">
          <TextField
            value={config.style?.font_name ?? ""}
            onChange={(value) => updateStyle({ font_name: value })}
          />
        </Field>
        <Field label="字号">
          <NumberField
            value={config.style?.font_size ?? 24}
            min={8}
            max={96}
            onChange={(value) => updateStyle({ font_size: value })}
          />
        </Field>
        <Field label="颜色">
          <TextField
            value={config.style?.primary_color ?? ""}
            onChange={(value) => updateStyle({ primary_color: value })}
          />
        </Field>
        <Field label="对齐">
          <SelectField
            value={config.style?.position ?? "2"}
            onChange={(value) => updateStyle({ position: value })}
            options={[
              { value: "1", label: "左下" },
              { value: "2", label: "底部居中" },
              { value: "3", label: "右下" },
              { value: "5", label: "顶部居中" },
            ]}
          />
        </Field>
      </div>
      <RunButton
        onClick={run}
        disabled={!config.input || !config.subtitle_path || !config.output}
      />
    </div>
  );
}

export function MetadataPanel() {
  const [input, setInput] = usePrimaryInput();
  const [output, setOutput] = useState("");
  const [title, setTitle] = useState("");
  const [artist, setArtist] = useState("");
  const [album, setAlbum] = useState("");
  const [year, setYear] = useState("");
  const [comment, setComment] = useState("");
  const [clear, setClear] = useState(false);
  const [info, setInfo] = useState<MediaInfo | null>(null);

  useEffect(() => {
    if (input) {
      probeMedia(input)
        .then(setInfo)
        .catch(() => undefined);
    }
  }, [input]);

  const run = async () => {
    await submitJob({
      type: "metadata",
      input,
      output,
      edits: { title, artist, album, year, comment },
      clear_metadata: clear,
    });
  };

  return (
    <div className="space-y-5">
      <PanelHeader title="元数据操作" description="查看媒体信息并编辑标题、作者、专辑等标签。" />
      <div className="grid gap-4 md:grid-cols-2">
        <Field label="输入文件">
          <FilePicker value={input} onSelect={setInput} />
        </Field>
        <Field label="输出文件">
          <SavePicker value={output} onSelect={setOutput} extensions={["mp4", "mkv", "m4a"]} />
        </Field>
        <Field label="标题">
          <TextField value={title} onChange={setTitle} />
        </Field>
        <Field label="作者">
          <TextField value={artist} onChange={setArtist} />
        </Field>
        <Field label="专辑">
          <TextField value={album} onChange={setAlbum} />
        </Field>
        <Field label="年份">
          <TextField value={year} onChange={setYear} />
        </Field>
        <Field label="备注">
          <Textarea value={comment} onChange={(event) => setComment(event.currentTarget.value)} />
        </Field>
        <Field label="清空原有元数据" hint="元数据不影响画质，仅用于文件管理。">
          <SwitchField checked={clear} onChange={setClear} />
        </Field>
      </div>
      {info ? (
        <div className="rounded-md border bg-card p-4">
          <div className="grid gap-2 text-sm md:grid-cols-4">
            <span>容器: {info.container}</span>
            <span>时长: {formatDuration(info.duration_secs ?? 0)}</span>
            <span>大小: {formatBytes(info.size_bytes)}</span>
            <span>码率: {info.bit_rate ? `${Math.round(info.bit_rate / 1000)} kbps` : "-"}</span>
          </div>
          <Separator className="my-3" />
          <div className="space-y-1">
            {info.streams.map((stream) => (
              <div
                key={stream.index}
                className="flex flex-wrap gap-x-4 text-xs text-muted-foreground"
              >
                <span>{stream.kind}</span>
                <span>{stream.codec}</span>
                {stream.width ? (
                  <span>
                    {stream.width}x{stream.height}
                  </span>
                ) : null}
                {stream.sample_rate ? <span>{stream.sample_rate} Hz</span> : null}
                {stream.duration_secs ? <span>{formatDuration(stream.duration_secs)}</span> : null}
              </div>
            ))}
          </div>
        </div>
      ) : null}
      <RunButton onClick={run} disabled={!input || !output} />
    </div>
  );
}

export function BatchPanel() {
  const files = useAppStore((state) => state.files);
  const [inputs, setInputs] = useState<string[]>([]);
  const [outputDir, setOutputDir] = useState("");
  const [kind, setKind] = useState<BatchKind>("convert");
  const [convert, setConvert] = useState<ConvertConfig>(defaultConvert);
  const [filter] = useState<FilterConfig>(defaultFilter);
  const [audio] = useState<AudioConfig>(defaultAudio);
  const [trimStart, setTrimStart] = useState(0);
  const [trimDuration, setTrimDuration] = useState(10);
  const [trimLossless, setTrimLossless] = useState(true);
  const [maxConcurrency, setMaxConcurrency] = useState(2);

  const addFiles = async () => {
    const selected = await pickFiles(true);
    setInputs((current) => Array.from(new Set([...current, ...selected])));
  };

  const run = async () => {
    const config: BatchConfig = {
      inputs,
      output_dir: outputDir,
      kind,
      convert: kind === "convert" ? convert : undefined,
      filter: kind === "filter" ? filter : undefined,
      audio: kind === "audio" ? { ...audio, input: "", output: "" } : undefined,
      trim:
        kind === "trim"
          ? { start_secs: trimStart, duration_secs: trimDuration, output_name: "" }
          : undefined,
      trim_lossless: trimLossless,
      max_concurrency: maxConcurrency,
    };
    await submitJob({ type: "batch", config });
  };

  return (
    <div className="space-y-5">
      <PanelHeader title="批量处理" description="对多个文件执行相同操作，并控制并行任务数。" />
      <div className="grid gap-4 md:grid-cols-2">
        <Field label="批量文件">
          <div className="space-y-2">
            {inputs.map((input) => (
              <div key={input} className="flex items-center gap-2">
                <Input value={input} readOnly className="min-w-0 flex-1" />
                <RemoveButton
                  onClick={() => setInputs((current) => current.filter((item) => item !== input))}
                />
              </div>
            ))}
            <Button variant="outline" onClick={addFiles}>
              <Plus className="h-4 w-4" />
              添加文件
            </Button>
          </div>
        </Field>
        <div className="space-y-4">
          <Field label="输出目录">
            <DirectoryPicker value={outputDir} onSelect={setOutputDir} />
          </Field>
          <Field label="批量操作">
            <SelectField
              value={kind}
              onChange={(value) => setKind(value as BatchKind)}
              options={[
                { value: "convert", label: "格式转换" },
                { value: "filter", label: "滤镜特效" },
                { value: "audio", label: "音频处理" },
                { value: "trim", label: "剪辑切割" },
              ]}
            />
          </Field>
          <Field label="最大并发数" hint="建议设置为 CPU 核心数的一半。">
            <NumberField value={maxConcurrency} min={1} max={32} onChange={setMaxConcurrency} />
          </Field>
        </div>
      </div>
      {kind === "convert" ? (
        <div className="grid gap-4 md:grid-cols-3">
          <Field label="容器">
            <SelectField
              value={convert.container}
              onChange={(value) => setConvert({ ...convert, container: value })}
              options={VIDEO_FORMATS}
            />
          </Field>
          <Field label="视频编码器">
            <SelectField
              value={convert.video_codec}
              onChange={(value) => setConvert({ ...convert, video_codec: value })}
              options={VIDEO_CODECS}
            />
          </Field>
          <Field label="预设">
            <SelectField
              value={convert.preset}
              onChange={(value) =>
                setConvert({ ...convert, preset: value as ConvertConfig["preset"] })
              }
              options={PRESETS}
            />
          </Field>
        </div>
      ) : null}
      {kind === "trim" ? (
        <div className="grid gap-4 md:grid-cols-3">
          <Field label="起始时间">
            <NumberField value={trimStart} min={0} step={0.1} onChange={setTrimStart} />
          </Field>
          <Field label="持续时间">
            <NumberField value={trimDuration} min={0.1} step={0.1} onChange={setTrimDuration} />
          </Field>
          <Field label="无损切割">
            <SwitchField checked={trimLossless} onChange={setTrimLossless} />
          </Field>
        </div>
      ) : null}
      {files.length > 0 && inputs.length === 0 ? (
        <Button variant="outline" onClick={() => setInputs(Array.from(new Set(files)))}>
          使用文件列表
        </Button>
      ) : null}
      <RunButton onClick={run} disabled={inputs.length === 0 || !outputDir} />
    </div>
  );
}

export function AdvancedPanel() {
  const [input, setInput] = usePrimaryInput();
  const [output, setOutput] = useState("");
  const [config, setConfig] = useState<AdvancedConfig>(defaultAdvanced);
  const update = <K extends keyof AdvancedConfig>(key: K, value: AdvancedConfig[K]) =>
    setConfig((current) => ({ ...current, [key]: value }));

  useEffect(() => {
    update("input", input);
  }, [input]);

  const run = async () => {
    await submitJob({ type: "advanced", config: { ...config, input, output } });
  };

  return (
    <div className="space-y-5">
      <PanelHeader title="高级功能" description="截图、GIF、去水印、视频稳定与音频波形图。" />
      <div className="grid gap-4 md:grid-cols-2">
        <Field label="输入文件">
          <FilePicker value={input} onSelect={setInput} />
        </Field>
        <Field label="输出文件">
          <SavePicker
            value={output}
            onSelect={setOutput}
            extensions={
              config.mode === "gif"
                ? ["gif"]
                : config.mode === "waveform" || config.mode === "screenshot"
                  ? ["png", "jpg"]
                  : ["mp4", "mkv"]
            }
          />
        </Field>
        <Field label="功能">
          <SelectField
            value={config.mode}
            onChange={(value) => update("mode", value as AdvancedMode)}
            options={[
              { value: "screenshot", label: "视频截图" },
              { value: "gif", label: "GIF 动图" },
              { value: "remove_watermark", label: "去水印" },
              { value: "stabilize", label: "视频稳定" },
              { value: "waveform", label: "音频波形图" },
            ]}
          />
        </Field>
        {config.mode === "screenshot" && (
          <Field label="截图时间点">
            <NumberField
              value={config.time_secs}
              min={0}
              step={0.1}
              onChange={(value) => update("time_secs", value)}
            />
          </Field>
        )}
        {config.mode === "gif" && (
          <>
            <Field label="开始时间">
              <NumberField
                value={config.start_secs}
                min={0}
                step={0.1}
                onChange={(value) => update("start_secs", value)}
              />
            </Field>
            <Field label="时长">
              <NumberField
                value={config.duration_secs}
                min={0.1}
                step={0.1}
                onChange={(value) => update("duration_secs", value)}
              />
            </Field>
            <Field label="帧率" hint="降低帧率和分辨率可显著减小 GIF 文件大小。">
              <NumberField
                value={config.fps}
                min={1}
                max={60}
                onChange={(value) => update("fps", value)}
              />
            </Field>
            <Field label="宽度">
              <NumberField
                value={config.width ?? 0}
                min={0}
                onChange={(value) => update("width", value || undefined)}
              />
            </Field>
            <Field label="高度">
              <NumberField
                value={config.height ?? 0}
                min={0}
                onChange={(value) => update("height", value || undefined)}
              />
            </Field>
          </>
        )}
        {config.mode === "remove_watermark" && (
          <>
            <Field label="水印区域 X">
              <NumberField
                value={config.watermark_x ?? 0}
                min={0}
                onChange={(value) => update("watermark_x", value)}
              />
            </Field>
            <Field label="水印区域 Y">
              <NumberField
                value={config.watermark_y ?? 0}
                min={0}
                onChange={(value) => update("watermark_y", value)}
              />
            </Field>
            <Field label="区域宽度">
              <NumberField
                value={config.watermark_width ?? 100}
                min={1}
                onChange={(value) => update("watermark_width", value)}
              />
            </Field>
            <Field label="区域高度">
              <NumberField
                value={config.watermark_height ?? 40}
                min={1}
                onChange={(value) => update("watermark_height", value)}
              />
            </Field>
          </>
        )}
      </div>
      <RunButton onClick={run} disabled={!input || !output} />
    </div>
  );
}

export function TasksPanel() {
  const jobs = useAppStore((state) => state.jobs);
  const upsertJob = useAppStore((state) => state.upsertJob);

  useEffect(() => {
    listJobs()
      .then((snapshots) => snapshots.forEach((snapshot) => upsertJob(snapshot)))
      .catch(() => undefined);
  }, [upsertJob]);

  return (
    <div className="space-y-5">
      <PanelHeader title="任务队列" description="查看处理进度、取消任务并清理已完成项。" />
      <div className="flex items-center justify-between">
        <span className="text-sm text-muted-foreground">共 {jobs.length} 个任务</span>
        <Button variant="outline" size="sm" onClick={() => void clearCompleted()}>
          清理已完成
        </Button>
      </div>
      <div className="space-y-2">
        {jobs.map((job) => (
          <div key={job.id} className="rounded-md border bg-card p-3">
            <div className="flex items-center justify-between gap-3">
              <div className="min-w-0">
                <p className="truncate text-sm font-medium">{job.label}</p>
                <p className="text-xs text-muted-foreground">{job.id}</p>
              </div>
              <div className="flex shrink-0 items-center gap-2">
                {job.status.state === "running" ? (
                  <Button variant="ghost" size="sm" onClick={() => void cancelJob(job.id)}>
                    取消
                  </Button>
                ) : null}
                <StatusBadge status={job.status.state} />
              </div>
            </div>
            {job.status.state === "running" ? (
              <div className="mt-2 flex items-center gap-3">
                <Progress value={job.status.progress} className="flex-1" />
                <span className="w-12 text-right text-xs tabular-nums text-muted-foreground">
                  {job.status.progress}%
                </span>
              </div>
            ) : null}
            {job.status.state === "failed" ? (
              <p className="mt-2 break-words text-xs text-destructive">{job.status.message}</p>
            ) : null}
            {job.status.state === "completed" ? (
              <p className="mt-2 truncate text-xs text-success">{job.status.output}</p>
            ) : null}
          </div>
        ))}
        {jobs.length === 0 ? (
          <div className="rounded-md border border-dashed bg-card/50 p-8 text-center text-sm text-muted-foreground">
            暂无任务
          </div>
        ) : null}
      </div>
    </div>
  );
}

function StatusBadge({ status }: { status: string }) {
  const color = {
    queued: "bg-muted text-muted-foreground",
    running: "bg-primary text-primary-foreground",
    completed: "bg-success text-white",
    failed: "bg-destructive text-white",
    cancelled: "bg-muted text-muted-foreground",
  }[status];
  const label = {
    queued: "等待中",
    running: "处理中",
    completed: "已完成",
    failed: "失败",
    cancelled: "已取消",
  }[status];
  return <span className={`rounded-full px-2.5 py-1 text-xs font-medium ${color}`}>{label}</span>;
}

function formatBytes(bytes: number) {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 ** 2) return `${(bytes / 1024).toFixed(1)} KB`;
  if (bytes < 1024 ** 3) return `${(bytes / 1024 ** 2).toFixed(1)} MB`;
  return `${(bytes / 1024 ** 3).toFixed(2)} GB`;
}

function formatDuration(seconds: number) {
  const hours = Math.floor(seconds / 3600);
  const minutes = Math.floor((seconds % 3600) / 60);
  const secs = Math.floor(seconds % 60);
  return hours > 0
    ? `${hours}:${String(minutes).padStart(2, "0")}:${String(secs).padStart(2, "0")}`
    : `${minutes}:${String(secs).padStart(2, "0")}`;
}
