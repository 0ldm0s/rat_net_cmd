//! 共享类型定义

/// 命令结构
#[derive(Debug, Clone)]
pub struct Command {
    pub data: String,
}

/// 响应结构
#[derive(Debug, Clone)]
pub struct Response {
    pub data: String,
}

impl Command {
    pub fn new(data: String) -> Self {
        Self { data }
    }
}

impl Response {
    pub fn new(data: String) -> Self {
        Self { data }
    }
}