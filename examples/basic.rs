//! 基础功能示例
//!
//! 演示基本的服务器-客户端通信功能

use rat_net_cmd::{
    Config, ConnectionMode, DataFormat,
    Server, Client, Command, Response
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("开始基础功能测试...");

    // 创建配置
    let server_config = Config::new(
        ConnectionMode::Port {
            host: "127.0.0.1".to_string(),
            port: 8080
        },
        DataFormat::Text
    );

    let client_config = Config::new(
        ConnectionMode::Port {
            host: "127.0.0.1".to_string(),
            port: 8080
        },
        DataFormat::Text
    );

    // 启动服务器
    let mut server = Server::new(server_config)?;
    server.listen().await?;
    println!("服务器已启动，监听端口 8080");

    // 创建客户端
    let client = Client::new(client_config)?;
    println!("客户端已创建");

    // 模拟接收连接和发送命令
    let server_handle = tokio::spawn(async move {
        println!("等待客户端连接...");
        if let Ok(mut connection) = server.accept().await {
            println!("客户端已连接");

            // 接收命令
            if let Ok(command) = connection.receive_command().await {
                println!("收到命令: {}", command.data);

                // 发送响应
                let response = Response::new(format!("处理命令: {}", command.data));
                if let Err(e) = connection.send_response(&response).await {
                    eprintln!("发送响应失败: {}", e);
                }
            }
        }
    });

    // 给服务器一点时间启动
    tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;

    // 发送命令
    let command = Command::new("hello".to_string());
    println!("发送命令: {}", command.data);

    match client.send_command(&command).await {
        Ok(response) => println!("收到响应: {}", response.data),
        Err(e) => eprintln!("发送命令失败: {}", e),
    }

    // 等待服务器完成
    server_handle.await?;

    println!("测试完成");
    Ok(())
}