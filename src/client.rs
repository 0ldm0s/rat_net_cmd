//! 客户端模块

use crate::{config::{Config, AuthMode}, error::Result, transport::{Transport, Connection, Stream}, types::{Command, Response}};

/// 客户端
pub struct Client {
    config: Config,
}

impl Client {
    /// 创建新的客户端
    pub fn new(config: Config) -> Result<Self> {
        config.validate()?;
        Ok(Self { config })
    }

    /// 发送命令并接收响应
    pub async fn send_command(&self, command: &Command) -> Result<Response> {
        let connection = Transport::create_connection(&self.config.mode).await?;
        let mut stream = connection.into_stream();

        // 发送命令
        let encoded_data = self.encode_command(command)?;
        stream.send(&encoded_data).await?;

        // 接收响应
        let response_data = stream.receive().await?;
        self.decode_response(&response_data)
    }

    /// 编码命令
    fn encode_command(&self, command: &Command) -> Result<Vec<u8>> {
        let token = match &self.config.auth {
            AuthMode::None => None,
            AuthMode::Fixed(token) => Some(token.as_str()),
            AuthMode::AutoGenerate => {
                return Err(crate::error::Error::Config("客户端不能使用自动生成token模式，请使用固定token".to_string()));
            }
        };

        #[cfg(feature = "msgpack")]
        {
            match self.config.format {
                crate::config::DataFormat::Json => {
                    #[cfg(feature = "json")]
                    {
                        crate::codec::Encoder::encode_json_with_auth(&command.data, token)
                    }
                    #[cfg(not(feature = "json"))]
                    {
                        Err(crate::error::Error::Config("JSON功能未启用".to_string()))
                    }
                }
                crate::config::DataFormat::Text => {
                    crate::codec::Encoder::encode_text_with_auth(&command.data, token)
                }
            }
        }

        #[cfg(not(feature = "msgpack"))]
        {
            Err(crate::error::Error::Config("MessagePack功能未启用".to_string()))
        }
    }

    /// 解码响应
    fn decode_response(&self, data: &[u8]) -> Result<Response> {
        #[cfg(feature = "msgpack")]
        {
            let command = crate::codec::Decoder::decode_command_with_auth(data, None)?;
            Ok(Response::new(command.data))
        }

        #[cfg(not(feature = "msgpack"))]
        {
            Err(crate::error::Error::Config("MessagePack功能未启用".to_string()))
        }
    }
}