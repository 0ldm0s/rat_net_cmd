//! 编解码模块
//!
//! 负责在用户格式（JSON/Text）和内部传输格式（MessagePack）之间转换

use crate::{error::Result, types::Command, error::Error};

#[cfg(feature = "msgpack")]
use serde::{Serialize, Deserialize};

#[cfg(feature = "msgpack")]
#[derive(Debug, Serialize, Deserialize)]
struct MessagePackData {
    data: String,
}

#[cfg(feature = "msgpack")]
#[derive(Debug, Serialize, Deserialize)]
struct AuthenticatedData {
    token: Option<String>,
    data: String,
}

/// 编码器
pub struct Encoder;

impl Encoder {
    /// 将命令编码为MessagePack字节数据（带鉴权）
    #[cfg(feature = "msgpack")]
    pub fn encode_command_with_auth(command: &Command, token: Option<&str>) -> Result<Vec<u8>> {
        let auth_data = AuthenticatedData {
            token: token.map(|t| t.to_string()),
            data: command.data.clone(),
        };

        rmp_serde::to_vec(&auth_data)
            .map_err(|e| Error::Codec(format!("MessagePack编码失败: {}", e)))
    }

    /// 将命令编码为MessagePack字节数据（无鉴权，向后兼容）
    #[cfg(feature = "msgpack")]
    pub fn encode_command(command: &Command) -> Result<Vec<u8>> {
        Self::encode_command_with_auth(command, None)
    }

    /// 将JSON字符串编码为MessagePack（带鉴权）
    #[cfg(all(feature = "msgpack", feature = "json"))]
    pub fn encode_json_with_auth(json_str: &str, token: Option<&str>) -> Result<Vec<u8>> {
        let auth_data = AuthenticatedData {
            token: token.map(|t| t.to_string()),
            data: json_str.to_string(),
        };

        rmp_serde::to_vec(&auth_data)
            .map_err(|e| Error::Codec(format!("MessagePack编码失败: {}", e)))
    }

    /// 将JSON字符串编码为MessagePack（无鉴权，向后兼容）
    #[cfg(all(feature = "msgpack", feature = "json"))]
    pub fn encode_json(json_str: &str) -> Result<Vec<u8>> {
        Self::encode_json_with_auth(json_str, None)
    }

    /// 将文本编码为MessagePack（带鉴权）
    #[cfg(feature = "msgpack")]
    pub fn encode_text_with_auth(text: &str, token: Option<&str>) -> Result<Vec<u8>> {
        let auth_data = AuthenticatedData {
            token: token.map(|t| t.to_string()),
            data: text.to_string(),
        };

        rmp_serde::to_vec(&auth_data)
            .map_err(|e| Error::Codec(format!("MessagePack编码失败: {}", e)))
    }

    /// 将文本编码为MessagePack（无鉴权，向后兼容）
    #[cfg(feature = "msgpack")]
    pub fn encode_text(text: &str) -> Result<Vec<u8>> {
        Self::encode_text_with_auth(text, None)
    }
}

/// 解码器
pub struct Decoder;

impl Decoder {
    /// 验证并解码命令（带鉴权验证）
    #[cfg(feature = "msgpack")]
    pub fn decode_command_with_auth(data: &[u8], expected_token: Option<&str>) -> Result<Command> {
        // 先尝试解析为新的认证格式
        if let Ok(auth_data) = rmp_serde::from_slice::<AuthenticatedData>(data) {
            // 验证token
            match (expected_token, auth_data.token.as_deref()) {
                (None, None) => {
                    // 无鉴权模式，允许通过
                }
                (Some(expected), Some(received)) => {
                    if expected != received {
                        return Err(Error::AuthFailed("token不匹配".to_string()));
                    }
                }
                _ => {
                    return Err(Error::AuthFailed("鉴权模式不匹配".to_string()));
                }
            }
            return Ok(Command::new(auth_data.data));
        }

        // 向后兼容：尝试解析为旧格式
        let msg_data: MessagePackData = rmp_serde::from_slice(data)
            .map_err(|e| Error::Codec(format!("MessagePack解码失败: {}", e)))?;

        // 如果是旧格式，且期望有鉴权，则失败
        if expected_token.is_some() {
            return Err(Error::MissingToken);
        }

        Ok(Command::new(msg_data.data))
    }

    /// 将MessagePack字节数据解码为命令（无鉴权验证，向后兼容）
    #[cfg(feature = "msgpack")]
    pub fn decode_command(data: &[u8]) -> Result<Command> {
        Self::decode_command_with_auth(data, None)
    }

    /// 验证并解码为JSON字符串（带鉴权验证）
    #[cfg(all(feature = "msgpack", feature = "json"))]
    pub fn decode_to_json_with_auth(data: &[u8], expected_token: Option<&str>) -> Result<String> {
        // 先尝试解析为新的认证格式
        if let Ok(auth_data) = rmp_serde::from_slice::<AuthenticatedData>(data) {
            // 验证token
            match (expected_token, auth_data.token.as_deref()) {
                (None, None) => {
                    // 无鉴权模式，允许通过
                }
                (Some(expected), Some(received)) => {
                    if expected != received {
                        return Err(Error::AuthFailed("token不匹配".to_string()));
                    }
                }
                _ => {
                    return Err(Error::AuthFailed("鉴权模式不匹配".to_string()));
                }
            }
            return Ok(auth_data.data);
        }

        // 向后兼容：尝试解析为旧格式
        let json_value: serde_json::Value = rmp_serde::from_slice(data)
            .map_err(|e| Error::Codec(format!("MessagePack解码失败: {}", e)))?;

        // 如果是旧格式，且期望有鉴权，则失败
        if expected_token.is_some() {
            return Err(Error::MissingToken);
        }

        serde_json::to_string(&json_value)
            .map_err(|e| Error::Codec(format!("JSON序列化失败: {}", e)))
    }

    /// 将MessagePack解码为JSON字符串（无鉴权验证，向后兼容）
    #[cfg(all(feature = "msgpack", feature = "json"))]
    pub fn decode_to_json(data: &[u8]) -> Result<String> {
        Self::decode_to_json_with_auth(data, None)
    }

    /// 验证并解码为文本（带鉴权验证）
    #[cfg(feature = "msgpack")]
    pub fn decode_to_text_with_auth(data: &[u8], expected_token: Option<&str>) -> Result<String> {
        // 先尝试解析为新的认证格式
        if let Ok(auth_data) = rmp_serde::from_slice::<AuthenticatedData>(data) {
            // 验证token
            match (expected_token, auth_data.token.as_deref()) {
                (None, None) => {
                    // 无鉴权模式，允许通过
                }
                (Some(expected), Some(received)) => {
                    if expected != received {
                        return Err(Error::AuthFailed("token不匹配".to_string()));
                    }
                }
                _ => {
                    return Err(Error::AuthFailed("鉴权模式不匹配".to_string()));
                }
            }
            return Ok(auth_data.data);
        }

        // 向后兼容：尝试解析为旧格式
        let msg_data: MessagePackData = rmp_serde::from_slice(data)
            .map_err(|e| Error::Codec(format!("MessagePack解码失败: {}", e)))?;

        // 如果是旧格式，且期望有鉴权，则失败
        if expected_token.is_some() {
            return Err(Error::MissingToken);
        }

        Ok(msg_data.data)
    }

    /// 将MessagePack解码为文本（无鉴权验证，向后兼容）
    #[cfg(feature = "msgpack")]
    pub fn decode_to_text(data: &[u8]) -> Result<String> {
        Self::decode_to_text_with_auth(data, None)
    }
}