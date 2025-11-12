use serde::{Deserialize, Serialize};
use schemars::JsonSchema;

/// swap_tokens 工具的输入参数
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct SwapTokensInput {
    /// 源代币地址或符号（要卖出的代币）
    /// 可以是以太坊地址（0x 开头）或代币符号（如 "UNI", "USDC", "WETH"）
    pub from_token: String,

    /// 目标代币地址或符号（要买入的代币）
    /// 可以是以太坊地址（0x 开头）或代币符号（如 "UNI", "USDC", "WETH"）
    pub to_token: String,

    /// 交换数量（支持小数）
    /// 例如：输入 "1" 表示 1 个代币，"0.5" 表示 0.5 个代币
    /// 注意：这是实际的代币数量，不是最小单位（wei）
    pub amount: String,

    /// 滑点容忍度（百分比，0-100）
    /// 例如：0.5 表示 0.5% 的滑点容忍度
    #[serde(default = "default_slippage")]
    pub slippage_tolerance: f64,
}

fn default_slippage() -> f64 {
    0.5 // 默认 0.5% 滑点
}

/// swap_tokens 工具的输出结果（简化版）
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct SwapTokensOutput {
    /// 交换摘要
    /// 例如："用 1 UNI 交换 0.000286 WETH"
    pub summary: String,

    /// 输入数量
    /// 例如："1 UNI"
    pub amount_in: String,

    /// 预估输出数量
    /// 例如："0.000286 WETH"
    pub amount_out: String,

    /// 最小输出数量（考虑滑点）
    /// 例如："0.000284 WETH"
    pub amount_out_min: String,

    /// 预估 gas 费用
    /// 例如："0.003 ETH" 或 "~0.003 ETH (估算)"
    pub estimated_gas: String,

    /// 价格查询是否成功
    pub success: bool,

    /// 错误信息（只在真正失败时显示）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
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
            summary: "用 1 USDC 交换 0.0005 WETH".to_string(),
            amount_in: "1 USDC".to_string(),
            amount_out: "0.0005 WETH".to_string(),
            amount_out_min: "0.0004975 WETH".to_string(),
            estimated_gas: "0.003 ETH".to_string(),
            success: true,
            error: None,
        };

        let json = serde_json::to_string(&output).unwrap();
        assert!(json.contains("summary"));
        assert!(json.contains("amount_in"));
        assert!(json.contains("amount_out"));
        assert!(json.contains("success"));
        assert!(!json.contains("error")); // Should be skipped when None
    }
}

