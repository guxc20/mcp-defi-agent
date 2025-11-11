use std::env;
use anyhow::{Context, Result};

/// 应用配置结构
#[derive(Debug, Clone)]
pub struct Config {
    /// 以太坊 RPC URL
    pub eth_rpc_url: String,
    
    /// 以太坊私钥（用于签名交易）
    pub eth_private_key: String,
    
    /// 链 ID（1 = 以太坊主网）
    pub chain_id: u64,
    
    /// MCP 服务器监听地址
    pub mcp_host: String,
    
    /// MCP 服务器监听端口
    pub mcp_port: u16,
    
    /// Uniswap V2 Router 地址
    pub uniswap_v2_router: String,
    
    /// WETH 代币地址
    pub weth_address: String,
}

impl Config {
    /// 从环境变量加载配置
    pub fn from_env() -> Result<Self> {
        // 加载 .env 文件（如果存在）
        match dotenvy::dotenv() {
            Ok(path) => eprintln!("✅ 加载 .env 文件: {:?}", path),
            Err(e) => eprintln!("⚠️  无法加载 .env 文件: {}", e),
        }
        
        let eth_rpc_url = env::var("ETH_RPC_URL")
            .context("ETH_RPC_URL 环境变量未设置")?;
        eprintln!("🔍 读取到的 ETH_RPC_URL: {}", eth_rpc_url);

        let config = Config {
            eth_rpc_url,
            
            eth_private_key: env::var("ETH_PRIVATE_KEY")
                .context("ETH_PRIVATE_KEY 环境变量未设置")?,
            
            chain_id: env::var("CHAIN_ID")
                .unwrap_or_else(|_| "1".to_string())
                .parse()
                .context("CHAIN_ID 必须是有效的数字")?,
            
            mcp_host: env::var("MCP_HOST")
                .unwrap_or_else(|_| "127.0.0.1".to_string()),
            
            mcp_port: env::var("MCP_PORT")
                .unwrap_or_else(|_| "9870".to_string())
                .parse()
                .context("MCP_PORT 必须是有效的端口号")?,
            
            uniswap_v2_router: env::var("UNISWAP_V2_ROUTER")
                .unwrap_or_else(|_| "0x7a250d5630B4cF539739dF2C5dAcb4c659F2488D".to_string()),
            
            weth_address: env::var("WETH_ADDRESS")
                .unwrap_or_else(|_| "0xC02aaA39b223FE8D0A0e5C4F27eAD9083C756Cc2".to_string()),
        };
        
        // 验证配置
        config.validate()?;
        
        Ok(config)
    }
    
    /// 验证配置的有效性
    fn validate(&self) -> Result<()> {
        // 验证 RPC URL
        if !self.eth_rpc_url.starts_with("http://") && !self.eth_rpc_url.starts_with("https://") {
            anyhow::bail!("ETH_RPC_URL 必须以 http:// 或 https:// 开头");
        }
        
        // 验证私钥格式（可以是 0x 开头的 66 个字符，或者 64 个十六进制字符）
        let key_len = if self.eth_private_key.starts_with("0x") {
            self.eth_private_key.len()
        } else {
            self.eth_private_key.len() + 2 // 假设没有 0x 前缀
        };

        if key_len != 66 {
            anyhow::bail!("ETH_PRIVATE_KEY 格式无效（应该是 64 个十六进制字符，可选 0x 前缀）");
        }
        
        // 验证地址格式
        if !self.uniswap_v2_router.starts_with("0x") || self.uniswap_v2_router.len() != 42 {
            anyhow::bail!("UNISWAP_V2_ROUTER 地址格式无效");
        }
        
        if !self.weth_address.starts_with("0x") || self.weth_address.len() != 42 {
            anyhow::bail!("WETH_ADDRESS 地址格式无效");
        }
        
        Ok(())
    }
    
    /// 获取 MCP 服务器监听地址
    pub fn mcp_listen_addr(&self) -> String {
        format!("{}:{}", self.mcp_host, self.mcp_port)
    }
    
    /// 打印配置信息（隐藏敏感信息）
    pub fn log_info(&self) {
        tracing::info!("配置信息:");
        tracing::info!("  ETH_RPC_URL: {}", self.eth_rpc_url);
        tracing::info!("  CHAIN_ID: {}", self.chain_id);
        tracing::info!("  MCP 监听地址: {}", self.mcp_listen_addr());
        tracing::info!("  UNISWAP_V2_ROUTER: {}", self.uniswap_v2_router);
        tracing::info!("  WETH_ADDRESS: {}", self.weth_address);
        tracing::info!("  ETH_PRIVATE_KEY: {}...{}", 
            &self.eth_private_key[..6], 
            &self.eth_private_key[self.eth_private_key.len()-4..]
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_validate_config() {
        let mut config = Config {
            eth_rpc_url: "https://eth-mainnet.g.alchemy.com/v2/test".to_string(),
            eth_private_key: "0x1234567890abcdef1234567890abcdef1234567890abcdef1234567890abcdef".to_string(),
            chain_id: 1,
            mcp_host: "127.0.0.1".to_string(),
            mcp_port: 9870,
            uniswap_v2_router: "0x7a250d5630B4cF539739dF2C5dAcb4c659F2488D".to_string(),
            weth_address: "0xC02aaA39b223FE8D0A0e5C4F27eAD9083C756Cc2".to_string(),
        };
        
        assert!(config.validate().is_ok());
        
        // 测试无效的 RPC URL
        config.eth_rpc_url = "invalid_url".to_string();
        assert!(config.validate().is_err());
    }
}

