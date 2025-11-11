//! 代币价格查询工具
//! 
//! 提供从 Uniswap V2 查询代币价格的功能

use ethers::prelude::*;
use serde::{Deserialize, Serialize};
use rmcp::schemars;

/// get_token_price 工具的输入参数
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct GetTokenPriceInput {
    /// 代币合约地址（必需）
    #[schemars(
        description = "要查询价格的代币合约地址（以太坊地址，0x 开头）",
        example = "0x6B175474E89094C44Da98b954EedeAC495271d0F"
    )]
    pub token_address: String,
    
    /// 基准代币地址（可选，默认为 WETH）
    #[schemars(
        description = "用于定价的基准代币地址（可选）。如果不提供，默认使用 WETH",
        example = "0xC02aaA39b223FE8D0A0e5C4F27eAD9083C756Cc2"
    )]
    pub base_token_address: Option<String>,
}

/// get_token_price 工具的输出结果
#[derive(Debug, Serialize, schemars::JsonSchema)]
pub struct GetTokenPriceOutput {
    /// 代币地址
    pub token_address: String,
    
    /// 代币符号
    pub token_symbol: String,
    
    /// 代币名称（可选）
    pub token_name: Option<String>,
    
    /// 基准代币地址
    pub base_token_address: String,
    
    /// 基准代币符号
    pub base_token_symbol: String,
    
    /// 价格（以基准代币计价）
    /// 例如：1 DAI = 0.0005 ETH
    pub price: String,
    
    /// 原始价格值（未格式化）
    pub price_raw: String,
    
    /// 交易对地址
    pub pair_address: String,
    
    /// Token0 地址
    pub token0: String,
    
    /// Token1 地址
    pub token1: String,
    
    /// Reserve0（原始值）
    pub reserve0: String,
    
    /// Reserve1（原始值）
    pub reserve1: String,
    
    /// 区块号
    pub block_number: u64,
    
    /// 时间戳
    pub timestamp: String,
}

/// 计算代币价格
/// 
/// 根据 Uniswap V2 储备量计算价格
/// 
/// # 参数
/// 
/// * `reserve_token` - 目标代币的储备量
/// * `reserve_base` - 基准代币的储备量
/// * `decimals_token` - 目标代币的小数位数
/// * `decimals_base` - 基准代币的小数位数
/// 
/// # 返回
/// 
/// 返回格式化的价格字符串
pub fn calculate_price(
    reserve_token: U256,
    reserve_base: U256,
    decimals_token: u8,
    decimals_base: u8,
) -> String {
    // 避免除以零
    if reserve_token.is_zero() {
        return "0".to_string();
    }

    // 计算价格：price = reserve_base / reserve_token
    // 需要考虑小数位数的差异
    
    // 将储备量转换为浮点数进行计算
    // 注意：这里使用字符串转换以保持精度
    let reserve_token_f64 = reserve_token.to_string().parse::<f64>().unwrap_or(0.0);
    let reserve_base_f64 = reserve_base.to_string().parse::<f64>().unwrap_or(0.0);
    
    if reserve_token_f64 == 0.0 {
        return "0".to_string();
    }
    
    // 计算原始价格比率
    let price_ratio = reserve_base_f64 / reserve_token_f64;
    
    // 调整小数位数
    let decimals_diff = decimals_token as i32 - decimals_base as i32;
    let adjustment = 10f64.powi(decimals_diff);
    let price = price_ratio * adjustment;
    
    // 格式化输出，保留合理的小数位数
    if price >= 1.0 {
        format!("{:.6}", price)
    } else if price >= 0.000001 {
        format!("{:.8}", price)
    } else {
        format!("{:.12}", price)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calculate_price() {
        // 测试 DAI/WETH 价格计算
        // 假设储备量：1000000 DAI (18 decimals), 500 WETH (18 decimals)
        // 价格应该是：500 / 1000000 = 0.0005 WETH per DAI
        
        let reserve_dai = U256::from_dec_str("1000000000000000000000000").unwrap(); // 1M DAI
        let reserve_weth = U256::from_dec_str("500000000000000000000").unwrap(); // 500 WETH
        
        let price = calculate_price(reserve_dai, reserve_weth, 18, 18);
        
        // 价格应该接近 0.0005
        let price_f64: f64 = price.parse().unwrap();
        assert!(price_f64 > 0.0004 && price_f64 < 0.0006, "价格应该接近 0.0005，实际: {}", price);
    }

    #[test]
    fn test_calculate_price_different_decimals() {
        // 测试不同小数位数的代币
        // USDC (6 decimals) / WETH (18 decimals)
        // 假设储备量：1000000 USDC, 500 WETH
        // 价格应该是：500 / 1000000 * 10^(6-18) = 500 / 1000000 * 10^-12
        
        let reserve_usdc = U256::from_dec_str("1000000000000").unwrap(); // 1M USDC (6 decimals)
        let reserve_weth = U256::from_dec_str("500000000000000000000").unwrap(); // 500 WETH (18 decimals)
        
        let price = calculate_price(reserve_usdc, reserve_weth, 6, 18);
        
        println!("USDC/WETH 价格: {}", price);
        // 价格应该是一个合理的值
        let price_f64: f64 = price.parse().unwrap();
        assert!(price_f64 > 0.0, "价格应该大于 0");
    }

    #[test]
    fn test_calculate_price_zero_reserve() {
        // 测试零储备量
        let reserve_token = U256::zero();
        let reserve_base = U256::from(1000u64);
        
        let price = calculate_price(reserve_token, reserve_base, 18, 18);
        assert_eq!(price, "0");
    }

    #[test]
    fn test_calculate_price_large_numbers() {
        // 测试大数值
        let reserve_token = U256::from_dec_str("1000000000000000000000000000").unwrap(); // 1B tokens
        let reserve_base = U256::from_dec_str("1000000000000000000000").unwrap(); // 1000 base tokens
        
        let price = calculate_price(reserve_token, reserve_base, 18, 18);
        
        println!("大数值价格: {}", price);
        let price_f64: f64 = price.parse().unwrap();
        assert!(price_f64 > 0.0, "价格应该大于 0");
    }
}

