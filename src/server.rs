//! 服务器端模块

use crate::{config::{Config, AuthMode}, error::Result, transport::{Transport, Listener, Stream}, types::Command};

/// 服务器
pub struct Server {
    config: Config,
    listener: Option<Listener>,
    token: Option<String>,
}

impl Server {
    /// 创建新的服务器
    pub fn new(config: Config) -> Result<Self> {
        config.validate()?;
        Ok(Self {
            config,
            listener: None,
            token: None,
        })
    }

    /// 构建服务器（处理自动生成token）
    pub async fn build(&mut self) -> Result<String> {
        match &self.config.auth {
            AuthMode::None => {
                self.token = None;
                Ok(String::new())
            }
            AuthMode::Fixed(token) => {
                self.token = Some(token.clone());
                Ok(token.clone())
            }
            AuthMode::AutoGenerate => {
                let generated_token = Self::generate_token();
                self.token = Some(generated_token.clone());
                Ok(generated_token)
            }
        }
    }

    /// 获取当前token
    pub fn get_token(&self) -> Option<&String> {
        self.token.as_ref()
    }

    /// 生成随机token
    fn generate_token() -> String {
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};
        use std::time::{SystemTime, UNIX_EPOCH};

        let mut hasher = DefaultHasher::new();
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
            .hash(&mut hasher);

        format!("token_{:x}", hasher.finish())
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
        Ok(ClientConnection::new(stream, self.config.format.clone(), self.token.as_deref()))
    }
}

/// 客户端连接
pub struct ClientConnection {
    stream: Stream,
    format: crate::config::DataFormat,
    expected_token: Option<String>,
}

impl ClientConnection {
    fn new(stream: Stream, format: crate::config::DataFormat, expected_token: Option<&str>) -> Self {
        Self {
            stream,
            format,
            expected_token: expected_token.map(|t| t.to_string()),
        }
    }

    /// 接收命令
    pub async fn receive_command(&mut self) -> Result<Command> {
        let data = self.stream.receive().await?;

        #[cfg(feature = "msgpack")]
        {
            crate::codec::Decoder::decode_command_with_auth(&data, self.expected_token.as_deref())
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
                        crate::codec::Encoder::encode_json_with_auth(&response.data, None)
                    }
                    #[cfg(not(feature = "json"))]
                    {
                        Err(crate::error::Error::Config("JSON功能未启用".to_string()))
                    }
                }
                crate::config::DataFormat::Text => {
                    crate::codec::Encoder::encode_text_with_auth(&response.data, None)
                }
            }
        }

        #[cfg(not(feature = "msgpack"))]
        {
            Err(crate::error::Error::Config("MessagePack功能未启用".to_string()))
        }
    }
}