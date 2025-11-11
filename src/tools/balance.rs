//! 余额查询工具
//! 
//! 提供查询 ETH 和 ERC20 代币余额的功能

use ethers::prelude::*;
use serde::{Deserialize, Serialize};
use rmcp::schemars;

/// get_balance 工具的输入参数
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct GetBalanceInput {
    /// 钱包地址（必需）
    #[schemars(
        description = "要查询余额的钱包地址（以太坊地址，0x 开头）",
        example = "0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb"
    )]
    pub address: String,
    
    /// 代币合约地址（可选，如果不提供则查询 ETH 余额）
    #[schemars(
        description = "ERC20 代币合约地址（可选）。如果不提供，则查询 ETH 余额",
        example = "0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48"
    )]
    pub token_address: Option<String>,
}

/// get_balance 工具的输出结果
#[derive(Debug, Serialize, schemars::JsonSchema)]
pub struct GetBalanceOutput {
    /// 钱包地址
    pub address: String,
    
    /// 余额（格式化后的，带小数点）
    pub balance: String,
    
    /// 原始余额（最小单位，如 wei）
    pub balance_raw: String,
    
    /// 代币符号（如 "ETH", "USDC" 等）
    pub symbol: String,
    
    /// 小数位数
    pub decimals: u8,
    
    /// 代币名称（可选）
    pub name: Option<String>,
    
    /// 代币合约地址（如果是 ERC20 代币）
    pub token_address: Option<String>,
    
    /// 查询时的区块号
    pub block_number: u64,
}

/// 格式化余额
/// 
/// 将原始余额（wei 或最小单位）转换为人类可读的格式
/// 
/// # 参数
/// 
/// * `balance` - 原始余额
/// * `decimals` - 小数位数
/// 
/// # 返回
/// 
/// 格式化后的余额字符串
pub fn format_balance(balance: U256, decimals: u8) -> String {
    // 将 U256 转换为字符串
    let balance_str = balance.to_string();
    
    // 如果余额为 0，直接返回
    if balance.is_zero() {
        return "0".to_string();
    }
    
    // 计算小数点位置
    let decimals = decimals as usize;
    
    // 如果余额字符串长度小于等于小数位数，需要在前面补 0
    if balance_str.len() <= decimals {
        // 需要补的零的数量 = decimals - balance_str.len()
        let zeros = "0".repeat(decimals - balance_str.len());
        let formatted = format!("0.{}{}", zeros, balance_str);
        // 移除尾部的 0
        return formatted.trim_end_matches('0').trim_end_matches('.').to_string();
    }
    
    // 分割整数部分和小数部分
    let (integer_part, decimal_part) = balance_str.split_at(balance_str.len() - decimals);
    
    // 移除小数部分尾部的 0
    let decimal_part = decimal_part.trim_end_matches('0');
    
    // 组合结果
    if decimal_part.is_empty() {
        integer_part.to_string()
    } else {
        format!("{}.{}", integer_part, decimal_part)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_format_balance() {
        // 测试 ETH 余额（18 位小数）
        let balance = U256::from_dec_str("1000000000000000000").unwrap(); // 1 ETH
        assert_eq!(format_balance(balance, 18), "1");
        
        let balance = U256::from_dec_str("1500000000000000000").unwrap(); // 1.5 ETH
        assert_eq!(format_balance(balance, 18), "1.5");
        
        let balance = U256::from_dec_str("123456789012345678").unwrap(); // 0.123456789012345678 ETH
        assert_eq!(format_balance(balance, 18), "0.123456789012345678");
        
        // 测试 USDC 余额（6 位小数）
        let balance = U256::from_dec_str("1000000").unwrap(); // 1 USDC
        assert_eq!(format_balance(balance, 6), "1");
        
        let balance = U256::from_dec_str("1500000").unwrap(); // 1.5 USDC
        assert_eq!(format_balance(balance, 6), "1.5");
        
        let balance = U256::from_dec_str("123456").unwrap(); // 0.123456 USDC
        assert_eq!(format_balance(balance, 6), "0.123456");
        
        // 测试 0 余额
        let balance = U256::zero();
        assert_eq!(format_balance(balance, 18), "0");
        
        // 测试小余额
        let balance = U256::from(1u64); // 1 wei
        assert_eq!(format_balance(balance, 18), "0.000000000000000001");
    }
}

