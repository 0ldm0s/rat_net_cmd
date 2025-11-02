//! 错误处理模块

use std::fmt;

/// 库的主要错误类型
#[derive(Debug)]
pub enum Error {
    /// 配置错误
    Config(String),
    /// 网络绑定失败
    BindFailed(String),
    /// 连接失败
    ConnectionFailed(String),
    /// 数据编码/解码错误
    Codec(String),
    /// IO错误
    Io(std::io::Error),
    /// 鉴权失败
    AuthFailed(String),
    /// 缺少token
    MissingToken,
    /// 服务器未启动
    ServerNotStarted,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Config(msg) => write!(f, "配置错误: {}", msg),
            Error::BindFailed(msg) => write!(f, "绑定失败: {}", msg),
            Error::ConnectionFailed(msg) => write!(f, "连接失败: {}", msg),
            Error::Codec(msg) => write!(f, "编解码错误: {}", msg),
            Error::Io(err) => write!(f, "IO错误: {}", err),
            Error::AuthFailed(msg) => write!(f, "鉴权失败: {}", msg),
            Error::MissingToken => write!(f, "缺少鉴权token"),
            Error::ServerNotStarted => write!(f, "服务器未启动"),
        }
    }
}

impl std::error::Error for Error {}

impl From<std::io::Error> for Error {
    fn from(err: std::io::Error) -> Self {
        Error::Io(err)
    }
}

/// 结果类型
pub type Result<T> = std::result::Result<T, Error>;