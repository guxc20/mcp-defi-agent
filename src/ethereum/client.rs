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
    
    /// 获取链 ID
    pub fn chain_id(&self) -> u64 {
        self.chain_id
    }
    
    /// 获取 Provider 引用
    pub fn provider(&self) -> &Provider<Http> {
        &self.provider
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

