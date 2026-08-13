//! Tauri 命令定义。

use std::path::Path;
use std::sync::Arc;

use tauri::State;
use uuid::Uuid;

use crate::domain::error::AppError;
use crate::domain::models::{JobSnapshot, OperationRequest, RuntimeInfo};
use crate::domain::traits::FFmpegRuntime;
use crate::infrastructure::ffmpeg_runtime::FfmpegRuntime;
use crate::infrastructure::task_manager::TaskManager;

/// 全局应用状态。
pub struct AppState {
    pub runtime: Arc<FfmpegRuntime>,
    pub tasks: Arc<TaskManager>,
}

/// 探测媒体文件信息。
#[tauri::command]
pub fn probe_media(
    state: State<'_, AppState>,
    path: String,
) -> Result<crate::domain::models::MediaInfo, AppError> {
    state.runtime.probe(Path::new(&path))
}

/// 提交任务到队列。
#[tauri::command]
pub fn submit_job(state: State<'_, AppState>, request: OperationRequest) -> Result<Uuid, AppError> {
    state.tasks.submit(request)
}

/// 取消任务。
#[tauri::command]
pub fn cancel_job(state: State<'_, AppState>, id: String) -> Result<(), AppError> {
    let id = Uuid::parse_str(&id).map_err(|_| AppError::InvalidInput("任务 ID 无效".into()))?;
    state.tasks.cancel(id)
}

/// 获取全部任务快照。
#[tauri::command]
pub fn list_jobs(state: State<'_, AppState>) -> Result<Vec<JobSnapshot>, AppError> {
    state.tasks.snapshots()
}

/// 清理已结束任务。
#[tauri::command]
pub fn clear_completed(state: State<'_, AppState>) -> Result<(), AppError> {
    state.tasks.clear_completed()
}

/// 获取 FFmpeg 运行时信息。
#[tauri::command]
pub fn runtime_info(state: State<'_, AppState>) -> Result<RuntimeInfo, AppError> {
    Ok(state.runtime.info())
}
