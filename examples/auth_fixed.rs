//! 批量部署固定token鉴权示例
//!
//! 模拟批量部署到多个服务器的系统管理场景
//! 使用预设token进行身份验证，适用于批量部署环境

use rat_net_cmd::{
    Config, ConnectionMode, DataFormat, AuthMode,
    Server, Client, Command, Response
};

// 批量部署指令处理
fn handle_deploy_command(cmd: &str) -> Option<String> {
    match cmd {
        "get_team_status" => Some("批量部署系统状态: 所有成员在线".to_string()),
        "list_team_members" => Some("批量部署成员: admin, developer1, developer2, tester".to_string()),
        "get_project_info" => Some("项目信息: v2.1.0, 开发中".to_string()),
        "deploy_build" => Some("批量部署构建部署指令已执行".to_string()),
        "shutdown" => {
            println!("🔴 批量部署管理服务器收到关闭指令，准备退出...");
            Some("批量部署管理服务器正在关闭".to_string())
        }
        _ => Some(format!("批量部署未知指令: {}", cmd)),
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== 批量部署管理固定token鉴权示例 ===\n");

    let team_token = "team_admin_2024";

    // 批量部署管理服务器配置：固定token模式
    let server_config = Config::with_auth(
        ConnectionMode::Port {
            host: "127.0.0.1".to_string(),
            port: 8083
        },
        DataFormat::Text,
        AuthMode::Fixed(team_token.to_string())
    );

    // 启动批量部署管理服务器
    let mut server = Server::new(server_config)?;
    server.build().await?; // 初始化固定token
    server.listen().await?;

    println!("批量部署管理服务器已启动（固定token）");
    println!("批量部署token: {}", team_token);
    println!("适用场景：批量部署协作管理，固定权限控制");
    println!();

    // 服务器处理批量部署管理请求
    let server_handle = tokio::spawn(async move {
        println!("等待批量部署管理请求...");

        loop {
            match server.accept().await {
                Ok(mut connection) => {
                    match connection.receive().await {
                        Ok(command) => {
                            println!("批量部署收到指令: {}", command.data);

                            match handle_deploy_command(&command.data) {
                                Some(result) => {
                                    let response = Response::new(result);
                                    if let Err(e) = connection.send(&response).await {
                                        eprintln!("发送响应失败: {}", e);
                                    } else {
                                        println!("批量部署响应已发送");
                                    }

                                    // 如果收到shutdown指令，退出循环
                                    if command.data == "shutdown" {
                                        println!("✅ 批量部署管理服务器正常关闭");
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
                            eprintln!("批量部署鉴权失败: {}", e);
                        }
                    }
                    println!("等待下一个批量部署管理请求...\n");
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

    // 批量部署管理客户端配置：使用正确的token
    let client_config = Config::with_auth(
        ConnectionMode::Port {
            host: "127.0.0.1".to_string(),
            port: 8083
        },
        DataFormat::Text,
        AuthMode::Fixed(team_token.to_string())
    );

    let client = Client::new(client_config)?;
    println!("=== 批量部署管理操作 ===\n");

    // 模拟批量部署管理操作
    let team_commands = vec![
        "get_team_status",
        "list_team_members",
        "get_project_info",
        "deploy_build"
    ];

    for cmd in team_commands {
        println!("发送批量部署指令: {}", cmd);

        let command = Command::new(cmd.to_string());
        match client.send_command(&command).await {
            Ok(response) => {
                println!("批量部署管理响应: {}", response.data);
            }
            Err(e) => {
                println!("批量部署管理失败: {}", e);
            }
        }
        println!();

        // 模拟操作间隔
        tokio::time::sleep(tokio::time::Duration::from_millis(50)).await;
    }

    // 测试错误token
    println!("=== 测试错误token ===\n");
    let wrong_client_config = Config::with_auth(
        ConnectionMode::Port {
            host: "127.0.0.1".to_string(),
            port: 8083
        },
        DataFormat::Text,
        AuthMode::Fixed("wrong_token".to_string())
    );

    let wrong_client = Client::new(wrong_client_config)?;
    let wrong_command = Command::new("get_team_status".to_string());

    println!("使用错误token尝试连接:");
    match wrong_client.send_command(&wrong_command).await {
        Ok(response) => println!("错误token意外成功: {}", response.data),
        Err(e) => println!("✅ 错误token被正确拒绝: {}", e),
    }
    println!();

    // 最后发送shutdown指令关闭服务器
    println!("发送shutdown指令关闭批量部署管理服务器");
    let shutdown_command = Command::new("shutdown".to_string());
    match client.send_command(&shutdown_command).await {
        Ok(response) => {
            println!("批量部署管理shutdown响应: {}", response.data);
        }
        Err(e) => {
            println!("批量部署管理shutdown失败: {}", e);
        }
    }

    println!("批量部署管理演示完成！");

    // 等待服务器正常关闭
    server_handle.await?;
    println!("✅ 批量部署管理服务器已关闭");

    Ok(())
}