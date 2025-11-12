//! 代币价格查询工具
//!
//! 提供从 Uniswap V2 查询代币价格的功能

use ethers::prelude::*;
use serde::{Deserialize, Serialize};
use rmcp::schemars;
use rust_decimal::Decimal;
use std::str::FromStr;

/// get_token_price 工具的输入参数
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct GetTokenPriceInput {
    /// 代币合约地址或符号（必需）
    /// 可以是以太坊地址（0x 开头）或代币符号（如 "UNI", "USDC"）
    #[schemars(
        description = "要查询价格的代币合约地址（0x 开头）或代币符号（如 UNI, USDC, DAI）",
        example = "0x6B175474E89094C44Da98b954EedeAC495271d0F（DAI）"
    )]
    pub token_address: String,

    /// 基准代币地址或符号（可选，默认为 WETH）
    /// 可以是以太坊地址（0x 开头）、代币符号（如 "WETH", "USDC"）或 "USD"
    #[schemars(
        description = "用于定价的基准代币地址或符号（可选）。支持地址、符号（如 WETH, USDC）或 USD。默认使用 WETH"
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

    /// USD 价格（如果基准代币是 USDC/USDT/DAI 等稳定币）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price_usd: Option<String>,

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

    // 使用 rust_decimal 进行精确计算，避免浮点数精度问题
    let reserve_token_dec = match Decimal::from_str(&reserve_token.to_string()) {
        Ok(d) => d,
        Err(_) => return "0".to_string(),
    };

    let reserve_base_dec = match Decimal::from_str(&reserve_base.to_string()) {
        Ok(d) => d,
        Err(_) => return "0".to_string(),
    };

    if reserve_token_dec.is_zero() {
        return "0".to_string();
    }

    // 计算原始价格比率
    let price_ratio = reserve_base_dec / reserve_token_dec;

    // 调整小数位数
    let decimals_diff = decimals_token as i32 - decimals_base as i32;
    let adjustment = if decimals_diff >= 0 {
        Decimal::from(10_i64.pow(decimals_diff as u32))
    } else {
        Decimal::ONE / Decimal::from(10_i64.pow((-decimals_diff) as u32))
    };

    let price = price_ratio * adjustment;

    // 格式化输出，保留合理的小数位数
    // 使用 round_dp 来控制精度
    let price_abs = price.abs();
    if price_abs >= Decimal::ONE {
        format!("{:.6}", price.round_dp(6))
    } else if price_abs >= Decimal::new(1, 6) { // 0.000001
        format!("{:.8}", price.round_dp(8))
    } else {
        format!("{:.12}", price.round_dp(12))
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
        let price_dec = Decimal::from_str(&price).unwrap();
        let expected = Decimal::new(5, 4); // 0.0005
        let diff = (price_dec - expected).abs();
        assert!(diff < Decimal::new(1, 5), "价格应该接近 0.0005，实际: {}", price);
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
        let price_dec = Decimal::from_str(&price).unwrap();
        assert!(price_dec > Decimal::ZERO, "价格应该大于 0");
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
        let price_dec = Decimal::from_str(&price).unwrap();
        assert!(price_dec > Decimal::ZERO, "价格应该大于 0");
    }
}

