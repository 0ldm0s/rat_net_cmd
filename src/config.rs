//! 配置系统模块

use crate::error::Result;

/// 连接模式
#[derive(Debug, Clone)]
pub enum ConnectionMode {
    /// TCP端口监听
    Port(u16),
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

/// 配置结构
#[derive(Debug, Clone)]
pub struct Config {
    /// 连接模式
    pub mode: ConnectionMode,
    /// 数据格式
    pub format: DataFormat,
}

impl Config {
    /// 创建新的配置
    pub fn new(mode: ConnectionMode, format: DataFormat) -> Self {
        Self { mode, format }
    }

    /// 验证配置
    pub fn validate(&self) -> Result<()> {
        match &self.mode {
            ConnectionMode::Port(port) => {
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