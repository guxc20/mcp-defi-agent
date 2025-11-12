//! 代币注册表
//! 
//! 提供常见代币符号到地址的映射

use std::collections::HashMap;
use once_cell::sync::Lazy;

/// 以太坊主网常见代币地址映射
static TOKEN_ADDRESSES: Lazy<HashMap<&'static str, &'static str>> = Lazy::new(|| {
    let mut m = HashMap::new();
    
    // Stablecoins
    m.insert("USDC", "0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48");
    m.insert("USDT", "0xdAC17F958D2ee523a2206206994597C13D831ec7");
    m.insert("DAI", "0x6B175474E89094C44Da98b954EedeAC495271d0F");
    m.insert("BUSD", "0x4Fabb145d64652a948d72533023f6E7A623C7C53");
    m.insert("FRAX", "0x853d955aCEf822Db058eb8505911ED77F175b99e");
    
    // Wrapped tokens
    m.insert("WETH", "0xC02aaA39b223FE8D0A0e5C4F27eAD9083C756Cc2");
    m.insert("WBTC", "0x2260FAC5E5542a773Aa44fBCfeDf7C193bc2C599");
    
    // DeFi tokens
    m.insert("UNI", "0x1f9840a85d5aF5bf1D1762F925BDADdC4201F984");
    m.insert("LINK", "0x514910771AF9Ca656af840dff83E8264EcF986CA");
    m.insert("AAVE", "0x7Fc66500c84A76Ad7e9c93437bFc5Ac33E2DDaE9");
    m.insert("COMP", "0xc00e94Cb662C3520282E6f5717214004A7f26888");
    m.insert("MKR", "0x9f8F72aA9304c8B593d555F12eF6589cC3A579A2");
    m.insert("SNX", "0xC011a73ee8576Fb46F5E1c5751cA3B9Fe0af2a6F");
    m.insert("CRV", "0xD533a949740bb3306d119CC777fa900bA034cd52");
    m.insert("SUSHI", "0x6B3595068778DD592e39A122f4f5a5cF09C90fE2");
    m.insert("YFI", "0x0bc529c00C6401aEF6D220BE8C6Ea1667F6Ad93e");
    
    // Layer 2 tokens
    m.insert("MATIC", "0x7D1AfA7B718fb893dB30A3aBc0Cfc608AaCfeBB0");
    m.insert("OP", "0x4200000000000000000000000000000000000042");
    m.insert("ARB", "0x912CE59144191C1204E64559FE8253a0e49E6548");
    
    // Other popular tokens
    m.insert("SHIB", "0x95aD61b0a150d79219dCF64E1E6Cc01f0B64C4cE");
    m.insert("APE", "0x4d224452801ACEd8B2F0aebE155379bb5D594381");
    m.insert("LDO", "0x5A98FcBEA516Cf06857215779Fd812CA3beF1B32");
    m.insert("GRT", "0xc944E90C64B2c07662A292be6244BDf05Cda44a7");
    m.insert("ENS", "0xC18360217D8F7Ab5e7c516566761Ea12Ce7F9D72");
    
    m
});

/// 根据符号获取代币地址
/// 
/// # 参数
/// 
/// * `symbol` - 代币符号（不区分大小写）
/// 
/// # 返回
/// 
/// 如果找到返回 Some(address)，否则返回 None
pub fn get_token_address(symbol: &str) -> Option<String> {
    let symbol_upper = symbol.to_uppercase();
    TOKEN_ADDRESSES.get(symbol_upper.as_str()).map(|s| s.to_string())
}

/// 检查字符串是否为有效的以太坊地址
/// 
/// # 参数
/// 
/// * `s` - 要检查的字符串
/// 
/// # 返回
/// 
/// 如果是有效地址返回 true，否则返回 false
pub fn is_valid_address(s: &str) -> bool {
    s.starts_with("0x") && s.len() == 42
}

/// 解析代币地址或符号
///
/// 如果输入是地址（0x 开头），直接返回
/// 如果输入是符号，查找对应的地址
/// 特殊处理：ETH 自动转换为 WETH
///
/// # 参数
///
/// * `input` - 地址或符号
///
/// # 返回
///
/// 返回解析后的地址，如果无法解析返回 None
pub fn resolve_token_address(input: &str) -> Option<String> {
    // 特殊处理：ETH 转换为 WETH
    let input_normalized = if input.to_uppercase() == "ETH" {
        "WETH"
    } else {
        input
    };

    if is_valid_address(input_normalized) {
        Some(input_normalized.to_string())
    } else {
        get_token_address(input_normalized)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_token_address() {
        // 测试大写
        assert_eq!(
            get_token_address("USDC"),
            Some("0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48".to_string())
        );
        
        // 测试小写
        assert_eq!(
            get_token_address("usdc"),
            Some("0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48".to_string())
        );
        
        // 测试不存在的符号
        assert_eq!(get_token_address("NOTEXIST"), None);
    }

    #[test]
    fn test_is_valid_address() {
        assert!(is_valid_address("0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48"));
        assert!(!is_valid_address("USDC"));
        assert!(!is_valid_address("0x123")); // 太短
        assert!(!is_valid_address("A0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48")); // 没有 0x
    }

    #[test]
    fn test_resolve_token_address() {
        // 测试地址输入
        let addr = "0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48";
        assert_eq!(resolve_token_address(addr), Some(addr.to_string()));
        
        // 测试符号输入
        assert_eq!(
            resolve_token_address("USDC"),
            Some("0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48".to_string())
        );
        
        // 测试不存在的符号
        assert_eq!(resolve_token_address("NOTEXIST"), None);
    }

    #[test]
    fn test_common_tokens() {
        // 测试一些常见代币
        assert!(get_token_address("WETH").is_some());
        assert!(get_token_address("USDC").is_some());
        assert!(get_token_address("USDT").is_some());
        assert!(get_token_address("DAI").is_some());
        assert!(get_token_address("UNI").is_some());
        assert!(get_token_address("LINK").is_some());
    }

    #[test]
    fn test_eth_to_weth_conversion() {
        // 测试 ETH 自动转换为 WETH
        let weth_addr = "0xC02aaA39b223FE8D0A0e5C4F27eAD9083C756Cc2";

        assert_eq!(resolve_token_address("ETH"), Some(weth_addr.to_string()));
        assert_eq!(resolve_token_address("eth"), Some(weth_addr.to_string()));
        assert_eq!(resolve_token_address("WETH"), Some(weth_addr.to_string()));
        assert_eq!(resolve_token_address("weth"), Some(weth_addr.to_string()));
    }
}

