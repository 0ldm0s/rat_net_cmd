//! RAT NetCMD - 网络命令传输底层库
//!
//! 提供简单的网络命令传输功能，支持JSON和文本格式的用户接口，
//! 内部统一使用MessagePack进行数据传输。

// 内部模块，不对外暴露
#[cfg(feature = "server")]
mod server;

#[cfg(feature = "client")]
mod client;

mod error;
mod config;
mod codec;
mod transport;
mod types;

// 重新导出核心公共API
pub use error::{Error, Result};
pub use config::{Config, ConnectionMode, DataFormat, AuthMode};
pub use types::{Command, Response};

#[cfg(feature = "server")]
pub use server::{Server, ServerConnection};

#[cfg(feature = "client")]
pub use client::Client;
