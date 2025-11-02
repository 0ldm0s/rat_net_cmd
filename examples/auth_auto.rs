//! Token泄露动态轮替鉴权示例
//!
//! 模拟token泄露后的安全响应场景
//! 演示服务器启动时自动生成token，在发现泄露后动态轮替token并使旧token失效

use rat_net_cmd::{
    Config, ConnectionMode, DataFormat, AuthMode,
    Server, Client, Command, Response
};

// 安全指令处理
fn handle_security_command(cmd: &str, current_token: &str) -> Option<String> {
    match cmd {
        "get_security_status" => Some("安全状态: 系统运行正常".to_string()),
        "check_token_status" => Some(format!("当前token状态: 有效 (token: {})", current_token)),
        "rotate_token" => {
            println!("🔄 收到token轮替请求，安全响应中...");
            Some("TOKEN_ROTATE_REQUESTED".to_string())
        }
        "get_logs" => Some("系统日志: 所有操作正常".to_string()),
        "shutdown" => {
            println!("🔴 安全服务器收到关闭指令，准备退出...");
            Some("安全服务器正在关闭".to_string())
        }
        _ => Some(format!("未知指令: {}", cmd)),
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== Token泄露动态轮替安全示例 ===\n");

    // 安全服务器配置：自动生成token模式
    let server_config = Config::with_auth(
        ConnectionMode::Port {
            host: "127.0.0.1".to_string(),
            port: 8084
        },
        DataFormat::Text,
        AuthMode::AutoGenerate
    );

    // 启动安全服务器
    let mut server = Server::new(server_config)?;
    let initial_token = server.build().await?; // 获取自动生成的初始token
    server.listen().await?;

    println!("安全服务器已启动");
    println!("初始安全token: {}", initial_token);
    println!("适用场景：生产环境，支持token泄露后的动态轮替");
    println!();

    // 克隆token用于服务器处理
    let server_token = initial_token.clone();

    // 服务器处理安全请求
    let server_handle = tokio::spawn(async move {
        println!("等待安全请求...");

        loop {
            match server.accept().await {
                Ok(mut connection) => {
                    match connection.receive().await {
                        Ok(command) => {
                            println!("安全服务器收到指令: {}", command.data);

                            match handle_security_command(&command.data, &server_token) {
                                Some(result) => {
                                    let response = if result == "TOKEN_ROTATE_REQUESTED" {
                                        // 执行token轮替
                                        match server.rotate_token() {
                                            Ok(new_token) => {
                                                println!("✅ Token已成功轮替: {} -> {}", server_token, new_token);
                                                Response::new(format!("TOKEN_ROTATED:{}", new_token))
                                            }
                                            Err(e) => {
                                                eprintln!("Token轮替失败: {}", e);
                                                Response::new("ROTATE_FAILED".to_string())
                                            }
                                        }
                                    } else {
                                        Response::new(result)
                                    };

                                    if let Err(e) = connection.send(&response).await {
                                        eprintln!("发送响应失败: {}", e);
                                    } else {
                                        println!("安全响应已发送");
                                    }

                                    // 如果收到shutdown指令，退出循环
                                    if command.data == "shutdown" {
                                        println!("✅ 安全服务器正常关闭");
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
                            eprintln!("安全鉴权失败: {}", e);
                        }
                    }
                    println!("等待下一个安全请求...\n");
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

    // 客户端配置：使用初始token
    let client_config = Config::with_auth(
        ConnectionMode::Port {
            host: "127.0.0.1".to_string(),
            port: 8084
        },
        DataFormat::Text,
        AuthMode::Fixed(initial_token.clone())
    );

    let client = Client::new(client_config)?;
    println!("=== 安全操作演示 ===\n");

    // 步骤1：正常访问，模拟安全环境
    println!("步骤1：正常安全访问");
    let security_commands = vec![
        "get_security_status",
        "check_token_status",
        "get_logs"
    ];

    for cmd in security_commands {
        println!("发送安全指令: {}", cmd);

        let command = Command::new(cmd.to_string());
        match client.send_command(&command).await {
            Ok(response) => {
                println!("安全响应: {}", response.data);
            }
            Err(e) => {
                println!("安全访问失败: {}", e);
            }
        }
        println!();

        // 模拟操作间隔
        tokio::time::sleep(tokio::time::Duration::from_millis(50)).await;
    }

    // 步骤2：发现token泄露，执行轮替
    println!("=== 步骤2：发现token泄露，执行安全轮替 ===\n");
    println!("⚠️  模拟发现token泄露风险，需要立即轮替token");

    let rotate_command = Command::new("rotate_token".to_string());
    match client.send_command(&rotate_command).await {
        Ok(response) => {
            println!("Token轮替响应: {}", response.data);

            // 提取新token
            if response.data.starts_with("TOKEN_ROTATED:") {
                let new_token = response.data.strip_prefix("TOKEN_ROTATED:").unwrap().to_string();
                println!("✅ 获取到新token: {}", new_token);

                // 步骤3：验证旧token失效
                println!("\n=== 步骤3：验证旧token已失效 ===\n");

                // 尝试使用旧token
                let old_client_config = Config::with_auth(
                    ConnectionMode::Port {
                        host: "127.0.0.1".to_string(),
                        port: 8084
                    },
                    DataFormat::Text,
                    AuthMode::Fixed(initial_token.clone()) // 使用旧token
                );

                let old_client = Client::new(old_client_config)?;
                let test_command = Command::new("get_security_status".to_string());

                println!("尝试使用泄露的旧token访问:");
                match old_client.send_command(&test_command).await {
                    Ok(response) => {
                        println!("⚠️  旧token仍然有效（这不应该发生）: {}", response.data);
                    }
                    Err(e) => {
                        println!("✅ 旧token已正确失效: {}", e);
                    }
                }

                // 步骤4：使用新token继续访问
                println!("\n=== 步骤4：使用新token继续安全访问 ===\n");

                let new_client_config = Config::with_auth(
                    ConnectionMode::Port {
                        host: "127.0.0.1".to_string(),
                        port: 8084
                    },
                    DataFormat::Text,
                    AuthMode::Fixed(new_token.clone())
                );

                let new_client = Client::new(new_client_config)?;
                let continue_commands = vec![
                    "get_security_status",
                    "check_token_status"
                ];

                for cmd in continue_commands {
                    println!("使用新token发送指令: {}", cmd);

                    let command = Command::new(cmd.to_string());
                    match new_client.send_command(&command).await {
                        Ok(response) => {
                            println!("新token响应: {}", response.data);
                        }
                        Err(e) => {
                            println!("新token访问失败: {}", e);
                        }
                    }
                    println!();
                }

                // 最后发送shutdown指令关闭服务器
                println!("发送shutdown指令关闭安全服务器");
                let shutdown_command = Command::new("shutdown".to_string());
                match new_client.send_command(&shutdown_command).await {
                    Ok(response) => {
                        println!("安全服务器shutdown响应: {}", response.data);
                    }
                    Err(e) => {
                        println!("安全服务器shutdown失败: {}", e);
                    }
                }
            } else {
                println!("Token轮替失败: {}", response.data);
            }
        }
        Err(e) => {
            println!("Token轮替请求失败: {}", e);
        }
    }

    println!("\n安全轮替演示完成！");
    println!("安全机制总结：");
    println!("1. 服务器启动时自动生成初始安全token");
    println!("2. 发现泄露风险时可立即轮替token");
    println!("3. 旧token自动失效，防止未授权访问");
    println!("4. 新token立即可用，保证服务连续性");
    println!("5. 适用于生产环境的安全token管理");

    // 等待服务器正常关闭
    server_handle.await?;
    println!("✅ 安全服务器已关闭");

    Ok(())
}