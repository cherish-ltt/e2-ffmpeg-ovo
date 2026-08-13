//! 日志初始化。

use std::path::{Path, PathBuf};

use tracing::{error, info};

/// 从可执行目录或项目根目录加载 `log4rs.yaml` 并初始化日志。
pub fn init_logging() {
    let root = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let candidates = [
        root.join("log4rs.yaml"),
        root.join("src-tauri/log4rs.yaml"),
        std::env::current_exe()
            .ok()
            .and_then(|path| path.parent().map(Path::to_path_buf))
            .map(|dir| dir.join("log4rs.yaml"))
            .unwrap_or_default(),
    ];
    if let Some(config) = candidates.iter().find(|path| path.exists()) {
        match log4rs::init_file(config, Default::default()) {
            Ok(()) => info!("日志配置已加载: {}", config.display()),
            Err(err) => error!("日志配置加载失败: {err}"),
        }
    } else {
        log4rs::init_file(PathBuf::from("src-tauri/log4rs.yaml"), Default::default()).ok();
    }
}
