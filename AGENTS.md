# AGENTS.md

本仓库是 FFmpeg Studio：基于 Tauri 2.0、React + TypeScript 与 Rust 的本地媒体处理工具。

## 架构

- `src/`：React 前端，Zustand 管理文件、任务与主题状态，Vitest + Testing Library 测试。
- `src-tauri/src/domain/`：领域实体、`AppError`、`FFmpegRuntime` 端口。
- `src-tauri/src/application/`：`CommandBuilder` 与 `OperationRunner` 用例层。
- `src-tauri/src/infrastructure/`：FFmpeg 运行时、内置包解压、任务队列、日志。
- `src-tauri/src/interface/`：Tauri 命令。

依赖方向始终指向领域层。接口层与应用层不直接依赖 FFmpeg 实现细节，而是通过 `FFmpegRuntime` trait 解耦。

## 开发规范

- 禁止任何未完成标记、占位宏或未实现代码路径。
- Rust 注释使用中文 `///` 或 `//!`，复杂逻辑必须有用途、参数与返回说明。
- Rust 提交前必须通过 `cargo fmt`、`cargo check`、`cargo clippy --all-targets -- -D warnings`、`cargo test`。
- 前端提交前必须通过 `npm run lint`、`npm run build`、`npm test`、`npm run format:check`。
- 覆盖率使用 `cargo llvm-cov --manifest-path src-tauri/Cargo.toml --html`，只统计本仓库 crate，不统计第三方依赖。
- 所有测试必须基于仓库自身代码与内置/系统 FFmpeg，不把导入库作为被测对象。
- 本项目以 GPL-3.0-or-later 发布，修改或分发时必须保留许可证声明。
- 内置 FFmpeg 为 GPL 构建，新增平台资源时必须同步保留其许可证文件与源码获取说明。
- 禁止移除或改写 `LICENSE`、`THIRD_PARTY_NOTICES.md` 与 `THIRD_PARTY_LICENSES/` 中的许可证文本。

## 环境变量与运行时

- Linux 内置包：`resources/ffmpeg/linux-x86-64/ffmpeg-n8.1.2-34-g9b6c8969e0-linux64-gpl-8.1.tar.xz`。
- 跨平台内置资源统一放在 `resources/ffmpeg/`，Rust 通过 `#[cfg(target_os)]` 与 `#[cfg(target_arch)]` 选择对应目录。
- 首次启动会解压到 `$XDG_CACHE_HOME/e2-ffmpeg-ovo/bin`，随后自动使用。
- 未检测到内置包时回退到系统 `ffmpeg`/`ffprobe`。
- Linux 启动阶段会设置 `WEBKIT_DISABLE_COMPOSITING_MODE=1` 与 `WEBKIT_DISABLE_DMABUF_RENDERER=1`，避免 WebKitGTK 在 Wayland 下触发 SIGBUS。
- 日志配置：根目录 `log4rs.yaml`，输出到 `logs/`。

## Git 提交

- 格式：`<type>: <中文描述>`。
- 常用 type：`feat`、`fix`、`docs`、`style`、`refactor`、`perf`、`test`、`build`、`ci`、`chore`、`revert`。
