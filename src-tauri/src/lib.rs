//! Tauri 2 全功能 FFmpeg 视频操作工具入口。

use std::sync::Arc;

use interface::commands::AppState;
use tauri::Manager;
use tokio::sync::mpsc;

pub mod application;
pub mod domain;
pub mod infrastructure;
pub mod interface;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    #[cfg(target_os = "linux")]
    configure_linux_runtime();
    infrastructure::logging::init_logging();
    let tokio_runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("创建 Tokio 运行时失败");
    let runtime_handle = tokio_runtime.handle().clone();
    std::thread::spawn(move || {
        tokio_runtime.block_on(std::future::pending::<()>());
    });
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .setup(move |app| {
            let resource_dir = app.path().resource_dir()?;
            let runtime = Arc::new(
                infrastructure::ffmpeg_runtime::FfmpegRuntime::detect_with_resource_dir(
                    &resource_dir,
                )?,
            );
            let (tx, rx) = mpsc::unbounded_channel();
            let tasks = Arc::new(infrastructure::task_manager::TaskManager::new(
                Arc::clone(&runtime),
                tx,
            ));
            let concurrency = std::thread::available_parallelism()
                .map(|value| value.get() / 2)
                .unwrap_or(2)
                .max(1);
            tasks.start_workers(
                app.handle().clone(),
                concurrency,
                rx,
                runtime_handle.clone(),
            );
            app.manage(AppState {
                runtime: Arc::clone(&runtime),
                tasks: Arc::clone(&tasks),
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            interface::commands::probe_media,
            interface::commands::submit_job,
            interface::commands::cancel_job,
            interface::commands::list_jobs,
            interface::commands::clear_completed,
            interface::commands::runtime_info
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

/// 在 WebKitGTK 初始化前关闭已知会触发 SIGBUS 的渲染路径。
#[cfg(target_os = "linux")]
fn configure_linux_runtime() {
    std::env::set_var("WEBKIT_DISABLE_COMPOSITING_MODE", "1");
    std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
}
