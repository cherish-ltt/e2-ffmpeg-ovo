# FFmpeg Studio

基于 Tauri 2.0、React 18/19、TypeScript 与 Rust 的跨平台本地视频/音频处理工具。应用内置 Linux FFmpeg 8.1 静态构建，启动时自动解压到用户缓存目录；Windows/macOS 未提供内置包时自动回退到系统 FFmpeg。

## 功能

- 格式转换：MP4、MKV、AVI、MOV、WebM、MPEG 等容器，H.264/H.265/VP9/AV1 编码，CBR/VBR、帧率、分辨率、像素格式与预设。
- 剪辑切割：按起始时间与时长提取多个片段，支持无损 `copy` 模式与精确重编码。
- 合并连接：文件顺序合并，支持直接复制流或统一参数转码。
- 视频滤镜：缩放、裁剪、旋转、翻转、亮度/对比度/饱和度/色相、去噪、锐化、模糊、画中画、文字水印、变速与反向播放。
- 音频处理：提取、替换、音量增益、归一化、格式转换、声道/采样率、降噪、回声消除与多轨混合。
- 字幕处理：SRT/ASS/SSA/VTT 硬编码或外挂封装，支持字体、字号、颜色与对齐。
- 元数据：查看媒体信息，编辑标题、作者、专辑、年份、备注，或清空标签。
- 批量处理：多文件执行相同操作，支持并发数控制、逐文件进度与任务取消。
- 高级功能：视频截图、GIF 生成、delogo 去水印、deshake 稳定、音频波形图。
- 任务队列：Tokio 异步调度、可取消、实时进度事件、已完成/失败/取消任务清理。

## 技术架构

后端按 DDD 与洋葱架构分层：

- `src-tauri/src/domain`：领域实体、值对象、`AppError` 与 `FFmpegRuntime` 端口。
- `src-tauri/src/application`：命令构建器与 `OperationRunner` 用例编排。
- `src-tauri/src/infrastructure`：FFmpeg 运行时、内置包解压、任务队列、日志。
- `src-tauri/src/interface`：Tauri 命令与全局状态。

FFmpeg 集成默认通过可执行文件驱动，保证在当前系统版本下完整可用；`Cargo.toml` 同时预留了可选的 `native-ffmpeg` feature 用于后续切换到 `ffmpeg-next` 原生绑定。

内置 FFmpeg 文件统一放在 `resources/ffmpeg/`：

```text
resources/ffmpeg/
├── linux-x86-64/
├── windows-x86_64/
├── darwin-arm/
└── darwin-x86-64/
```

Rust 启动时会按当前操作系统和 CPU 架构选择对应目录，Linux 优先解压压缩包到用户缓存目录。

## 开发环境

- Rust 1.85+
- Node.js 20+
- npm 10+
- Linux 桌面依赖：WebKitGTK、GTK 3、pkg-config 等

Ubuntu/Debian 下的完整构建依赖：

```bash
sudo apt-get install -y \
  pkg-config build-essential \
  libwebkit2gtk-4.1-dev libgtk-3-dev libglib2.0-dev \
  libgdk-pixbuf-2.0-dev libpango1.0-dev libcairo2-dev \
  libsoup-3.0-dev libjavascriptcoregtk-4.1-dev libxdo-dev \
  libssl-dev librsvg2-dev libayatana-appindicator3-dev \
  liblzma-dev libdbus-1-dev libx11-dev ffmpeg
```

> Linux Wayland 下如遇到 WebKitGTK 的 SIGBUS，应用启动时会自动关闭 DMABUF 与合成渲染路径，无需手动设置环境变量。

## 本地开发

```bash
npm install
npm run tauri dev
```

## 质量检查

```bash
# 前端
npm run lint
npm run build
npm test
npm run format:check

# 后端
cargo check --manifest-path src-tauri/Cargo.toml
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml

# 覆盖率（仅统计本仓库代码，不统计第三方依赖）
cargo llvm-cov --manifest-path src-tauri/Cargo.toml --html
cargo llvm-cov report --manifest-path src-tauri/Cargo.toml --html --fail-under-lines 60

# 禁止未完成占位符
npm run check:no-todo
```

当前本仓库 Rust 行覆盖率约为 77%，领域层与应用层覆盖率约为 87%。

## 开源协议

本项目源码以 [GPL-3.0-or-later](LICENSE) 发布。项目内置 FFmpeg 为 GPL 配置构建，相关许可说明与义务见 [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)。

分发安装包时请同时提供本仓库源码和 FFmpeg 对应源码获取方式。

## 打包

```bash
npm run tauri build
```

Linux 会生成 AppImage，Windows/macOS 会生成 NSIS/DMG。内置 FFmpeg 压缩包通过 Tauri resources 一并打包。

更多使用说明见 [docs/USER_MANUAL.md](docs/USER_MANUAL.md)。
