mod config;
mod error;

use anyhow::Result;
use rmcp::{
    ErrorData as McpError,
    handler::server::{router::tool::ToolRouter, wrapper::Parameters},
    model::*,
    schemars, tool, tool_handler, tool_router, ServerHandler, ServiceExt,
    transport::stdio,
};
use serde::Deserialize;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use crate::config::Config;

/// DeFi Agent 服务
#[derive(Debug, Clone)]
struct DefiAgentService {
    tool_router: ToolRouter<DefiAgentService>,
    config: Config,
}

/// Echo 工具的输入参数
#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct EchoInput {
    #[schemars(description = "要回显的消息")]
    message: String,
}

/// 工具路由器实现
#[tool_router]
impl DefiAgentService {
    fn new(config: Config) -> Self {
        Self {
            tool_router: Self::tool_router(),
            config,
        }
    }

    /// Echo 工具 - 用于测试 MCP 服务器
    #[tool(description = "回显消息，用于测试 MCP 服务器连接")]
    async fn echo(
        &self,
        Parameters(EchoInput { message }): Parameters<EchoInput>,
    ) -> Result<CallToolResult, McpError> {
        tracing::info!(?message, "Echo 工具被调用");

        let response = serde_json::json!({
            "message": format!("收到消息: {}", message),
            "timestamp": chrono::Utc::now().to_rfc3339(),
            "config_loaded": true,
        });

        Ok(CallToolResult::success(vec![Content::text(
            serde_json::to_string_pretty(&response).unwrap()
        )]))
    }

    /// Ping 工具 - 用于健康检查
    #[tool(description = "健康检查，返回服务器状态")]
    async fn ping(&self) -> Result<CallToolResult, McpError> {
        tracing::info!("Ping 工具被调用");

        let response = serde_json::json!({
            "status": "ok",
            "message": "MCP DeFi Agent 运行正常",
            "timestamp": chrono::Utc::now().to_rfc3339(),
            "rpc_url": &self.config.eth_rpc_url,
        });

        Ok(CallToolResult::success(vec![Content::text(
            serde_json::to_string_pretty(&response).unwrap()
        )]))
    }
}

/// 服务器处理器实现
#[tool_handler]
impl ServerHandler for DefiAgentService {
    fn get_info(&self) -> ServerInfo {
        ServerInfo {
            protocol_version: ProtocolVersion::V_2024_11_05,
            capabilities: ServerCapabilities::builder().enable_tools().build(),
            server_info: Implementation::from_build_env(),
            instructions: Some(
                "MCP DeFi Agent - 以太坊 DeFi 操作工具集。\n\
                 支持的功能：\n\
                 - echo: 测试连接\n\
                 - ping: 健康检查\n\
                 更多功能即将推出..."
                    .to_string(),
            ),
        }
    }
}

/// 初始化日志系统
fn init_logging() {
    // 设置日志格式 - 输出到 stderr 以避免干扰 stdio 传输
    let fmt_layer = tracing_subscriber::fmt::layer()
        .with_target(true)
        .with_thread_ids(false)
        .with_file(true)
        .with_line_number(true)
        .with_writer(std::io::stderr); // 重要：输出到 stderr

    // 设置日志级别过滤器
    let filter_layer = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info"));

    // 组合并初始化
    tracing_subscriber::registry()
        .with(filter_layer)
        .with(fmt_layer)
        .init();
}

#[tokio::main]
async fn main() -> Result<()> {
    // 初始化日志
    init_logging();

    tracing::info!("🚀 MCP DeFi Agent 启动中...");

    // 加载配置
    let config = Config::from_env()
        .map_err(|e| {
            tracing::error!("配置加载失败: {}", e);
            e
        })?;

    // 打印配置信息
    config.log_info();

    // 创建 DeFi Agent 服务
    let service = DefiAgentService::new(config);

    tracing::info!("✅ 已注册工具: echo, ping");
    tracing::info!("📡 MCP 服务器使用 stdio 传输，等待客户端连接...");

    // 启动服务器（使用 stdio 传输）
    let server = service.serve(stdio()).await?;

    // 等待服务器关闭
    server.waiting().await?;

    tracing::info!("👋 MCP 服务器已关闭");

    Ok(())
}
