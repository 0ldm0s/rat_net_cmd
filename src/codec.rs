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

/// 编码器
pub struct Encoder;

impl Encoder {
    /// 将命令编码为MessagePack字节数据
    #[cfg(feature = "msgpack")]
    pub fn encode_command(command: &Command) -> Result<Vec<u8>> {
        let msg_data = MessagePackData {
            data: command.data.clone(),
        };

        rmp_serde::to_vec(&msg_data)
            .map_err(|e| Error::Codec(format!("MessagePack编码失败: {}", e)))
    }

    /// 将JSON字符串编码为MessagePack
    #[cfg(all(feature = "msgpack", feature = "json"))]
    pub fn encode_json(json_str: &str) -> Result<Vec<u8>> {
        // 先解析JSON，再编码为MessagePack
        let json_value: serde_json::Value = serde_json::from_str(json_str)
            .map_err(|e| Error::Codec(format!("JSON解析失败: {}", e)))?;

        rmp_serde::to_vec(&json_value)
            .map_err(|e| Error::Codec(format!("MessagePack编码失败: {}", e)))
    }

    /// 将文本编码为MessagePack
    #[cfg(feature = "msgpack")]
    pub fn encode_text(text: &str) -> Result<Vec<u8>> {
        let msg_data = MessagePackData {
            data: text.to_string(),
        };

        rmp_serde::to_vec(&msg_data)
            .map_err(|e| Error::Codec(format!("MessagePack编码失败: {}", e)))
    }
}

/// 解码器
pub struct Decoder;

impl Decoder {
    /// 将MessagePack字节数据解码为命令
    #[cfg(feature = "msgpack")]
    pub fn decode_command(data: &[u8]) -> Result<Command> {
        let msg_data: MessagePackData = rmp_serde::from_slice(data)
            .map_err(|e| Error::Codec(format!("MessagePack解码失败: {}", e)))?;

        Ok(Command::new(msg_data.data))
    }

    /// 将MessagePack解码为JSON字符串
    #[cfg(all(feature = "msgpack", feature = "json"))]
    pub fn decode_to_json(data: &[u8]) -> Result<String> {
        let json_value: serde_json::Value = rmp_serde::from_slice(data)
            .map_err(|e| Error::Codec(format!("MessagePack解码失败: {}", e)))?;

        serde_json::to_string(&json_value)
            .map_err(|e| Error::Codec(format!("JSON序列化失败: {}", e)))
    }

    /// 将MessagePack解码为文本
    #[cfg(feature = "msgpack")]
    pub fn decode_to_text(data: &[u8]) -> Result<String> {
        let msg_data: MessagePackData = rmp_serde::from_slice(data)
            .map_err(|e| Error::Codec(format!("MessagePack解码失败: {}", e)))?;

        Ok(msg_data.data)
    }
}