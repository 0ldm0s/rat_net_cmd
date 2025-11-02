//! JSON格式示例
//!
//! 演示使用JSON格式进行服务器-客户端通信

use rat_net_cmd::{
    Config, ConnectionMode, DataFormat,
    Server, Client, Command, Response
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("开始JSON格式测试...");

    // 创建JSON格式的配置
    let server_config = Config::new(
        ConnectionMode::Port {
            host: "127.0.0.1".to_string(),
            port: 8081
        },
        DataFormat::Json
    );

    let client_config = Config::new(
        ConnectionMode::Port {
            host: "127.0.0.1".to_string(),
            port: 8081
        },
        DataFormat::Json
    );

    // 启动服务器
    let mut server = Server::new(server_config)?;
    server.listen().await?;
    println!("服务器已启动，监听端口 8081 (JSON模式)");

    // 创建客户端
    let client = Client::new(client_config)?;
    println!("客户端已创建 (JSON模式)");

    // 模拟接收连接和处理JSON命令
    let server_handle = tokio::spawn(async move {
        println!("等待客户端连接...");
        if let Ok(mut connection) = server.accept().await {
            println!("客户端已连接");

            // 接收JSON命令
            if let Ok(command) = connection.receive_command().await {
                println!("收到JSON命令: {}", command.data);

                // 这里可以解析JSON并处理
                // 暂时只是简单返回响应
                let response_json = format!(r#"{{"status": "success", "message": "处理命令成功", "original": "{}"}}"#, command.data);
                let response = Response::new(response_json);

                if let Err(e) = connection.send_response(&response).await {
                    eprintln!("发送响应失败: {}", e);
                }
            }
        }
    });

    // 给服务器一点时间启动
    tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;

    // 发送JSON命令
    let json_command = r#"{"action": "ping", "data": "hello"}"#;
    let command = Command::new(json_command.to_string());
    println!("发送JSON命令: {}", command.data);

    match client.send_command(&command).await {
        Ok(response) => {
            println!("收到JSON响应: {}", response.data);
            // 可以进一步解析JSON响应
            if let Ok(parsed) = serde_json::from_str::<serde_json::Value>(&response.data) {
                println!("解析响应: {}", parsed);
            }
        }
        Err(e) => eprintln!("发送命令失败: {}", e),
    }

    // 等待服务器完成
    server_handle.await?;

    println!("JSON格式测试完成");
    Ok(())
}