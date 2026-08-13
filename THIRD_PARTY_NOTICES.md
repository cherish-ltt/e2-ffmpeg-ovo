# Third-Party Notices

本项目的目标码和源码以 [GPL-3.0](LICENSE) 发布。项目内置的 FFmpeg 使用 GPL 配置构建，因此分发安装包时必须遵守 FFmpeg 的 GPL 义务。

## FFmpeg

本项目携带以下 FFmpeg 构建产物：

```text
ffmpeg-n8.1.2-34-g9b6c8969e0-linux64-gpl-8.1.tar.xz
```

- 许可证：GNU General Public License v3.0
- 许可证全文：[THIRD_PARTY_LICENSES/FFMPEG-LICENSE.txt](THIRD_PARTY_LICENSES/FFMPEG-LICENSE.txt)
- 官方源码：<https://ffmpeg.org/download.html>
- 构建配置：启用 GPL 组件（`--enable-gpl`）

使用条款摘要：

- FFmpeg 的版权归其贡献者所有。
- 允许复制、修改和再分发，但必须保留许可证声明。
- 分发 FFmpeg 二进制或与其构成衍生作品的软件时，必须提供对应源码。
- FFmpeg 不提供任何担保。

本项目通过独立进程调用 FFmpeg 可执行文件，并在安装包中附带 FFmpeg 二进制。请在发布安装包时同时提供本仓库源码以及 FFmpeg 对应源码获取方式。

## 主要前端与工具依赖

| 依赖               | 许可证            |
| ------------------ | ----------------- |
| Tauri              | MIT OR Apache-2.0 |
| React              | MIT               |
| Tailwind CSS       | MIT               |
| shadcn/ui 风格组件 | MIT               |
| Radix UI           | MIT               |
| Zustand            | MIT               |
| lucide-react       | ISC               |
| Vite               | MIT               |
| Vitest             | MIT               |

Rust crate 的许可证由各 crate 自行声明，可使用 `cargo metadata` 或 `cargo license` 生成完整清单。

## 本项目许可证

本项目源码以 GPL-3.0-or-later 发布，完整文本见 [LICENSE](LICENSE)。
