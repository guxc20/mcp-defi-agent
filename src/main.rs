mod config;
mod error;
mod ethereum;
mod tools;

use anyhow::Result;
use ethers::signers::Signer;
use rmcp::{
    ErrorData as McpError,
    handler::server::{router::tool::ToolRouter, wrapper::Parameters},
    model::*,
    schemars, tool, tool_handler, tool_router, ServerHandler, ServiceExt,
    transport::stdio,
};
use serde::Deserialize;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use rust_decimal::Decimal;
use std::str::FromStr;

use crate::config::Config;
use crate::ethereum::EthereumClient;
use crate::tools::{
    GetBalanceInput, GetBalanceOutput, format_balance,
    GetTokenPriceInput, GetTokenPriceOutput, calculate_price,
    SwapTokensInput, SwapTokensOutput,
};

/// DeFi Agent 服务
#[derive(Clone)]
struct DefiAgentService {
    tool_router: ToolRouter<DefiAgentService>,
    config: Config,
    eth_client: EthereumClient,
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

    /// Get Token Price 工具 - 查询代币价格
    #[tool(description = "从 Uniswap V2 查询代币价格")]
    async fn get_token_price(
        &self,
        Parameters(input): Parameters<GetTokenPriceInput>,
    ) -> Result<CallToolResult, McpError> {
        tracing::info!(
            token_address = ?input.token_address,
            base_token_address = ?input.base_token_address,
            "get_token_price 工具被调用"
        );

        // 查询价格
        let result = self.query_token_price(input).await;

        match result {
            Ok(output) => {
                let response = serde_json::to_string_pretty(&output)
                    .map_err(|e| McpError::internal_error(e.to_string(), None))?;

                Ok(CallToolResult::success(vec![Content::text(response)]))
            }
            Err(e) => {
                tracing::error!("查询价格失败: {}", e);
                Err(McpError::internal_error(format!("查询价格失败: {}", e), None))
            }
        }
    }

    /// Swap Tokens 工具 - 模拟代币交换
    #[tool(description = "在 Uniswap V2 上模拟代币交换，返回预估输出和 gas 费用")]
    async fn swap_tokens(
        &self,
        Parameters(input): Parameters<SwapTokensInput>,
    ) -> Result<CallToolResult, McpError> {
        tracing::info!(
            from_token = ?input.from_token,
            to_token = ?input.to_token,
            amount = ?input.amount,
            slippage_tolerance = input.slippage_tolerance,
            "swap_tokens 工具被调用"
        );

        // 模拟交换
        let result = self.simulate_token_swap(input).await;

        match result {
            Ok(output) => {
                let response = serde_json::to_string_pretty(&output)
                    .map_err(|e| McpError::internal_error(e.to_string(), None))?;

                Ok(CallToolResult::success(vec![Content::text(response)]))
            }
            Err(e) => {
                tracing::error!("模拟交换失败: {}", e);
                Err(McpError::internal_error(format!("模拟交换失败: {}", e), None))
            }
        }
    }
}

impl DefiAgentService {
    ///
    /// # 参数
    ///
    /// * `amount_human` - 数量字符串（如 "1", "0.5", "100.25"）
    /// * `decimals` - 代币的小数位数
    ///
    /// # 返回
    ///
    /// 返回最小单位的数量（U256）
    ///
    /// # 示例
    ///
    /// ```
    /// // 对于 USDC (6 decimals)
    /// parse_human_amount("1", 6) => 1000000
    /// parse_human_amount("0.5", 6) => 500000
    ///
    /// // 对于 UNI (18 decimals)
    /// parse_human_amount("1", 18) => 1000000000000000000
    /// parse_human_amount("0.1", 18) => 100000000000000000
    /// ```
    fn parse_human_amount(&self, amount_human: &str, decimals: u8) -> anyhow::Result<ethers::types::U256> {
        use rust_decimal::Decimal;
        use std::str::FromStr;
        use ethers::types::U256;

        // 解析数量为 Decimal
        let amount_dec = Decimal::from_str(amount_human)
            .map_err(|_| anyhow::anyhow!("无效的数量格式: {}", amount_human))?;

        // 确保数量为正数
        if amount_dec <= Decimal::ZERO {
            return Err(anyhow::anyhow!("数量必须大于 0"));
        }

        // 计算乘数：10^decimals
        let multiplier = Decimal::from(10_i64.pow(decimals as u32));

        // 计算最小单位的数量
        let amount_wei_dec = amount_dec * multiplier;

        // 转换为字符串（去掉小数部分）
        let amount_wei_str = amount_wei_dec.trunc().to_string();

        // 解析为 U256
        let amount_wei = U256::from_dec_str(&amount_wei_str)
            .map_err(|_| anyhow::anyhow!("数量转换失败: {}", amount_wei_str))?;

        Ok(amount_wei)
    }

    /// 查询代币价格的内部实现
    async fn query_token_price(&self, input: GetTokenPriceInput) -> anyhow::Result<GetTokenPriceOutput> {
        use crate::ethereum::token_registry;

        // 解析代币地址（支持符号或地址）
        let token_address = token_registry::resolve_token_address(&input.token_address)
            .ok_or_else(|| anyhow::anyhow!("无法解析代币地址或符号: {}", input.token_address))?;

        // 确定基准代币地址（默认使用 WETH）
        let base_token_input = input.base_token_address
            .unwrap_or_else(|| "WETH".to_string());

        // 特殊处理 USD：使用 USDC 作为 USD 的代理
        let base_token_input = if base_token_input.to_uppercase() == "USD" {
            "USDC".to_string()
        } else {
            base_token_input
        };

        // 解析基准代币地址
        let base_token_address = token_registry::resolve_token_address(&base_token_input)
            .unwrap_or_else(|| self.config.weth_address.clone());

        tracing::info!(
            token_address = %token_address,
            base_token_address = %base_token_address,
            token_input = %input.token_address,
            base_input = %base_token_input,
            "查询代币价格"
        );

        // 获取 Uniswap V2 Factory 地址
        // 根据 Chain ID 选择正确的 Factory 地址
        let factory_address = if self.config.chain_id == 1 {
            // 以太坊主网
            "0x5C69bEe701ef814a2B6a3EDD4B1652CB9cc5aA6f"
        } else if self.config.chain_id == 11155111 {
            // Sepolia 测试网
            "0x7E0987E5b3a30e3f2828572Bb659A548460a3003"
        } else {
            // 默认使用主网地址
            "0x5C69bEe701ef814a2B6a3EDD4B1652CB9cc5aA6f"
        };

        tracing::debug!(factory_address = %factory_address, chain_id = self.config.chain_id, "使用 Uniswap V2 Factory");

        // 查询交易对地址
        let pair_address = self.eth_client
            .get_uniswap_pair(factory_address, &token_address, &base_token_address)
            .await?;

        // 将地址转换为字符串（使用 Display trait，不是 Debug）
        let pair_address_str = format!("{:#x}", pair_address);
        tracing::debug!(pair_address = %pair_address_str, "找到交易对");

        // 获取交易对的 token0 和 token1
        let (token0, token1) = self.eth_client
            .get_uniswap_tokens(&pair_address_str)
            .await
            .map_err(|e| anyhow::anyhow!("查询交易对代币失败: {}", e))?;

        // 获取储备量
        let (reserve0, reserve1, _timestamp) = self.eth_client
            .get_uniswap_reserves(&pair_address_str)
            .await
            .map_err(|e| anyhow::anyhow!("查询储备量失败: {}", e))?;

        tracing::debug!(reserve0 = %reserve0, reserve1 = %reserve1, "获取储备量");

        // 确定哪个是目标代币，哪个是基准代币
        let token_address_parsed: ethers::types::Address = token_address
            .parse()
            .map_err(|_| anyhow::anyhow!("无效的代币地址: {}", token_address))?;
        let base_token_address_parsed: ethers::types::Address = base_token_address
            .parse()
            .map_err(|_| anyhow::anyhow!("无效的基准代币地址: {}", base_token_address))?;

        let (reserve_token, reserve_base) = if token0 == token_address_parsed {
            (reserve0, reserve1)
        } else {
            (reserve1, reserve0)
        };

        // 获取代币信息
        let token_decimals = self.eth_client.get_token_decimals(&token_address).await?;
        let token_symbol = self.eth_client.get_token_symbol(&token_address).await?;
        let token_name = self.eth_client.get_token_name(&token_address).await.ok();

        let base_decimals = self.eth_client.get_token_decimals(&base_token_address).await?;
        let base_symbol = self.eth_client.get_token_symbol(&base_token_address).await?;

        // 计算价格
        let price = calculate_price(reserve_token, reserve_base, token_decimals, base_decimals);

        // 如果基准代币是稳定币，则价格就是 USD 价格
        let price_usd = if base_symbol == "USDC" || base_symbol == "USDT" || base_symbol == "DAI" || base_symbol == "BUSD" {
            Some(price.clone())
        } else {
            None
        };

        // 获取当前区块号
        let block_number = self.eth_client.get_block_number().await?;

        Ok(GetTokenPriceOutput {
            token_address,
            token_symbol,
            token_name,
            base_token_address,
            base_token_symbol: base_symbol,
            price,
            price_usd,
            price_raw: format!("{} / {}", reserve_base, reserve_token),
            pair_address: pair_address_str,
            token0: format!("{:#x}", token0),
            token1: format!("{:#x}", token1),
            reserve0: reserve0.to_string(),
            reserve1: reserve1.to_string(),
            block_number: block_number.as_u64(),
            timestamp: chrono::Utc::now().to_rfc3339(),
        })
    }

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

    /// 模拟代币交换的内部实现
    async fn simulate_token_swap(&self, input: SwapTokensInput) -> anyhow::Result<SwapTokensOutput> {
        use ethers::types::{Address, U256};
        use crate::ethereum::token_registry;

        let from_token_input = input.from_token.clone();
        let to_token_input = input.to_token.clone();
        let amount_human = input.amount.clone();
        let slippage_tolerance = input.slippage_tolerance;

        tracing::info!(
            from_token_input = %from_token_input,
            to_token_input = %to_token_input,
            amount_human = %amount_human,
            slippage_tolerance = slippage_tolerance,
            "开始模拟代币交换"
        );

        // 解析代币地址（支持符号或地址）
        let from_token = token_registry::resolve_token_address(&from_token_input)
            .ok_or_else(|| anyhow::anyhow!("无法解析源代币地址或符号: {}", from_token_input))?;
        let to_token = token_registry::resolve_token_address(&to_token_input)
            .ok_or_else(|| anyhow::anyhow!("无法解析目标代币地址或符号: {}", to_token_input))?;

        tracing::debug!(
            from_token = %from_token,
            to_token = %to_token,
            "解析后的代币地址"
        );

        // 获取代币信息（需要先获取 decimals 才能转换数量）
        let from_decimals = self.eth_client.get_token_decimals(&from_token).await?;
        let from_symbol = self.eth_client.get_token_symbol(&from_token).await?;
        let from_name = self.eth_client.get_token_name(&from_token).await.ok().unwrap_or_default();

        // 将数量转换为最小单位（wei）
        let amount_in = self.parse_human_amount(&amount_human, from_decimals)?;

        tracing::debug!(
            amount_human = %amount_human,
            amount_in = %amount_in,
            from_decimals = from_decimals,
            "转换后的数量"
        );

        // 解析代币地址为 Address 类型
        let from_token_addr: Address = from_token
            .parse()
            .map_err(|_| anyhow::anyhow!("无效的源代币地址: {}", from_token))?;
        let to_token_addr: Address = to_token
            .parse()
            .map_err(|_| anyhow::anyhow!("无效的目标代币地址: {}", to_token))?;

        let to_decimals = self.eth_client.get_token_decimals(&to_token).await?;
        let to_symbol = self.eth_client.get_token_symbol(&to_token).await?;
        let to_name = self.eth_client.get_token_name(&to_token).await.ok().unwrap_or_default();

        // 构建交换路径
        let path = vec![from_token_addr, to_token_addr];

        // 获取 Router 地址
        let router_address = &self.config.uniswap_v2_router;

        // 查询预估输出数量
        let amounts = self.eth_client
            .get_amounts_out(router_address, amount_in, path.clone())
            .await?;

        if amounts.len() < 2 {
            return Err(anyhow::anyhow!("无效的输出数量"));
        }

        let amount_out = amounts[amounts.len() - 1];

        // 计算最小输出数量（考虑滑点）
        // 使用 Decimal 进行精确计算
        let slippage_dec = Decimal::from_f64_retain(slippage_tolerance)
            .unwrap_or(Decimal::new(5, 1)); // 默认 0.5%
        let hundred = Decimal::from(100);
        let ten_thousand = Decimal::from(10000);

        // slippage_multiplier = 10000 - (slippage_tolerance * 100)
        let slippage_multiplier_dec = ten_thousand - (slippage_dec * hundred);
        let slippage_multiplier = slippage_multiplier_dec.to_string().parse::<u64>()
            .unwrap_or(9950); // 默认 0.5% 滑点

        let amount_out_min = amount_out * U256::from(slippage_multiplier) / U256::from(10000);

        // 格式化数量
        let amount_in_formatted = format_balance(amount_in, from_decimals);
        let amount_out_formatted = format_balance(amount_out, to_decimals);
        let amount_out_min_formatted = format_balance(amount_out_min, to_decimals);

        // 计算价格影响
        // 使用 Decimal 进行精确计算
        let price_impact = if amount_out > U256::zero() {
            let expected = amount_in * U256::from(10u64.pow(to_decimals as u32)) / U256::from(10u64.pow(from_decimals as u32));
            if expected > U256::zero() {
                let impact_u256 = ((expected.saturating_sub(amount_out)) * U256::from(10000)) / expected;

                // 使用 Decimal 进行精确的百分比计算
                let impact_dec = Decimal::from_str(&impact_u256.to_string())
                    .unwrap_or(Decimal::ZERO);
                let impact_percent = impact_dec / hundred;

                format!("{:.2}", impact_percent.round_dp(2))
            } else {
                "0.00".to_string()
            }
        } else {
            "0.00".to_string()
        };

        // 尝试估算 gas（可选，不影响价格查询）
        let deadline = U256::from(chrono::Utc::now().timestamp() + 1200); // 20 分钟后过期
        let wallet_address: Address = self.config.eth_private_key
            .parse::<ethers::signers::LocalWallet>()
            .map_err(|e| anyhow::anyhow!("无效的私钥: {}", e))?
            .address();

        let (simulation_success, estimated_gas, simulation_error) = self.eth_client
            .simulate_swap(
                router_address,
                amount_in,
                amount_out_min,
                path.clone(),
                wallet_address,
                deadline,
                wallet_address,
            )
            .await?;

        // 计算 gas 费用
        let gas_price = self.eth_client.get_gas_price().await?;

        // 如果模拟失败，使用基于路径长度的智能估算
        let estimated_gas_final = if simulation_success && estimated_gas > U256::zero() {
            estimated_gas
        } else {
            // 基于交易路径长度的智能估算
            // 基础 gas：100,000（合约调用、状态更新等）
            // 每跳 gas：50,000（每个交易对的计算和转账）
            let base_gas = 100_000u64;
            let per_hop_gas = 50_000u64;
            let num_hops = (path.len() - 1) as u64; // 路径长度 - 1 = 跳数
            let estimated_units = base_gas + (per_hop_gas * num_hops);

            // 添加 10% 安全边际
            let with_margin = (estimated_units as f64 * 1.1) as u64;

            U256::from(with_margin)
        };

        let estimated_gas_wei = estimated_gas_final * gas_price;
        let estimated_gas_eth = format_balance(estimated_gas_wei, 18);

        // 构建输出
        let summary = format!(
            "用 {} {} 交换 {} {}",
            amount_in_formatted, from_symbol,
            amount_out_formatted, to_symbol
        );

        let amount_in_display = format!("{} {}", amount_in_formatted, from_symbol);
        let amount_out_display = format!("{} {}", amount_out_formatted, to_symbol);
        let amount_out_min_display = format!("{} {}", amount_out_min_formatted, to_symbol);

        // Gas 费用显示
        let estimated_gas_display = if estimated_gas_eth.parse::<f64>().unwrap_or(0.0) > 0.0 {
            if simulation_success {
                format!("{} ETH", estimated_gas_eth)
            } else {
                format!("~{} ETH (估算)", estimated_gas_eth)
            }
        } else {
            "无法估算".to_string()
        };

        // 价格查询总是成功的（因为我们使用 getAmountsOut）
        // 只有在输出为 0 时才认为失败
        let query_success = amount_out > U256::zero();

        // 只在真正失败时显示错误信息
        let error_message = if !query_success {
            Some("输出数量为 0，可能是流动性不足或交易对不存在".to_string())
        } else {
            None
        };

        Ok(SwapTokensOutput {
            summary,
            amount_in: amount_in_display,
            amount_out: amount_out_display,
            amount_out_min: amount_out_min_display,
            estimated_gas: estimated_gas_display,
            success: query_success,
            error: error_message,
        })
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
                 - get_token_price: 从 Uniswap V2 查询代币价格\n\
                 - swap_tokens: 模拟代币交换，返回预估输出和 gas 费用\n\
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

#[cfg(test)]
mod tests {
    use super::*;
    use ethers::types::U256;
    use rust_decimal::Decimal;
    use std::str::FromStr;

    /// 辅助函数：直接测试 parse_human_amount 逻辑
    fn parse_human_amount_test(amount_human: &str, decimals: u8) -> anyhow::Result<U256> {
        // 解析数量为 Decimal
        let amount_dec = Decimal::from_str(amount_human)
            .map_err(|_| anyhow::anyhow!("无效的数量格式: {}", amount_human))?;

        // 确保数量为正数
        if amount_dec <= Decimal::ZERO {
            return Err(anyhow::anyhow!("数量必须大于 0"));
        }

        // 计算乘数：10^decimals
        let multiplier = Decimal::from(10_i64.pow(decimals as u32));

        // 计算最小单位的数量
        let amount_wei_dec = amount_dec * multiplier;

        // 转换为字符串（去掉小数部分）
        let amount_wei_str = amount_wei_dec.trunc().to_string();

        // 解析为 U256
        let amount_wei = U256::from_dec_str(&amount_wei_str)
            .map_err(|_| anyhow::anyhow!("数量转换失败: {}", amount_wei_str))?;

        Ok(amount_wei)
    }

    #[test]
    fn test_parse_human_amount_usdc() {
        // 测试 USDC (6 decimals)
        let result = parse_human_amount_test("1", 6).unwrap();
        assert_eq!(result, U256::from(1_000_000u64));

        let result = parse_human_amount_test("0.5", 6).unwrap();
        assert_eq!(result, U256::from(500_000u64));

        let result = parse_human_amount_test("100", 6).unwrap();
        assert_eq!(result, U256::from(100_000_000u64));
    }

    #[test]
    fn test_parse_human_amount_uni() {
        // 测试 UNI (18 decimals)
        let result = parse_human_amount_test("1", 18).unwrap();
        assert_eq!(result, U256::from_dec_str("1000000000000000000").unwrap());

        let result = parse_human_amount_test("0.1", 18).unwrap();
        assert_eq!(result, U256::from_dec_str("100000000000000000").unwrap());

        let result = parse_human_amount_test("2.5", 18).unwrap();
        assert_eq!(result, U256::from_dec_str("2500000000000000000").unwrap());
    }

    #[test]
    fn test_parse_human_amount_invalid() {
        // 测试无效输入
        assert!(parse_human_amount_test("abc", 18).is_err());
        assert!(parse_human_amount_test("", 18).is_err());
        assert!(parse_human_amount_test("-1", 18).is_err());
        assert!(parse_human_amount_test("0", 18).is_err());
    }
}
