//! JSON格式管理示例
//!
//! 模拟使用JSON格式进行结构化数据管理的场景
//! 比如配置管理、批量操作、复杂查询等

#[cfg(feature = "json")]
use rat_net_cmd::{
    Config, ConnectionMode, DataFormat, AuthMode,
    Server, Client, Command, Response
};

#[cfg(feature = "json")]
use serde_json::{json, Value};

#[cfg(feature = "json")]
// 处理JSON格式的管理指令
fn handle_json_management(json_cmd: &str) -> Result<Value, String> {
    let parsed: Value = serde_json::from_str(json_cmd)
        .map_err(|e| format!("JSON解析失败: {}", e))?;

    if let Some(obj) = parsed.as_object() {
        match obj.get("action").and_then(|v| v.as_str()) {
            Some("get_config") => {
                Ok(json!({
                    "status": "success",
                    "config": {
                        "database": {
                            "host": "localhost",
                            "port": 5432,
                            "name": "myapp"
                        },
                        "cache": {
                            "type": "redis",
                            "ttl": 3600
                        },
                        "features": {
                            "logging": true,
                            "metrics": true,
                            "debug": false
                        }
                    }
                }))
            }
            Some("update_config") => {
                let section = obj.get("section").and_then(|v| v.as_str()).unwrap_or("unknown");
                let value = obj.get("value").unwrap_or(&Value::Null);

                Ok(json!({
                    "status": "success",
                    "message": format!("配置节 '{}' 已更新", section),
                    "old_value": "previous_value",
                    "new_value": value
                }))
            }
            Some("list_services") => {
                Ok(json!({
                    "status": "success",
                    "services": [
                        {"name": "web-server", "status": "running", "cpu": 15.2, "memory": "256MB"},
                        {"name": "database", "status": "running", "cpu": 45.8, "memory": "1.2GB"},
                        {"name": "cache", "status": "running", "cpu": 5.1, "memory": "128MB"},
                        {"name": "worker", "status": "stopped", "cpu": 0.0, "memory": "0MB"}
                    ]
                }))
            }
            Some("restart_service") => {
                let service = obj.get("service").and_then(|v| v.as_str()).unwrap_or("unknown");
                Ok(json!({
                    "status": "success",
                    "message": format!("服务 '{}' 重启指令已发送", service),
                    "timestamp": "2024-01-01T12:00:00Z"
                }))
            }
            Some("get_metrics") => {
                Ok(json!({
                    "status": "success",
                    "metrics": {
                        "uptime": "3d 14h 27m",
                        "requests_total": 125847,
                        "requests_per_second": 23.4,
                        "error_rate": 0.02,
                        "response_time": {
                            "avg": 145.2,
                            "p95": 289.7,
                            "p99": 456.3
                        }
                    }
                }))
            }
            Some(action) => {
                Err(format!("未知操作: {}", action))
            }
            None => {
                Err("缺少action字段".to_string())
            }
        }
    } else {
        Err("请求必须是JSON对象".to_string())
    }
}

#[cfg(feature = "json")]
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== JSON格式管理示例 ===\n");

    // 服务器配置：使用JSON格式
    let server_config = Config::with_auth(
        ConnectionMode::Port {
            host: "127.0.0.1".to_string(),
            port: 8085
        },
        DataFormat::Json,
        AuthMode::Fixed("json_admin_token".to_string())
    );

    // 启动JSON管理服务器
    let mut server = Server::new(server_config)?;
    server.build().await?;
    server.listen().await?;

    println!("JSON管理服务器已启动，监听端口 8085");
    println!("数据格式: JSON");
    println!();

    // 服务器处理JSON指令
    let server_handle = tokio::spawn(async move {
        println!("等待JSON管理指令...");

        loop {
            match server.accept().await {
                Ok(mut connection) => {
                    match connection.receive().await {
                        Ok(command) => {
                            println!("收到JSON指令: {}", command.data);

                            // 处理JSON业务逻辑
                            let response_data = match handle_json_management(&command.data) {
                                Ok(result) => result.to_string(),
                                Err(err_msg) => {
                                    json!({
                                        "status": "error",
                                        "message": err_msg
                                    }).to_string()
                                }
                            };

                            let response = Response::new(response_data);

                            if let Err(e) = connection.send(&response).await {
                                eprintln!("发送JSON响应失败: {}", e);
                            } else {
                                println!("JSON响应已发送");
                            }
                        }
                        Err(e) => {
                            eprintln!("接收JSON指令失败: {}", e);
                        }
                    }
                    println!("等待下一个JSON指令...\n");
                }
                Err(e) => {
                    eprintln!("接受JSON连接失败: {}", e);
                    tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
                }
            }
        }
    });

    // 给服务器启动时间
    tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;

    // 客户端配置
    let client_config = Config::with_auth(
        ConnectionMode::Port {
            host: "127.0.0.1".to_string(),
            port: 8085
        },
        DataFormat::Json,
        AuthMode::Fixed("json_admin_token".to_string())
    );

    let client = Client::new(client_config)?;
    println!("=== 客户端JSON操作 ===\n");

    // 模拟各种JSON管理操作
    let json_operations = vec![
        // 获取配置
        json!({
            "action": "get_config"
        }).to_string(),

        // 更新配置
        json!({
            "action": "update_config",
            "section": "debug",
            "value": true
        }).to_string(),

        // 列出服务
        json!({
            "action": "list_services"
        }).to_string(),

        // 重启服务
        json!({
            "action": "restart_service",
            "service": "worker"
        }).to_string(),

        // 获取指标
        json!({
            "action": "get_metrics"
        }).to_string(),

        // 错误的操作
        json!({
            "action": "invalid_action"
        }).to_string(),

        // 格式错误的JSON
        "{invalid json}".to_string(),
    ];

    for (i, json_cmd) in json_operations.iter().enumerate() {
        println!("操作{}: {}", i + 1, json_cmd);

        let command = Command::new(json_cmd.clone());
        match client.send_command(&command).await {
            Ok(response) => {
                println!("响应: {}", response.data);

                // 尝试解析并美化JSON响应
                if let Ok(parsed) = serde_json::from_str::<serde_json::Value>(&response.data) {
                    if let Ok(formatted) = serde_json::to_string_pretty(&parsed) {
                        println!("格式化响应:\n{}", formatted);
                    }
                }
            }
            Err(e) => {
                println!("操作失败: {}", e);
            }
        }
        println!("---");
    }

    println!("JSON管理演示完成！按 Ctrl+C 停止服务器");

    // 保持服务器运行
    server_handle.await?;

    Ok(())
}

#[cfg(not(feature = "json"))]
fn main() {
    println!("此示例需要启用'json'特性。");
    println!("运行命令: cargo run --example json --features json");
}