//! 服务器端模块

use crate::{config::Config, error::Result, transport::{Transport, Listener, Stream}, types::Command};

/// 服务器
pub struct Server {
    config: Config,
    listener: Option<Listener>,
}

impl Server {
    /// 创建新的服务器
    pub fn new(config: Config) -> Result<Self> {
        config.validate()?;
        Ok(Self {
            config,
            listener: None,
        })
    }

    /// 开始监听
    pub async fn listen(&mut self) -> Result<()> {
        let listener = Transport::create_listener(&self.config.mode).await?;
        self.listener = Some(listener);
        Ok(())
    }

    /// 接受连接
    pub async fn accept(&mut self) -> Result<ClientConnection> {
        let listener = self.listener.as_mut()
            .ok_or_else(|| crate::error::Error::Config("服务器未启动监听".to_string()))?;

        let stream = listener.accept().await?;
        Ok(ClientConnection::new(stream, self.config.format.clone()))
    }
}

/// 客户端连接
pub struct ClientConnection {
    stream: Stream,
    format: crate::config::DataFormat,
}

impl ClientConnection {
    fn new(stream: Stream, format: crate::config::DataFormat) -> Self {
        Self { stream, format }
    }

    /// 接收命令
    pub async fn receive_command(&mut self) -> Result<Command> {
        let data = self.stream.receive().await?;

        #[cfg(feature = "msgpack")]
        {
            crate::codec::Decoder::decode_command(&data)
        }

        #[cfg(not(feature = "msgpack"))]
        {
            Err(crate::error::Error::Config("MessagePack功能未启用".to_string()))
        }
    }

    /// 发送响应
    pub async fn send_response(&mut self, response: &crate::types::Response) -> Result<()> {
        let data = self.encode_response(response)?;
        self.stream.send(&data).await
    }

    fn encode_response(&self, response: &crate::types::Response) -> Result<Vec<u8>> {
        #[cfg(feature = "msgpack")]
        {
            match self.format {
                crate::config::DataFormat::Json => {
                    #[cfg(feature = "json")]
                    {
                        crate::codec::Encoder::encode_json(&response.data)
                    }
                    #[cfg(not(feature = "json"))]
                    {
                        Err(crate::error::Error::Config("JSON功能未启用".to_string()))
                    }
                }
                crate::config::DataFormat::Text => {
                    crate::codec::Encoder::encode_text(&response.data)
                }
            }
        }

        #[cfg(not(feature = "msgpack"))]
        {
            Err(crate::error::Error::Config("MessagePack功能未启用".to_string()))
        }
    }
}