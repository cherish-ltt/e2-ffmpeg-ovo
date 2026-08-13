//! 领域层端口接口。

use std::path::Path;

use crate::domain::error::AppError;
use crate::domain::models::MediaInfo;

/// 进度回调：接收 0-100 百分比和阶段说明。
pub type ProgressCallback = dyn FnMut(u8, &str) + Send + 'static;

/// FFmpeg 运行时端口。应用层只依赖此 trait，不依赖具体实现。
pub trait FFmpegRuntime: Send + Sync {
    /// 探测媒体文件信息。
    fn probe(&self, path: &Path) -> Result<MediaInfo, AppError>;

    /// 执行一次无进度回调的 FFmpeg 操作。
    fn run(&self, args: &[String]) -> Result<std::process::Output, AppError>;

    /// 执行 FFmpeg 操作并实时上报进度。
    fn run_with_progress(
        &self,
        args: &[String],
        duration_hint: Option<f64>,
        on_progress: &mut ProgressCallback,
        cancelled: &std::sync::atomic::AtomicBool,
    ) -> Result<(), AppError>;
}
