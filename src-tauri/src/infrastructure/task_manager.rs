//! 基于 tokio 的生产者-消费者任务队列。

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, RwLock};
use std::time::{SystemTime, UNIX_EPOCH};

use tauri::{AppHandle, Emitter};
use tokio::sync::{mpsc, Semaphore};
use tracing::{error, info};
use uuid::Uuid;

use crate::application::use_cases::OperationRunner;
use crate::domain::error::AppError;
use crate::domain::models::{JobSnapshot, JobStatus, OperationRequest};
use crate::infrastructure::ffmpeg_runtime::FfmpegRuntime;

pub(crate) struct JobMessage {
    id: Uuid,
    request: OperationRequest,
}

/// 任务管理器维护队列状态、取消标志和进度快照。
pub struct TaskManager {
    runtime: Arc<FfmpegRuntime>,
    tx: mpsc::UnboundedSender<JobMessage>,
    snapshots: Arc<RwLock<HashMap<Uuid, JobSnapshot>>>,
    stops: Arc<Mutex<HashMap<Uuid, Arc<AtomicBool>>>>,
}

impl TaskManager {
    pub(crate) fn new(runtime: Arc<FfmpegRuntime>, tx: mpsc::UnboundedSender<JobMessage>) -> Self {
        Self {
            runtime,
            tx,
            snapshots: Arc::new(RwLock::new(HashMap::new())),
            stops: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// 启动指定数量的并行 worker。
    pub(crate) fn start_workers(
        self: &Arc<Self>,
        app: AppHandle,
        max_concurrency: usize,
        rx: mpsc::UnboundedReceiver<JobMessage>,
        runtime_handle: tokio::runtime::Handle,
    ) {
        let semaphore = Arc::new(Semaphore::new(max_concurrency.max(1)));
        let manager = Arc::clone(self);
        runtime_handle.spawn(async move {
            let mut rx = rx;
            while let Some(message) = rx.recv().await {
                let permit = match semaphore.clone().acquire_owned().await {
                    Ok(permit) => permit,
                    Err(_) => break,
                };
                let manager = Arc::clone(&manager);
                let app = app.clone();
                tokio::spawn(async move {
                    manager.execute_job(message, app).await;
                    drop(permit);
                });
            }
        });
    }

    /// 提交任务并返回任务 ID。
    pub fn submit(&self, request: OperationRequest) -> Result<Uuid, AppError> {
        let id = Uuid::new_v4();
        let created_at_ms = now_ms();
        let snapshot = JobSnapshot {
            id,
            label: request.label().into(),
            status: JobStatus::Queued,
            created_at_ms,
        };
        self.snapshots
            .write()
            .map_err(|_| AppError::Task("任务状态锁失效".into()))?
            .insert(id, snapshot);
        self.stops
            .lock()
            .map_err(|_| AppError::Task("取消标志锁失效".into()))?
            .insert(id, Arc::new(AtomicBool::new(false)));
        self.tx
            .send(JobMessage { id, request })
            .map_err(|_| AppError::Task("任务队列已关闭".into()))?;
        info!(task_id = %id, "任务已入队");
        Ok(id)
    }

    /// 取消指定任务。
    pub fn cancel(&self, id: Uuid) -> Result<(), AppError> {
        let stop = self
            .stops
            .lock()
            .map_err(|_| AppError::Task("取消标志锁失效".into()))?
            .get(&id)
            .cloned()
            .ok_or_else(|| AppError::InvalidInput("任务不存在".into()))?;
        stop.store(true, Ordering::Relaxed);
        Ok(())
    }

    /// 返回全部任务快照，按创建时间升序排列。
    pub fn snapshots(&self) -> Result<Vec<JobSnapshot>, AppError> {
        let mut snapshots: Vec<_> = self
            .snapshots
            .read()
            .map_err(|_| AppError::Task("任务状态锁失效".into()))?
            .values()
            .cloned()
            .collect();
        snapshots.sort_by_key(|snapshot| snapshot.created_at_ms);
        Ok(snapshots)
    }

    /// 清理已结束的任务。
    pub fn clear_completed(&self) -> Result<(), AppError> {
        let mut snapshots = self
            .snapshots
            .write()
            .map_err(|_| AppError::Task("任务状态锁失效".into()))?;
        let mut stops = self
            .stops
            .lock()
            .map_err(|_| AppError::Task("取消标志锁失效".into()))?;
        let ids: Vec<_> = snapshots
            .iter()
            .filter_map(|(id, snapshot)| match snapshot.status {
                JobStatus::Completed { .. } | JobStatus::Failed { .. } | JobStatus::Cancelled => {
                    Some(*id)
                }
                _ => None,
            })
            .collect();
        for id in ids {
            snapshots.remove(&id);
            stops.remove(&id);
        }
        Ok(())
    }

    async fn execute_job(self: Arc<Self>, message: JobMessage, app: AppHandle) {
        let id = message.id;
        self.update(
            id,
            JobStatus::Running {
                progress: 0,
                stage: "准备中".into(),
            },
            &app,
        );
        let stop = self
            .stops
            .lock()
            .map(|stops| stops.get(&id).cloned().unwrap_or_default())
            .unwrap_or_default();
        let runtime = Arc::clone(&self.runtime);
        let request = message.request.clone();
        let request_for_blocking = request.clone();
        let app_for_blocking = app.clone();
        let manager = Arc::clone(&self);
        let update_id = id;
        let result = tokio::task::spawn_blocking(move || {
            let runner = OperationRunner::new(runtime);
            let mut progress = move |percent: u8, stage: &str| {
                manager.update(
                    update_id,
                    JobStatus::Running {
                        progress: percent,
                        stage: stage.into(),
                    },
                    &app_for_blocking,
                );
            };
            runner.execute(&request_for_blocking, &mut progress, &stop)
        })
        .await;

        match result {
            Ok(Ok(())) => {
                let output = request.primary_output().unwrap_or_default().to_string();
                self.update(
                    id,
                    JobStatus::Completed {
                        output,
                        duration_ms: 0,
                    },
                    &app,
                );
                info!(task_id = %id, "任务完成");
            }
            Ok(Err(AppError::TaskCancelled)) => {
                self.update(id, JobStatus::Cancelled, &app);
            }
            Ok(Err(err)) => {
                error!(task_id = %id, error = %err, "任务失败");
                self.update(
                    id,
                    JobStatus::Failed {
                        message: err.to_string(),
                    },
                    &app,
                );
            }
            Err(err) => {
                self.update(
                    id,
                    JobStatus::Failed {
                        message: format!("任务线程失败: {err}"),
                    },
                    &app,
                );
            }
        }
    }

    fn update(&self, id: Uuid, status: JobStatus, app: &AppHandle) {
        if let Ok(mut snapshots) = self.snapshots.write() {
            if let Some(snapshot) = snapshots.get_mut(&id) {
                snapshot.status = status.clone();
                let _ = app.emit("task-update", snapshot.clone());
            }
        }
    }
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or_default()
}

impl OperationRequest {
    fn primary_output(&self) -> Option<&str> {
        match self {
            Self::Convert { output, .. }
            | Self::Filter { output, .. }
            | Self::Metadata { output, .. } => Some(output),
            Self::Audio { config } => Some(&config.output),
            Self::Subtitle { config } => Some(&config.output),
            Self::Advanced { config } => Some(&config.output),
            Self::Merge { config } => Some(&config.output),
            Self::Trim { .. } | Self::Batch { .. } => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::models::ConvertConfig;

    fn runtime() -> Arc<FfmpegRuntime> {
        Arc::new(FfmpegRuntime::detect().expect("测试环境需要 FFmpeg"))
    }

    fn request() -> OperationRequest {
        OperationRequest::Convert {
            input: "in.mp4".into(),
            output: "out.mp4".into(),
            config: ConvertConfig::default(),
        }
    }

    #[test]
    fn 提交任务后进入队列并可取消() {
        let (tx, _rx) = mpsc::unbounded_channel();
        let manager = TaskManager::new(runtime(), tx);
        let id = manager.submit(request()).unwrap();
        let snapshots = manager.snapshots().unwrap();
        assert_eq!(snapshots.len(), 1);
        assert!(matches!(snapshots[0].status, JobStatus::Queued));
        manager.cancel(id).unwrap();
        assert!(manager.cancel(Uuid::new_v4()).is_err());
    }

    #[test]
    fn 清理只移除已结束任务() {
        let (tx, _rx) = mpsc::unbounded_channel();
        let manager = TaskManager::new(runtime(), tx);
        let finished = manager.submit(request()).unwrap();
        let running = manager.submit(request()).unwrap();
        if let Ok(mut snapshots) = manager.snapshots.write() {
            if let Some(snapshot) = snapshots.get_mut(&finished) {
                snapshot.status = JobStatus::Completed {
                    output: "out.mp4".into(),
                    duration_ms: 1,
                };
            }
        }
        manager.clear_completed().unwrap();
        let remaining = manager.snapshots().unwrap();
        assert_eq!(remaining.len(), 1);
        assert_eq!(remaining[0].id, running);
    }
}
