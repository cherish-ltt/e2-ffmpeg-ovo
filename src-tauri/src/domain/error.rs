//! 全局错误类型。

use serde::ser::{SerializeMap, Serializer};
use serde::Serialize;
use thiserror::Error;

/// 应用全局错误，所有 Tauri 命令均返回此类型。
#[derive(Debug, Error)]
pub enum AppError {
    /// FFmpeg 进程或原生库执行失败。
    #[error("FFmpeg 执行失败: {0}")]
    Ffmpeg(String),

    /// 文件系统读写失败。
    #[error("文件操作失败: {0}")]
    Io(#[from] std::io::Error),

    /// 用户输入或配置无效。
    #[error("参数无效: {0}")]
    InvalidInput(String),

    /// 任务被用户取消。
    #[error("任务已取消")]
    TaskCancelled,

    /// 当前平台或 FFmpeg 构建不支持该能力。
    #[error("暂不支持: {0}")]
    Unsupported(String),

    /// JSON 序列化失败。
    #[error("数据解析失败: {0}")]
    Serialization(#[from] serde_json::Error),

    /// 异步任务执行失败。
    #[error("任务执行失败: {0}")]
    Task(String),
}

impl AppError {
    /// 返回稳定的机器可读错误码。
    pub fn code(&self) -> &'static str {
        match self {
            Self::Ffmpeg(_) => "FFMPEG_ERROR",
            Self::Io(_) => "IO_ERROR",
            Self::InvalidInput(_) => "INVALID_INPUT",
            Self::TaskCancelled => "TASK_CANCELLED",
            Self::Unsupported(_) => "UNSUPPORTED",
            Self::Serialization(_) => "SERIALIZATION_ERROR",
            Self::Task(_) => "TASK_ERROR",
        }
    }

    /// 返回适合展示给用户的简短提示。
    pub fn user_message(&self) -> String {
        match self {
            Self::Ffmpeg(message) => message.clone(),
            Self::Io(message) => message.to_string(),
            Self::InvalidInput(message) => message.clone(),
            Self::TaskCancelled => "任务已取消".into(),
            Self::Unsupported(message) => message.clone(),
            Self::Serialization(message) => message.to_string(),
            Self::Task(message) => message.clone(),
        }
    }
}

impl Serialize for AppError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut map = serializer.serialize_map(Some(2))?;
        map.serialize_entry("code", self.code())?;
        map.serialize_entry("message", &self.to_string())?;
        map.end()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 错误码保持稳定() {
        assert_eq!(AppError::TaskCancelled.code(), "TASK_CANCELLED");
        assert_eq!(AppError::InvalidInput("x".into()).code(), "INVALID_INPUT");
        assert_eq!(AppError::Ffmpeg("x".into()).code(), "FFMPEG_ERROR");
        assert_eq!(
            AppError::Io(std::io::Error::new(std::io::ErrorKind::NotFound, "x")).code(),
            "IO_ERROR"
        );
        assert_eq!(AppError::Unsupported("x".into()).code(), "UNSUPPORTED");
    }

    #[test]
    fn 用户提示与序列化可读() {
        let error = AppError::InvalidInput("缺少文件".into());
        assert_eq!(error.user_message(), "缺少文件");
        let json = serde_json::to_value(&error).unwrap();
        assert_eq!(json["code"], "INVALID_INPUT");
        assert_eq!(json["message"], "参数无效: 缺少文件");
    }
}
