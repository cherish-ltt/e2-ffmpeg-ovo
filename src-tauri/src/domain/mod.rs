//! 领域层：核心实体、值对象、错误类型与端口接口。
//!
//! 领域层不依赖 Tauri、tokio 或 FFmpeg 实现细节，所有外部能力通过
//! [`traits::FFmpegRuntime`] 抽象注入。

pub mod error;
pub mod models;
pub mod traits;
