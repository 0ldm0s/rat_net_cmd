//! 本机管理无鉴权示例
//!
//! 模拟本机环境下的系统管理场景
//! 适用于localhost或完全可信的本机环境，无需鉴权验证

use rat_net_cmd::{
    Config, ConnectionMode, DataFormat, AuthMode,
    Server, Client, Command, Response
};

// 本机管理指令处理
fn handle_internal_command(cmd: &str) -> Option<String> {
    match cmd {
        "get_status" => Some("本机系统状态: 运行正常".to_string()),
        "list_services" => Some("本机服务列表: web-server, database, cache".to_string()),
        "get_logs" => Some("本机日志: 所有服务正常".to_string()),
        "restart_service" => Some("本机服务重启指令已执行".to_string()),
        "shutdown" => {
            println!("🔴 本机管理服务器收到关闭指令，准备退出...");
            Some("本机管理服务器正在关闭".to_string())
        }
        _ => Some(format!("本机未知指令: {}", cmd)),
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== 本机管理无鉴权示例 ===\n");

    // 本机管理服务器配置：无鉴权模式
    let server_config = Config::with_auth(
        ConnectionMode::Port {
            host: "127.0.0.1".to_string(),
            port: 8082
        },
        DataFormat::Text,
        AuthMode::None
    );

    // 启动本机管理服务器
    let mut server = Server::new(server_config)?;
    server.listen().await?;

    println!("本机管理服务器已启动（无鉴权）");
    println!("适用场景：本机环境，localhost或完全可信环境");
    println!();

    // 服务器处理本机管理请求
    let server_handle = tokio::spawn(async move {
        println!("等待本机管理请求...");

        loop {
            match server.accept().await {
                Ok(mut connection) => {
                    match connection.receive().await {
                        Ok(command) => {
                            println!("本机收到指令: {}", command.data);

                            match handle_internal_command(&command.data) {
                                Some(result) => {
                                    let response = Response::new(result);
                                    if let Err(e) = connection.send(&response).await {
                                        eprintln!("发送响应失败: {}", e);
                                    } else {
                                        println!("本机响应已发送");
                                    }

                                    // 如果收到shutdown指令，退出循环
                                    if command.data == "shutdown" {
                                        println!("✅ 本机管理服务器正常关闭");
                                        break;
                                    }
                                }
                                None => {
                                    let response = Response::new("内部错误".to_string());
                                    let _ = connection.send(&response).await;
                                }
                            }
                        }
                        Err(e) => {
                            eprintln!("接收指令失败: {}", e);
                        }
                    }
                    println!("等待下一个本机管理请求...\n");
                }
                Err(e) => {
                    eprintln!("接受连接失败: {}", e);
                    tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
                }
            }
        }
    });

    // 给服务器启动时间
    tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;

    // 本机管理客户端配置
    let client_config = Config::with_auth(
        ConnectionMode::Port {
            host: "127.0.0.1".to_string(),
            port: 8082
        },
        DataFormat::Text,
        AuthMode::None
    );

    let client = Client::new(client_config)?;
    println!("=== 本机管理操作 ===\n");

    // 模拟本机管理操作
    let internal_commands = vec![
        "get_status",
        "list_services",
        "get_logs",
        "restart_service"
    ];

    for cmd in internal_commands {
        println!("发送本机指令: {}", cmd);

        let command = Command::new(cmd.to_string());
        match client.send_command(&command).await {
            Ok(response) => {
                println!("本机管理响应: {}", response.data);
            }
            Err(e) => {
                println!("本机管理失败: {}", e);
            }
        }
        println!();

        // 模拟操作间隔
        tokio::time::sleep(tokio::time::Duration::from_millis(50)).await;
    }

    // 最后发送shutdown指令关闭服务器
    println!("发送shutdown指令关闭本机管理服务器");
    let shutdown_command = Command::new("shutdown".to_string());
    match client.send_command(&shutdown_command).await {
        Ok(response) => {
            println!("本机管理shutdown响应: {}", response.data);
        }
        Err(e) => {
            println!("本机管理shutdown失败: {}", e);
        }
    }

    println!("本机管理演示完成！");

    // 等待服务器正常关闭
    server_handle.await?;
    println!("✅ 本机管理服务器已关闭");

    Ok(())
}