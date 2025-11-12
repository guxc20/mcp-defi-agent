use serde::{Deserialize, Serialize};
use schemars::JsonSchema;

/// swap_tokens 工具的输入参数
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct SwapTokensInput {
    /// 源代币地址（要卖出的代币）
    pub from_token: String,
    
    /// 目标代币地址（要买入的代币）
    pub to_token: String,
    
    /// 交换数量（源代币的数量，以最小单位计）
    /// 例如：对于 USDC (6 decimals)，1 USDC = 1000000
    pub amount: String,
    
    /// 滑点容忍度（百分比，0-100）
    /// 例如：0.5 表示 0.5% 的滑点容忍度
    #[serde(default = "default_slippage")]
    pub slippage_tolerance: f64,
}

fn default_slippage() -> f64 {
    0.5 // 默认 0.5% 滑点
}

/// swap_tokens 工具的输出结果
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct SwapTokensOutput {
    /// 源代币地址
    pub from_token: String,
    
    /// 源代币符号
    pub from_token_symbol: String,
    
    /// 源代币名称
    pub from_token_name: String,
    
    /// 目标代币地址
    pub to_token: String,
    
    /// 目标代币符号
    pub to_token_symbol: String,
    
    /// 目标代币名称
    pub to_token_name: String,
    
    /// 输入数量（源代币）
    pub amount_in: String,
    
    /// 输入数量（格式化后，带小数点）
    pub amount_in_formatted: String,
    
    /// 预估输出数量（目标代币，最小单位）
    pub amount_out: String,
    
    /// 预估输出数量（格式化后，带小数点）
    pub amount_out_formatted: String,
    
    /// 最小输出数量（考虑滑点后）
    pub amount_out_min: String,
    
    /// 最小输出数量（格式化后）
    pub amount_out_min_formatted: String,
    
    /// 交易路径（代币地址数组）
    pub path: Vec<String>,
    
    /// 价格影响（百分比）
    pub price_impact: String,
    
    /// 预估 gas 费用（wei）
    pub estimated_gas: String,
    
    /// 预估 gas 费用（ETH）
    pub estimated_gas_eth: String,
    
    /// 预估 gas 费用（USD，如果可用）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub estimated_gas_usd: Option<String>,
    
    /// 滑点容忍度
    pub slippage_tolerance: String,
    
    /// 交易模拟是否成功
    pub simulation_success: bool,
    
    /// 模拟失败原因（如果失败）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub simulation_error: Option<String>,
    
    /// 区块号
    pub block_number: u64,
    
    /// 时间戳
    pub timestamp: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_swap_tokens_input_default_slippage() {
        let input = SwapTokensInput {
            from_token: "0x1234".to_string(),
            to_token: "0x5678".to_string(),
            amount: "1000000".to_string(),
            slippage_tolerance: default_slippage(),
        };
        
        assert_eq!(input.slippage_tolerance, 0.5);
    }

    #[test]
    fn test_swap_tokens_input_custom_slippage() {
        let input = SwapTokensInput {
            from_token: "0x1234".to_string(),
            to_token: "0x5678".to_string(),
            amount: "1000000".to_string(),
            slippage_tolerance: 1.0,
        };
        
        assert_eq!(input.slippage_tolerance, 1.0);
    }

    #[test]
    fn test_swap_tokens_input_serialization() {
        let input = SwapTokensInput {
            from_token: "0x1234".to_string(),
            to_token: "0x5678".to_string(),
            amount: "1000000".to_string(),
            slippage_tolerance: 0.5,
        };
        
        let json = serde_json::to_string(&input).unwrap();
        assert!(json.contains("from_token"));
        assert!(json.contains("to_token"));
        assert!(json.contains("amount"));
        assert!(json.contains("slippage_tolerance"));
    }

    #[test]
    fn test_swap_tokens_output_serialization() {
        let output = SwapTokensOutput {
            from_token: "0x1234".to_string(),
            from_token_symbol: "USDC".to_string(),
            from_token_name: "USD Coin".to_string(),
            to_token: "0x5678".to_string(),
            to_token_symbol: "WETH".to_string(),
            to_token_name: "Wrapped Ether".to_string(),
            amount_in: "1000000".to_string(),
            amount_in_formatted: "1.0".to_string(),
            amount_out: "500000000000000".to_string(),
            amount_out_formatted: "0.0005".to_string(),
            amount_out_min: "497500000000000".to_string(),
            amount_out_min_formatted: "0.0004975".to_string(),
            path: vec!["0x1234".to_string(), "0x5678".to_string()],
            price_impact: "0.1".to_string(),
            estimated_gas: "150000".to_string(),
            estimated_gas_eth: "0.003".to_string(),
            estimated_gas_usd: Some("10.5".to_string()),
            slippage_tolerance: "0.5".to_string(),
            simulation_success: true,
            simulation_error: None,
            block_number: 12345678,
            timestamp: "2025-11-11T00:00:00Z".to_string(),
        };
        
        let json = serde_json::to_string(&output).unwrap();
        assert!(json.contains("from_token"));
        assert!(json.contains("simulation_success"));
        assert!(!json.contains("simulation_error")); // Should be skipped when None
    }
}

