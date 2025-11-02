//! 配置系统模块

use crate::error::Result;

/// 连接模式
#[derive(Debug, Clone)]
pub enum ConnectionMode {
    /// TCP端口连接
    Port { host: String, port: u16 },
    /// Linux文件描述符
    FD(String),
}

/// 数据格式
#[derive(Debug, Clone)]
pub enum DataFormat {
    /// JSON格式
    Json,
    /// 纯文本格式
    Text,
}

/// 鉴权模式
#[derive(Debug, Clone)]
pub enum AuthMode {
    /// 无鉴权
    None,
    /// 固定token
    Fixed(String),
    /// 自动生成token
    AutoGenerate,
}

/// 配置结构
#[derive(Debug, Clone)]
pub struct Config {
    /// 连接模式
    pub mode: ConnectionMode,
    /// 数据格式
    pub format: DataFormat,
    /// 鉴权模式
    pub auth: AuthMode,
}

impl Config {
    /// 创建新的配置
    pub fn new(mode: ConnectionMode, format: DataFormat) -> Self {
        Self {
            mode,
            format,
            auth: AuthMode::None
        }
    }

    /// 创建带鉴权的配置
    pub fn with_auth(mode: ConnectionMode, format: DataFormat, auth: AuthMode) -> Self {
        Self { mode, format, auth }
    }

    /// 验证配置
    pub fn validate(&self) -> Result<()> {
        match &self.mode {
            ConnectionMode::Port { host, port } => {
                if host.is_empty() {
                    return Err(crate::error::Error::Config("主机地址不能为空".to_string()));
                }
                if *port == 0 {
                    return Err(crate::error::Error::Config("端口号不能为0".to_string()));
                }
            }
            ConnectionMode::FD(path) => {
                if path.is_empty() {
                    return Err(crate::error::Error::Config("文件路径不能为空".to_string()));
                }
            }
        }
        Ok(())
    }
}