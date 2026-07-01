//! 库层错误类型定义。
//!
//! 使用 `thiserror` 为解析与 API 调用提供结构化错误，
//! CLI 层会通过 `anyhow::Context` 将这些错误包装为带上下文的错误链。

use thiserror::Error;

/// 解析 BWIKI HTML 或 API 响应时可能发生的错误。
#[derive(Debug, Error)]
pub enum ScraperError {
    /// HTTP 请求失败（网络、超时、非 2xx 状态码等）。
    #[error("HTTP 请求失败: {0}")]
    Http(#[from] reqwest::Error),

    /// JSON 反序列化失败。
    #[error("JSON 解析失败: {0}")]
    Json(#[from] serde_json::Error),

    /// IO 操作失败（读写 data/ 目录等）。
    #[error("IO 错误: {0}")]
    Io(#[from] std::io::Error),

    /// 找不到预期的 HTML 区块或表格。
    #[error("解析失败 [{page}]: {message}")]
    Parse { page: String, message: String },

    /// MediaWiki API 返回了 error 字段。
    #[error("MediaWiki API 错误: {0}")]
    Api(String),
}

impl ScraperError {
    /// 构造带页面标题上下文的解析错误。
    pub fn parse(page: impl Into<String>, message: impl Into<String>) -> Self {
        Self::Parse {
            page: page.into(),
            message: message.into(),
        }
    }
}

pub type Result<T> = std::result::Result<T, ScraperError>;
