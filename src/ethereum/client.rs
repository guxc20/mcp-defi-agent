//! 以太坊客户端封装
//! 
//! 提供与以太坊网络交互的核心功能

use ethers::prelude::*;
use std::sync::Arc;
use crate::error::{DeFiError, Result};

/// 以太坊客户端
#[derive(Clone)]
pub struct EthereumClient {
    /// Provider 实例
    provider: Arc<Provider<Http>>,
    /// 链 ID
    chain_id: u64,
}

impl EthereumClient {
    /// 创建新的以太坊客户端
    /// 
    /// # 参数
    /// 
    /// * `rpc_url` - 以太坊 RPC 节点 URL
    /// * `chain_id` - 链 ID
    /// 
    /// # 示例
    ///
    /// ```no_run
    /// use mcp_defi_agent::ethereum::EthereumClient;
    ///
    /// # async fn example() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = EthereumClient::new(
    ///     "https://eth-mainnet.g.alchemy.com/v2/your-api-key",
    ///     1
    /// ).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn new(rpc_url: &str, chain_id: u64) -> Result<Self> {
        tracing::info!(?rpc_url, chain_id, "创建以太坊客户端");
        
        // 创建 HTTP Provider
        let provider = Provider::<Http>::try_from(rpc_url)
            .map_err(|e| DeFiError::RpcError(e.to_string()))?;
        
        let provider = Arc::new(provider);
        
        // 验证连接
        let block_number = provider
            .get_block_number()
            .await
            .map_err(|e| DeFiError::NetworkError(e.to_string()))?;
        
        tracing::info!(
            block_number = %block_number,
            "成功连接到以太坊网络"
        );
        
        Ok(Self {
            provider,
            chain_id,
        })
    }
    
    /// 获取 ETH 余额
    /// 
    /// # 参数
    /// 
    /// * `address` - 钱包地址
    /// 
    /// # 返回
    /// 
    /// 返回 ETH 余额（单位：wei）
    pub async fn get_eth_balance(&self, address: &str) -> Result<U256> {
        tracing::debug!(?address, "查询 ETH 余额");
        
        // 解析地址
        let address: Address = address
            .parse()
            .map_err(|_| DeFiError::InvalidAddress(address.to_string()))?;
        
        // 查询余额
        let balance = self.provider
            .get_balance(address, None)
            .await
            .map_err(|e| DeFiError::RpcError(e.to_string()))?;
        
        tracing::debug!(?address, ?balance, "ETH 余额查询成功");
        
        Ok(balance)
    }
    
    /// 获取 ERC20 代币余额
    /// 
    /// # 参数
    /// 
    /// * `token_address` - 代币合约地址
    /// * `wallet_address` - 钱包地址
    /// 
    /// # 返回
    /// 
    /// 返回代币余额（单位：最小单位，需要根据 decimals 转换）
    pub async fn get_token_balance(
        &self,
        token_address: &str,
        wallet_address: &str,
    ) -> Result<U256> {
        tracing::debug!(
            ?token_address,
            ?wallet_address,
            "查询 ERC20 代币余额"
        );
        
        // 解析地址
        let token_address: Address = token_address
            .parse()
            .map_err(|_| DeFiError::InvalidAddress(token_address.to_string()))?;
        
        let wallet_address: Address = wallet_address
            .parse()
            .map_err(|_| DeFiError::InvalidAddress(wallet_address.to_string()))?;
        
        // 创建 ERC20 合约实例
        let contract = super::contracts::erc20::ERC20::new(
            token_address,
            self.provider.clone(),
        );
        
        // 查询余额
        let balance = contract
            .balance_of(wallet_address)
            .await
            .map_err(|e| DeFiError::ContractError(e.to_string()))?;
        
        tracing::debug!(
            ?token_address,
            ?wallet_address,
            ?balance,
            "ERC20 代币余额查询成功"
        );
        
        Ok(balance)
    }
    
    /// 获取 ERC20 代币的小数位数
    /// 
    /// # 参数
    /// 
    /// * `token_address` - 代币合约地址
    /// 
    /// # 返回
    /// 
    /// 返回代币的小数位数（通常是 18）
    pub async fn get_token_decimals(&self, token_address: &str) -> Result<u8> {
        tracing::debug!(?token_address, "查询代币小数位数");
        
        // 解析地址
        let token_address: Address = token_address
            .parse()
            .map_err(|_| DeFiError::InvalidAddress(token_address.to_string()))?;
        
        // 创建 ERC20 合约实例
        let contract = super::contracts::erc20::ERC20::new(
            token_address,
            self.provider.clone(),
        );
        
        // 查询小数位数
        let decimals = contract
            .decimals()
            .await
            .map_err(|e| DeFiError::ContractError(e.to_string()))?;
        
        tracing::debug!(?token_address, decimals, "代币小数位数查询成功");
        
        Ok(decimals)
    }
    
    /// 获取 ERC20 代币的符号
    /// 
    /// # 参数
    /// 
    /// * `token_address` - 代币合约地址
    /// 
    /// # 返回
    /// 
    /// 返回代币符号（如 "USDC", "DAI" 等）
    pub async fn get_token_symbol(&self, token_address: &str) -> Result<String> {
        tracing::debug!(?token_address, "查询代币符号");
        
        // 解析地址
        let token_address: Address = token_address
            .parse()
            .map_err(|_| DeFiError::InvalidAddress(token_address.to_string()))?;
        
        // 创建 ERC20 合约实例
        let contract = super::contracts::erc20::ERC20::new(
            token_address,
            self.provider.clone(),
        );
        
        // 查询符号
        let symbol = contract
            .symbol()
            .await
            .map_err(|e| DeFiError::ContractError(e.to_string()))?;
        
        tracing::debug!(?token_address, ?symbol, "代币符号查询成功");
        
        Ok(symbol)
    }
    
    /// 获取 ERC20 代币的名称
    /// 
    /// # 参数
    /// 
    /// * `token_address` - 代币合约地址
    /// 
    /// # 返回
    /// 
    /// 返回代币名称（如 "USD Coin", "Dai Stablecoin" 等）
    pub async fn get_token_name(&self, token_address: &str) -> Result<String> {
        tracing::debug!(?token_address, "查询代币名称");
        
        // 解析地址
        let token_address: Address = token_address
            .parse()
            .map_err(|_| DeFiError::InvalidAddress(token_address.to_string()))?;
        
        // 创建 ERC20 合约实例
        let contract = super::contracts::erc20::ERC20::new(
            token_address,
            self.provider.clone(),
        );
        
        // 查询名称
        let name = contract
            .name()
            .await
            .map_err(|e| DeFiError::ContractError(e.to_string()))?;
        
        tracing::debug!(?token_address, ?name, "代币名称查询成功");
        
        Ok(name)
    }
    
    /// 获取当前区块号
    pub async fn get_block_number(&self) -> Result<U64> {
        let block_number = self.provider
            .get_block_number()
            .await
            .map_err(|e| DeFiError::RpcError(e.to_string()))?;

        Ok(block_number)
    }

    /// 获取当前 gas 价格
    pub async fn get_gas_price(&self) -> Result<U256> {
        let gas_price = self.provider
            .get_gas_price()
            .await
            .map_err(|e| DeFiError::RpcError(e.to_string()))?;

        Ok(gas_price)
    }
    
    /// 获取链 ID
    pub fn chain_id(&self) -> u64 {
        self.chain_id
    }
    
    /// 获取 Provider 引用
    pub fn provider(&self) -> &Provider<Http> {
        &self.provider
    }

    /// 获取 Uniswap V2 交易对地址
    ///
    /// # 参数
    ///
    /// * `factory_address` - Uniswap V2 Factory 合约地址
    /// * `token_a` - 代币 A 地址
    /// * `token_b` - 代币 B 地址
    ///
    /// # 返回
    ///
    /// 返回交易对地址
    pub async fn get_uniswap_pair(
        &self,
        factory_address: &str,
        token_a: &str,
        token_b: &str,
    ) -> Result<Address> {
        tracing::debug!(
            factory_address = %factory_address,
            token_a = %token_a,
            token_b = %token_b,
            "查询 Uniswap 交易对"
        );

        // 解析地址
        let factory_address_parsed: Address = factory_address
            .parse()
            .map_err(|_| DeFiError::InvalidAddress(factory_address.to_string()))?;
        let token_a_parsed: Address = token_a
            .parse()
            .map_err(|_| DeFiError::InvalidAddress(token_a.to_string()))?;
        let token_b_parsed: Address = token_b
            .parse()
            .map_err(|_| DeFiError::InvalidAddress(token_b.to_string()))?;

        // 创建 Factory 合约实例
        let factory = super::contracts::uniswap::UniswapFactory::new(
            factory_address_parsed,
            self.provider.clone(),
        );

        // 查询交易对地址
        let pair_address = factory
            .get_pair(token_a_parsed, token_b_parsed)
            .await
            .map_err(|e| DeFiError::ContractError(e.to_string()))?;

        // 检查交易对是否存在
        if pair_address.is_zero() {
            return Err(DeFiError::ContractError(
                "交易对不存在".to_string()
            ));
        }

        tracing::debug!(pair_address = %pair_address, "交易对查询成功");

        Ok(pair_address)
    }

    /// 获取 Uniswap V2 交易对储备量
    ///
    /// # 参数
    ///
    /// * `pair_address` - 交易对地址
    ///
    /// # 返回
    ///
    /// 返回 (reserve0, reserve1, blockTimestampLast)
    pub async fn get_uniswap_reserves(
        &self,
        pair_address: &str,
    ) -> Result<(U256, U256, u32)> {
        tracing::debug!(pair_address = %pair_address, "查询 Uniswap 储备量");

        // 解析地址
        let pair_address_parsed: Address = pair_address
            .parse()
            .map_err(|_| DeFiError::InvalidAddress(pair_address.to_string()))?;

        // 创建 Pair 合约实例
        let pair = super::contracts::uniswap::UniswapPair::new(
            pair_address_parsed,
            self.provider.clone(),
        );

        // 查询储备量
        let (reserve0, reserve1, timestamp) = pair
            .get_reserves()
            .await
            .map_err(|e| DeFiError::ContractError(e.to_string()))?;

        tracing::debug!(reserve0 = %reserve0, reserve1 = %reserve1, timestamp, "储备量查询成功");

        Ok((reserve0, reserve1, timestamp))
    }

    /// 获取 Uniswap V2 交易对的 token0 和 token1
    ///
    /// # 参数
    ///
    /// * `pair_address` - 交易对地址
    ///
    /// # 返回
    ///
    /// 返回 (token0, token1)
    pub async fn get_uniswap_tokens(
        &self,
        pair_address: &str,
    ) -> Result<(Address, Address)> {
        tracing::debug!(pair_address = %pair_address, "查询 Uniswap 交易对代币");

        // 解析地址
        let pair_address_parsed: Address = pair_address
            .parse()
            .map_err(|_| DeFiError::InvalidAddress(pair_address.to_string()))?;

        // 创建 Pair 合约实例
        let pair = super::contracts::uniswap::UniswapPair::new(
            pair_address_parsed,
            self.provider.clone(),
        );

        // 查询 token0 和 token1
        let token0 = pair
            .token0()
            .await
            .map_err(|e| DeFiError::ContractError(e.to_string()))?;
        let token1 = pair
            .token1()
            .await
            .map_err(|e| DeFiError::ContractError(e.to_string()))?;

        tracing::debug!(token0 = %token0, token1 = %token1, "交易对代币查询成功");

        Ok((token0, token1))
    }

    /// 获取交换输出数量（通过 Uniswap V2 Router）
    ///
    /// # 参数
    ///
    /// * `router_address` - Uniswap V2 Router 地址
    /// * `amount_in` - 输入数量
    /// * `path` - 交换路径（代币地址数组）
    ///
    /// # 返回
    ///
    /// 返回输出数量数组，最后一个元素是最终输出数量
    pub async fn get_amounts_out(
        &self,
        router_address: &str,
        amount_in: U256,
        path: Vec<Address>,
    ) -> Result<Vec<U256>> {
        tracing::debug!(
            router_address = %router_address,
            amount_in = %amount_in,
            path_length = path.len(),
            "查询交换输出数量"
        );

        // 解析 Router 地址
        let router_address_parsed: Address = router_address
            .parse()
            .map_err(|_| DeFiError::InvalidAddress(router_address.to_string()))?;

        // 创建 Router 合约实例
        let router = super::contracts::uniswap::UniswapV2Router::new(
            router_address_parsed,
            self.provider.clone(),
        );

        // 查询输出数量
        let amounts = router
            .get_amounts_out(amount_in, path)
            .call()
            .await
            .map_err(|e| DeFiError::ContractError(e.to_string()))?;

        tracing::debug!(amounts_count = amounts.len(), "输出数量查询成功");

        Ok(amounts)
    }

    /// 模拟代币交换（使用 eth_call）
    ///
    /// # 参数
    ///
    /// * `router_address` - Uniswap V2 Router 地址
    /// * `amount_in` - 输入数量
    /// * `amount_out_min` - 最小输出数量
    /// * `path` - 交换路径
    /// * `to` - 接收地址
    /// * `deadline` - 截止时间
    /// * `from` - 发送者地址
    ///
    /// # 返回
    ///
    /// 返回模拟结果和预估 gas
    pub async fn simulate_swap(
        &self,
        router_address: &str,
        amount_in: U256,
        amount_out_min: U256,
        path: Vec<Address>,
        to: Address,
        deadline: U256,
        from: Address,
    ) -> Result<(bool, U256, Option<String>)> {
        tracing::debug!(
            router_address = %router_address,
            amount_in = %amount_in,
            amount_out_min = %amount_out_min,
            from = %from,
            to = %to,
            "模拟代币交换"
        );

        // 解析 Router 地址
        let router_address_parsed: Address = router_address
            .parse()
            .map_err(|_| DeFiError::InvalidAddress(router_address.to_string()))?;

        // 创建 Router 合约实例
        let router = super::contracts::uniswap::UniswapV2Router::new(
            router_address_parsed,
            self.provider.clone(),
        );

        // 构建交易调用
        let call = router
            .swap_exact_tokens_for_tokens(amount_in, amount_out_min, path, to, deadline)
            .from(from);

        // 尝试估算 gas
        match call.estimate_gas().await {
            Ok(gas) => {
                tracing::debug!(estimated_gas = %gas, "交换模拟成功");
                Ok((true, gas, None))
            }
            Err(e) => {
                let error_msg = e.to_string();
                tracing::warn!(error = %error_msg, "交换模拟失败");
                Ok((false, U256::zero(), Some(error_msg)))
            }
        }
    }

    /// 获取 ERC20 代币授权额度
    ///
    /// # 参数
    ///
    /// * `token_address` - 代币地址
    /// * `owner` - 所有者地址
    /// * `spender` - 支出者地址（通常是 Router 地址）
    pub async fn get_allowance(
        &self,
        token_address: &str,
        owner: Address,
        spender: Address,
    ) -> Result<U256> {
        tracing::debug!(
            token_address = %token_address,
            owner = %owner,
            spender = %spender,
            "查询代币授权额度"
        );

        // 解析代币地址
        let token_address_parsed: Address = token_address
            .parse()
            .map_err(|_| DeFiError::InvalidAddress(token_address.to_string()))?;

        // 创建 ERC20 合约实例
        let token = super::contracts::erc20::ERC20Contract::new(
            token_address_parsed,
            self.provider.clone(),
        );

        // 查询授权额度
        let allowance = token
            .allowance(owner, spender)
            .call()
            .await
            .map_err(|e| DeFiError::ContractError(e.to_string()))?;

        tracing::debug!(allowance = %allowance, "授权额度查询成功");

        Ok(allowance)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    // 注意：这些测试需要实际的 RPC 连接，在 CI 环境中可能会失败
    // 可以使用 mock 来替代实际的网络调用
    
    #[tokio::test]
    #[ignore] // 需要实际的 RPC 连接
    async fn test_create_client() {
        let client = EthereumClient::new(
            "https://eth-mainnet.g.alchemy.com/v2/demo",
            1
        ).await;
        
        assert!(client.is_ok());
    }
}

