//! 网络传输层模块
//!
//! 提供底层网络连接和数据传输功能

use crate::{error::Result, config::ConnectionMode};

/// 传输层抽象
pub struct Transport;

impl Transport {
    /// 创建监听器
    #[cfg(all(feature = "server", feature = "tokio"))]
    pub async fn create_listener(mode: &ConnectionMode) -> Result<Listener> {
        match mode {
            ConnectionMode::Port(port) => {
                let addr = format!("0.0.0.0:{}", port);
                let listener = tokio::net::TcpListener::bind(&addr)
                    .await
                    .map_err(|e| crate::error::Error::BindFailed(format!("绑定端口{}失败: {}", port, e)))?;
                Ok(Listener::Tcp(listener))
            }
            ConnectionMode::FD(_path) => {
                Err(crate::error::Error::Config("文件描述符监听暂未实现".to_string()))
            }
        }
    }

    /// 创建连接
    #[cfg(all(feature = "client", feature = "tokio"))]
    pub async fn create_connection(mode: &ConnectionMode) -> Result<Connection> {
        match mode {
            ConnectionMode::Port(port) => {
                let addr = format!("127.0.0.1:{}", port);
                let stream = tokio::net::TcpStream::connect(&addr)
                    .await
                    .map_err(|e| crate::error::Error::ConnectionFailed(format!("连接端口{}失败: {}", port, e)))?;
                Ok(Connection::Tcp(stream))
            }
            ConnectionMode::FD(_path) => {
                Err(crate::error::Error::Config("文件描述符连接暂未实现".to_string()))
            }
        }
    }
}

/// 监听器
#[cfg(feature = "server")]
pub enum Listener {
    #[cfg(feature = "tokio")]
    Tcp(tokio::net::TcpListener),
}

#[cfg(feature = "server")]
impl Listener {
    /// 接受连接
    pub async fn accept(&mut self) -> Result<Stream> {
        match self {
            #[cfg(feature = "tokio")]
            Listener::Tcp(listener) => {
                let (stream, _addr) = listener.accept()
                    .await
                    .map_err(|e| crate::error::Error::Io(e))?;
                Ok(Stream::Tcp(stream))
            }
        }
    }
}

/// 连接
#[cfg(feature = "client")]
pub enum Connection {
    #[cfg(feature = "tokio")]
    Tcp(tokio::net::TcpStream),
}

#[cfg(feature = "client")]
impl Connection {
    /// 转换为流
    pub fn into_stream(self) -> Stream {
        match self {
            #[cfg(feature = "tokio")]
            Connection::Tcp(stream) => Stream::Tcp(stream),
        }
    }
}

/// 网络流
pub enum Stream {
    #[cfg(feature = "tokio")]
    Tcp(tokio::net::TcpStream),
}

impl Stream {
    /// 发送数据
    pub async fn send(&mut self, data: &[u8]) -> Result<()> {
        match self {
            #[cfg(feature = "tokio")]
            Stream::Tcp(stream) => {
                use tokio::io::AsyncWriteExt;
                stream.write_all(data).await
                    .map_err(|e| crate::error::Error::Io(e))?;
                stream.flush().await
                    .map_err(|e| crate::error::Error::Io(e))?;
                Ok(())
            }
        }
    }

    /// 接收数据
    pub async fn receive(&mut self) -> Result<Vec<u8>> {
        match self {
            #[cfg(feature = "tokio")]
            Stream::Tcp(stream) => {
                use tokio::io::AsyncReadExt;

                // 简单的固定大小缓冲区读取
                let mut buffer = vec![0u8; 8192];
                let n = stream.read(&mut buffer).await
                    .map_err(|e| crate::error::Error::Io(e))?;

                buffer.truncate(n);
                Ok(buffer)
            }
        }
    }
}