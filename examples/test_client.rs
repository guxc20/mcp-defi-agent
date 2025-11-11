/// 简单的 MCP 客户端，用于测试 MCP DeFi Agent
/// 
/// 运行方式：
/// ```bash
/// cargo run --example test_client
/// ```

use anyhow::Result;
use rmcp::{
    model::CallToolRequestParam,
    service::ServiceExt,
    transport::{TokioChildProcess, ConfigureCommandExt},
};
use tokio::process::Command;

#[tokio::main]
async fn main() -> Result<()> {
    // 初始化日志
    tracing_subscriber::fmt::init();

    println!("🚀 启动 MCP DeFi Agent 客户端...\n");

    // 启动 MCP 服务器进程
    let service = ().serve(TokioChildProcess::new(Command::new("cargo").configure(|cmd| {
        cmd.arg("run")
            .arg("--manifest-path")
            .arg("/Users/guxc/GolandProjects/mcp-defi-agent/Cargo.toml");
    }))?).await?;

    // 获取服务器信息
    let server_info = service.peer_info();
    println!("✅ 连接到服务器:");
    println!("   协议版本: {:?}", server_info.protocol_version);
    println!("   服务器信息: {:?}\n", server_info.server_info);

    // 列出所有可用工具
    println!("📋 列出所有可用工具...");
    let tools = service.list_tools(Default::default()).await?;
    println!("   找到 {} 个工具:", tools.tools.len());
    for tool in &tools.tools {
        println!("   - {}: {}", tool.name, tool.description.as_deref().unwrap_or("无描述"));
    }
    println!();

    // 测试 ping 工具
    println!("🏓 测试 ping 工具...");
    let ping_result = service
        .call_tool(CallToolRequestParam {
            name: "ping".into(),
            arguments: None,
        })
        .await?;
    println!("   结果: {:?}\n", ping_result);

    // 测试 echo 工具
    println!("📢 测试 echo 工具...");
    let echo_result = service
        .call_tool(CallToolRequestParam {
            name: "echo".into(),
            arguments: serde_json::json!({
                "message": "Hello from test client!"
            }).as_object().cloned(),
        })
        .await?;
    println!("   结果: {:?}\n", echo_result);

    // 关闭连接
    println!("👋 关闭连接...");
    service.cancel().await?;
    
    println!("✅ 测试完成！");
    
    Ok(())
}

