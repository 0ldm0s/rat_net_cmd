//! 鉴权功能示例
//!
//! 演示三种鉴权模式的使用：无鉴权、固定token、自动生成token

use rat_net_cmd::{
    Config, ConnectionMode, DataFormat, AuthMode,
    Server, Client, Command, Response
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("开始鉴权功能测试...\n");

    // 测试1: 无鉴权模式
    println!("=== 测试1: 无鉴权模式 ===");
    test_no_auth().await?;
    println!("无鉴权模式测试完成\n");

    // 测试2: 固定token模式
    println!("=== 测试2: 固定token模式 ===");
    test_fixed_token().await?;
    println!("固定token模式测试完成\n");

    // 测试3: 自动生成token模式
    println!("=== 测试3: 自动生成token模式 ===");
    test_auto_generate_token().await?;
    println!("自动生成token模式测试完成\n");

    // 测试4: 鉴权失败场景
    println!("=== 测试4: 鉴权失败场景 ===");
    test_auth_failure().await?;
    println!("鉴权失败测试完成\n");

    println!("所有鉴权功能测试完成！");
    Ok(())
}

/// 测试无鉴权模式
async fn test_no_auth() -> Result<(), Box<dyn std::error::Error>> {
    // 服务器配置：无鉴权
    let server_config = Config::with_auth(
        ConnectionMode::Port {
            host: "127.0.0.1".to_string(),
            port: 8082
        },
        DataFormat::Text,
        AuthMode::None
    );

    // 客户端配置：无鉴权
    let client_config = Config::with_auth(
        ConnectionMode::Port {
            host: "127.0.0.1".to_string(),
            port: 8082
        },
        DataFormat::Text,
        AuthMode::None
    );

    // 启动服务器
    let mut server = Server::new(server_config)?;
    server.listen().await?;
    println!("服务器已启动（无鉴权模式）");

    // 创建客户端
    let client = Client::new(client_config)?;
    println!("客户端已创建（无鉴权模式）");

    let server_handle = tokio::spawn(async move {
        if let Ok(mut connection) = server.accept().await {
            if let Ok(command) = connection.receive_command().await {
                println!("收到命令: {}", command.data);
                let response = Response::new(format!("无鉴权响应: {}", command.data));
                let _ = connection.send_response(&response).await;
            }
        }
    });

    tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;

    let command = Command::new("hello_no_auth".to_string());
    match client.send_command(&command).await {
        Ok(response) => println!("收到响应: {}", response.data),
        Err(e) => eprintln!("发送命令失败: {}", e),
    }

    server_handle.await?;
    Ok(())
}

/// 测试固定token模式
async fn test_fixed_token() -> Result<(), Box<dyn std::error::Error>> {
    let fixed_token = "secure_token_12345";

    // 服务器配置：固定token
    let server_config = Config::with_auth(
        ConnectionMode::Port {
            host: "127.0.0.1".to_string(),
            port: 8083
        },
        DataFormat::Text,
        AuthMode::Fixed(fixed_token.to_string())
    );

    // 客户端配置：固定token
    let client_config = Config::with_auth(
        ConnectionMode::Port {
            host: "127.0.0.1".to_string(),
            port: 8083
        },
        DataFormat::Text,
        AuthMode::Fixed(fixed_token.to_string())
    );

    // 启动服务器
    let mut server = Server::new(server_config)?;
    server.build().await?;
    server.listen().await?;
    println!("服务器已启动（固定token模式: {}）", fixed_token);

    let client = Client::new(client_config)?;
    println!("客户端已创建（固定token模式）");

    let server_handle = tokio::spawn(async move {
        if let Ok(mut connection) = server.accept().await {
            if let Ok(command) = connection.receive_command().await {
                println!("收到命令: {}", command.data);
                let response = Response::new(format!("固定token认证成功: {}", command.data));
                let _ = connection.send_response(&response).await;
            }
        }
    });

    tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;

    let command = Command::new("hello_fixed_token".to_string());
    match client.send_command(&command).await {
        Ok(response) => println!("收到响应: {}", response.data),
        Err(e) => eprintln!("发送命令失败: {}", e),
    }

    server_handle.await?;
    Ok(())
}

/// 测试自动生成token模式
async fn test_auto_generate_token() -> Result<(), Box<dyn std::error::Error>> {
    // 服务器配置：自动生成token
    let server_config = Config::with_auth(
        ConnectionMode::Port {
            host: "127.0.0.1".to_string(),
            port: 8084
        },
        DataFormat::Text,
        AuthMode::AutoGenerate
    );

    let mut server = Server::new(server_config)?;

    // 构建服务器，获取自动生成的token
    let generated_token = server.build().await?;
    println!("服务器生成的token: {}", generated_token);

    server.listen().await?;
    println!("服务器已启动（自动生成token模式）");

    // 客户端配置：使用生成的token
    let client_config = Config::with_auth(
        ConnectionMode::Port {
            host: "127.0.0.1".to_string(),
            port: 8084
        },
        DataFormat::Text,
        AuthMode::Fixed(generated_token)
    );

    let client = Client::new(client_config)?;
    println!("客户端已创建（使用生成的token）");

    let server_handle = tokio::spawn(async move {
        if let Ok(mut connection) = server.accept().await {
            if let Ok(command) = connection.receive_command().await {
                println!("收到命令: {}", command.data);
                let response = Response::new(format!("自动生成token认证成功: {}", command.data));
                let _ = connection.send_response(&response).await;
            }
        }
    });

    tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;

    let command = Command::new("hello_auto_token".to_string());
    match client.send_command(&command).await {
        Ok(response) => println!("收到响应: {}", response.data),
        Err(e) => eprintln!("发送命令失败: {}", e),
    }

    server_handle.await?;
    Ok(())
}

/// 测试鉴权失败场景
async fn test_auth_failure() -> Result<(), Box<dyn std::error::Error>> {
    let server_token = "correct_token";

    // 服务器配置：固定token
    let server_config = Config::with_auth(
        ConnectionMode::Port {
            host: "127.0.0.1".to_string(),
            port: 8085
        },
        DataFormat::Text,
        AuthMode::Fixed(server_token.to_string())
    );

    // 客户端配置：错误的token
    let client_config = Config::with_auth(
        ConnectionMode::Port {
            host: "127.0.0.1".to_string(),
            port: 8085
        },
        DataFormat::Text,
        AuthMode::Fixed("wrong_token".to_string())
    );

    let mut server = Server::new(server_config)?;
    server.build().await?;
    server.listen().await?;
    println!("服务器已启动（token: {}）", server_token);

    let client = Client::new(client_config)?;
    println!("客户端已创建（使用错误的token）");

    let server_handle = tokio::spawn(async move {
        if let Ok(mut connection) = server.accept().await {
            match connection.receive_command().await {
                Ok(command) => {
                    println!("意外收到命令（应该鉴权失败）: {}", command.data);
                }
                Err(e) => {
                    println!("服务器端鉴权失败（预期）: {}", e);
                }
            }
        }
    });

    tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;

    let command = Command::new("hello_wrong_token".to_string());
    match client.send_command(&command).await {
        Ok(response) => {
            eprintln!("意外收到响应（应该鉴权失败）: {}", response.data);
        }
        Err(e) => {
            println!("客户端鉴权失败（预期）: {}", e);
        }
    }

    server_handle.await?;
    Ok(())
}