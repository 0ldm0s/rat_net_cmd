//! 集成测试
//! 测试完整的请求-响应流程

use rat_net_cmd::{
    Config, ConnectionMode, DataFormat, AuthMode,
    Server, Client, Command, Response
};

#[tokio::test]
async fn test_basic_command_flow() {
    // 服务器配置：无鉴权
    let server_config = Config::new(
        ConnectionMode::Port {
            host: "127.0.0.1".to_string(),
            port: 19000
        },
        DataFormat::Text
    );

    // 客户端配置：无鉴权
    let client_config = Config::new(
        ConnectionMode::Port {
            host: "127.0.0.1".to_string(),
            port: 19000
        },
        DataFormat::Text
    );

    // 启动服务器
    let mut server = Server::new(server_config).unwrap();
    server.build().await.unwrap(); // 初始化token
    server.listen().await.unwrap();

    // 服务器处理单个请求
    tokio::spawn(async move {
        match server.accept().await {
            Ok(mut connection) => {
                match connection.receive().await {
                    Ok(command) => {
                        assert_eq!(command.data, "test_command");
                        let response = Response::new("test_response".to_string());
                        connection.send(&response).await.unwrap();
                    }
                    Err(e) => panic!("接收命令失败: {}", e),
                }
            }
            Err(e) => panic!("接受连接失败: {}", e),
        }
    });

    // 给服务器一点启动时间
    tokio::time::sleep(tokio::time::Duration::from_millis(50)).await;

    // 客户端发送命令
    let client = Client::new(client_config).unwrap();
    let command = Command::new("test_command".to_string());

    let response = client.send_command(&command).await.unwrap();
    assert_eq!(response.data, "test_response");
}

#[tokio::test]
async fn test_auth_token_validation() {
    let correct_token = "test_token_123";

    // 服务器配置：固定token
    let server_config = Config::with_auth(
        ConnectionMode::Port {
            host: "127.0.0.1".to_string(),
            port: 19001
        },
        DataFormat::Text,
        AuthMode::Fixed(correct_token.to_string())
    );

    // 启动服务器
    let mut server = Server::new(server_config).unwrap();
    server.build().await.unwrap(); // 初始化token
    server.listen().await.unwrap();

    // 服务器处理请求
    tokio::spawn(async move {
        match server.accept().await {
            Ok(mut connection) => {
                match connection.receive().await {
                    Ok(command) => {
                        assert_eq!(command.data, "auth_test");
                        let response = Response::new("auth_success".to_string());
                        connection.send(&response).await.unwrap();
                    }
                    Err(e) => {
                        // 鉴权失败是预期的
                        println!("鉴权失败: {}", e);
                    }
                }
            }
            Err(e) => panic!("接受连接失败: {}", e),
        }
    });

    tokio::time::sleep(tokio::time::Duration::from_millis(50)).await;

    // 测试1：正确的token
    let client_config_correct = Config::with_auth(
        ConnectionMode::Port {
            host: "127.0.0.1".to_string(),
            port: 19001
        },
        DataFormat::Text,
        AuthMode::Fixed(correct_token.to_string())
    );

    let client_correct = Client::new(client_config_correct).unwrap();
    let command = Command::new("auth_test".to_string());

    let response = client_correct.send_command(&command).await.unwrap();
    assert_eq!(response.data, "auth_success");

    // 测试2：错误的token
    let client_config_wrong = Config::with_auth(
        ConnectionMode::Port {
            host: "127.0.0.1".to_string(),
            port: 19001
        },
        DataFormat::Text,
        AuthMode::Fixed("wrong_token".to_string())
    );

    let client_wrong = Client::new(client_config_wrong).unwrap();
    let command = Command::new("auth_test".to_string());

    match client_wrong.send_command(&command).await {
        Ok(response) => {
            // 应该收到鉴权错误的响应
            assert!(response.data.starts_with("AUTH_ERROR:"));
        }
        Err(e) => {
            panic!("客户端应该收到鉴权错误响应，而不是连接错误: {}", e);
        }
    }
}

#[tokio::test]
async fn test_json_format() {
    // 服务器配置：JSON格式
    let server_config = Config::new(
        ConnectionMode::Port {
            host: "127.0.0.1".to_string(),
            port: 19002
        },
        DataFormat::Json
    );

    // 客户端配置：JSON格式
    let client_config = Config::new(
        ConnectionMode::Port {
            host: "127.0.0.1".to_string(),
            port: 19002
        },
        DataFormat::Json
    );

    // 启动服务器
    let mut server = Server::new(server_config).unwrap();
    server.build().await.unwrap(); // 初始化token
    server.listen().await.unwrap();

    tokio::spawn(async move {
        match server.accept().await {
            Ok(mut connection) => {
                match connection.receive().await {
                    Ok(command) => {
                        assert_eq!(command.data, r#"{"action":"test","param":"value"}"#);
                        let response = Response::new(r#"{"result":"success","data":"processed"}"#.to_string());
                        connection.send(&response).await.unwrap();
                    }
                    Err(e) => panic!("接收命令失败: {}", e),
                }
            }
            Err(e) => panic!("接受连接失败: {}", e),
        }
    });

    tokio::time::sleep(tokio::time::Duration::from_millis(50)).await;

    let client = Client::new(client_config).unwrap();
    let command = Command::new(r#"{"action":"test","param":"value"}"#.to_string());

    let response = client.send_command(&command).await.unwrap();
    assert_eq!(response.data, r#"{"result":"success","data":"processed"}"#);
}