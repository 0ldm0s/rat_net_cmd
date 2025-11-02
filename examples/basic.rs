//! 基础功能示例
//!
//! 模拟简单的服务状态查询场景
//! 客户端发送查询指令，服务端返回状态信息

use rat_net_cmd::{
    Config, ConnectionMode, DataFormat,
    Server, Client, Command, Response
};

// 处理状态查询的简单业务逻辑
fn handle_status_query(query: &str) -> Option<String> {
    match query {
        "cpu" => Some("CPU使用率: 45%".to_string()),
        "memory" => Some("内存使用: 2.3GB / 8GB".to_string()),
        "disk" => Some("磁盘使用: 67%".to_string()),
        "uptime" => Some("运行时间: 3天14小时".to_string()),
        "shutdown" => {
            println!("🔴 收到关闭指令，服务器准备退出...");
            Some("服务器正在关闭".to_string())
        }
        _ => Some("未知查询指令".to_string()),
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== 服务状态查询示例 ===\n");

    // 服务器配置
    let server_config = Config::new(
        ConnectionMode::Port {
            host: "127.0.0.1".to_string(),
            port: 8080
        },
        DataFormat::Text
    );

    // 启动状态查询服务器
    let mut server = Server::new(server_config)?;
    server.listen().await?;

    println!("状态查询服务器已启动，监听端口 8080");
    println!("支持的查询: cpu, memory, disk, uptime\n");

    // 服务器在后台运行
    let server_handle = tokio::spawn(async move {
        println!("等待状态查询请求...");

        loop {
            match server.accept().await {
                Ok(mut connection) => {
                    match connection.receive().await {
                        Ok(command) => {
                            println!("收到查询: {}", command.data);

                            // 处理业务逻辑
                            match handle_status_query(&command.data) {
                                Some(result) => {
                                    let response = Response::new(result);

                                    if let Err(e) = connection.send(&response).await {
                                        eprintln!("发送响应失败: {}", e);
                                    } else {
                                        println!("响应已发送: {}", response.data);
                                    }

                                    // 如果收到shutdown指令，退出循环
                                    if command.data == "shutdown" {
                                        println!("✅ 服务器正常关闭");
                                        break;
                                    }
                                }
                                None => {
                                    // 这种情况不应该发生，因为我们返回了Some
                                    let response = Response::new("内部错误".to_string());
                                    let _ = connection.send(&response).await;
                                }
                            }
                        }
                        Err(e) => {
                            eprintln!("接收查询失败: {}", e);
                        }
                    }
                    println!("等待下一个查询...\n");
                }
                Err(e) => {
                    eprintln!("接受连接失败: {}", e);
                    tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
                }
            }
        }
    });

    // 给服务器一点启动时间
    tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;

    // 客户端配置
    let client_config = Config::new(
        ConnectionMode::Port {
            host: "127.0.0.1".to_string(),
            port: 8080
        },
        DataFormat::Text
    );

    let client = Client::new(client_config)?;
    println!("=== 客户端查询状态 ===\n");

    // 模拟多个客户端查询不同状态
    let queries = vec!["cpu", "memory", "disk", "uptime", "invalid"];

    for query in queries {
        println!("发送查询: {}", query);

        let command = Command::new(query.to_string());
        match client.send_command(&command).await {
            Ok(response) => {
                println!("查询结果: {}", response.data);
            }
            Err(e) => {
                println!("查询失败: {}", e);
            }
        }
        println!();

        // 模拟查询间隔
        tokio::time::sleep(tokio::time::Duration::from_millis(50)).await;
    }

    // 最后发送shutdown指令关闭服务器
    println!("发送shutdown指令关闭服务器");
    let shutdown_command = Command::new("shutdown".to_string());
    match client.send_command(&shutdown_command).await {
        Ok(response) => {
            println!("shutdown响应: {}", response.data);
        }
        Err(e) => {
            println!("shutdown失败: {}", e);
        }
    }

    println!("状态查询演示完成！");

    // 等待服务器正常关闭
    server_handle.await?;
    println!("✅ 程序正常退出");

    Ok(())
}