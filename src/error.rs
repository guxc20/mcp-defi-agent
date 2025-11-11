use thiserror::Error;

/// DeFi Agent 错误类型
#[derive(Error, Debug)]
pub enum DeFiError {
    /// 配置错误
    #[error("配置错误: {0}")]
    ConfigError(String),
    
    /// RPC 错误
    #[error("RPC 错误: {0}")]
    RpcError(String),
    
    /// 无效地址
    #[error("无效地址: {0}")]
    InvalidAddress(String),
    
    /// 无效金额
    #[error("无效金额: {0}")]
    InvalidAmount(String),
    
    /// 合约调用错误
    #[error("合约调用错误: {0}")]
    ContractError(String),
    
    /// 流动性不足
    #[error("流动性不足")]
    InsufficientLiquidity,
    
    /// 滑点过高
    #[error("滑点过高: {0}%")]
    SlippageTooHigh(String),
    
    /// 余额不足
    #[error("余额不足: 需要 {required}, 实际 {actual}")]
    InsufficientBalance {
        required: String,
        actual: String,
    },
    
    /// 代币未找到
    #[error("代币未找到: {0}")]
    TokenNotFound(String),
    
    /// 解析错误
    #[error("解析错误: {0}")]
    ParseError(String),
    
    /// 网络错误
    #[error("网络错误: {0}")]
    NetworkError(String),
    
    /// 签名错误
    #[error("签名错误: {0}")]
    SignatureError(String),
    
    /// 通用错误
    #[error("错误: {0}")]
    Other(String),
}

/// 将 ethers 错误转换为 DeFiError
impl From<ethers::providers::ProviderError> for DeFiError {
    fn from(err: ethers::providers::ProviderError) -> Self {
        DeFiError::RpcError(err.to_string())
    }
}

/// 将 ethers 合约错误转换为 DeFiError
impl<M> From<ethers::contract::ContractError<M>> for DeFiError 
where
    M: ethers::providers::Middleware,
{
    fn from(err: ethers::contract::ContractError<M>) -> Self {
        DeFiError::ContractError(err.to_string())
    }
}

/// 将 anyhow 错误转换为 DeFiError
impl From<anyhow::Error> for DeFiError {
    fn from(err: anyhow::Error) -> Self {
        DeFiError::Other(err.to_string())
    }
}

/// 将 serde_json 错误转换为 DeFiError
impl From<serde_json::Error> for DeFiError {
    fn from(err: serde_json::Error) -> Self {
        DeFiError::ParseError(err.to_string())
    }
}

/// Result 类型别名
pub type Result<T> = std::result::Result<T, DeFiError>;

