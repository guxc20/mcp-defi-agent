mod config;
mod error;
mod ethereum;
mod tools;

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
use crate::ethereum::EthereumClient;
use crate::tools::{GetBalanceInput, GetBalanceOutput, format_balance};

/// DeFi Agent 服务
#[derive(Clone)]
struct DefiAgentService {
    tool_router: ToolRouter<DefiAgentService>,
    config: Config,
    eth_client: EthereumClient,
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
    fn new(config: Config, eth_client: EthereumClient) -> Self {
        Self {
            tool_router: Self::tool_router(),
            config,
            eth_client,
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

    /// Get Balance 工具 - 查询 ETH 和 ERC20 代币余额
    #[tool(description = "查询钱包的 ETH 或 ERC20 代币余额")]
    async fn get_balance(
        &self,
        Parameters(input): Parameters<GetBalanceInput>,
    ) -> Result<CallToolResult, McpError> {
        tracing::info!(
            address = ?input.address,
            token_address = ?input.token_address,
            "get_balance 工具被调用"
        );

        // 查询余额
        let result = self.query_balance(input).await;

        match result {
            Ok(output) => {
                let response = serde_json::to_string_pretty(&output)
                    .map_err(|e| McpError::internal_error(e.to_string(), None))?;

                Ok(CallToolResult::success(vec![Content::text(response)]))
            }
            Err(e) => {
                tracing::error!("查询余额失败: {}", e);
                Err(McpError::internal_error(format!("查询余额失败: {}", e), None))
            }
        }
    }
}

impl DefiAgentService {
    /// 查询余额的内部实现
    async fn query_balance(&self, input: GetBalanceInput) -> anyhow::Result<GetBalanceOutput> {
        let address = input.address.clone();

        // 获取当前区块号
        let block_number = self.eth_client.get_block_number().await?;

        // 判断是查询 ETH 还是 ERC20 代币
        if let Some(token_address) = input.token_address {
            // 查询 ERC20 代币余额
            tracing::info!(?address, ?token_address, "查询 ERC20 代币余额");

            let balance = self.eth_client
                .get_token_balance(&token_address, &address)
                .await?;

            let decimals = self.eth_client
                .get_token_decimals(&token_address)
                .await?;

            let symbol = self.eth_client
                .get_token_symbol(&token_address)
                .await?;

            let name = self.eth_client
                .get_token_name(&token_address)
                .await
                .ok();

            let balance_formatted = format_balance(balance, decimals);

            Ok(GetBalanceOutput {
                address,
                balance: balance_formatted,
                balance_raw: balance.to_string(),
                symbol,
                decimals,
                name,
                token_address: Some(token_address),
                block_number: block_number.as_u64(),
            })
        } else {
            // 查询 ETH 余额
            tracing::info!(?address, "查询 ETH 余额");

            let balance = self.eth_client
                .get_eth_balance(&address)
                .await?;

            let decimals = 18u8; // ETH 固定 18 位小数
            let balance_formatted = format_balance(balance, decimals);

            Ok(GetBalanceOutput {
                address,
                balance: balance_formatted,
                balance_raw: balance.to_string(),
                symbol: "ETH".to_string(),
                decimals,
                name: Some("Ethereum".to_string()),
                token_address: None,
                block_number: block_number.as_u64(),
            })
        }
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
                 - get_balance: 查询 ETH 和 ERC20 代币余额\n\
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

    // 创建以太坊客户端
    tracing::info!("🔗 连接到以太坊网络...");
    let eth_client = EthereumClient::new(&config.eth_rpc_url, config.chain_id)
        .await
        .map_err(|e| {
            tracing::error!("以太坊客户端创建失败: {}", e);
            anyhow::anyhow!("以太坊客户端创建失败: {}", e)
        })?;

    // 创建 DeFi Agent 服务
    let service = DefiAgentService::new(config, eth_client);

    tracing::info!("✅ 已注册工具: get_balance, echo, ping");
    tracing::info!("📡 MCP 服务器使用 stdio 传输，等待客户端连接...");

    // 启动服务器（使用 stdio 传输）
    let server = service.serve(stdio()).await?;

    // 等待服务器关闭
    server.waiting().await?;

    tracing::info!("👋 MCP 服务器已关闭");

    Ok(())
}
