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

    /// 动态更换token（仅限自动生成token模式使用）
    pub fn rotate_token(&mut self) -> Result<String> {
        match &self.config.auth {
            AuthMode::AutoGenerate => {
                let new_token = Self::generate_token();
                self.token = Some(new_token.clone());
                Ok(new_token)
            }
            _ => {
                Err(crate::error::Error::Config("动态更换token仅在自动生成token模式下支持".to_string()))
            }
        }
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

    /// 接受客户端连接，返回原始连接对象
    /// 开发者需要自己处理业务逻辑和连接管理
    pub async fn accept(&mut self) -> Result<ServerConnection> {
        let listener = self.listener.as_mut()
            .ok_or_else(|| crate::error::Error::Config("服务器未启动监听".to_string()))?;

        let (stream, _addr) = match listener {
            crate::transport::Listener::Tcp(tcp_listener) => {
                tcp_listener.accept().await
                    .map_err(|e| crate::error::Error::Io(e))?
            }
        };

        Ok(ServerConnection::new(stream, self.config.format.clone(), self.token.as_deref()))
    }
}

/// 服务器连接对象 - 供开发者使用
/// 每个连接处理一个客户端的完整会话
pub struct ServerConnection {
    stream: Stream,
    format: crate::config::DataFormat,
    expected_token: Option<String>,
}

impl ServerConnection {
    pub(crate) fn new(stream: tokio::net::TcpStream, format: crate::config::DataFormat, expected_token: Option<&str>) -> Self {
        Self {
            stream: Stream::Tcp(stream),
            format,
            expected_token: expected_token.map(|t| t.to_string()),
        }
    }

    /// 接收客户端命令
    /// 如果鉴权失败，会自动发送错误响应给客户端并返回错误
    pub async fn receive(&mut self) -> Result<Command> {
        let data = self.stream.receive().await?;

        match crate::codec::Decoder::decode_command_with_auth(&data, self.expected_token.as_deref()) {
            Ok(command) => Ok(command),
            Err(e) => {
                // token验证失败时，发送错误响应给客户端
                if let crate::error::Error::AuthFailed(_) | crate::error::Error::MissingToken = &e {
                    let error_response = crate::types::Response::new(format!("AUTH_ERROR: {}", e));
                    if let Err(send_err) = self.send(&error_response).await {
                        // 如果发送错误响应也失败了，记录但不覆盖原始错误
                        eprintln!("发送错误响应失败: {}", send_err);
                    }
                }
                Err(e)
            }
        }
    }

    /// 发送响应给客户端
    pub async fn send(&mut self, response: &crate::types::Response) -> Result<()> {
        let data = self.encode_response(response)?;
        self.stream.send(&data).await
    }

    fn encode_response(&self, response: &crate::types::Response) -> Result<Vec<u8>> {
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
}