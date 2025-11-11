//! ERC20 代币合约接口
//! 
//! 提供与 ERC20 代币合约交互的功能

use ethers::prelude::*;
use std::sync::Arc;

// 使用 abigen! 宏生成 ERC20 合约绑定
// 这里只包含我们需要的标准 ERC20 方法
abigen!(
    ERC20Contract,
    r#"[
        function name() external view returns (string)
        function symbol() external view returns (string)
        function decimals() external view returns (uint8)
        function totalSupply() external view returns (uint256)
        function balanceOf(address account) external view returns (uint256)
        function transfer(address to, uint256 amount) external returns (bool)
        function allowance(address owner, address spender) external view returns (uint256)
        function approve(address spender, uint256 amount) external returns (bool)
        function transferFrom(address from, address to, uint256 amount) external returns (bool)
        event Transfer(address indexed from, address indexed to, uint256 value)
        event Approval(address indexed owner, address indexed spender, uint256 value)
    ]"#,
);

/// ERC20 代币合约包装器
pub struct ERC20 {
    contract: ERC20Contract<Provider<Http>>,
    address: Address,
}

impl ERC20 {
    /// 创建新的 ERC20 合约实例
    /// 
    /// # 参数
    /// 
    /// * `address` - 代币合约地址
    /// * `provider` - 以太坊 Provider
    pub fn new(address: Address, provider: Arc<Provider<Http>>) -> Self {
        let contract = ERC20Contract::new(address, provider);
        
        Self {
            contract,
            address,
        }
    }
    
    /// 获取代币名称
    pub async fn name(&self) -> Result<String, ContractError<Provider<Http>>> {
        self.contract.name().call().await
    }
    
    /// 获取代币符号
    pub async fn symbol(&self) -> Result<String, ContractError<Provider<Http>>> {
        self.contract.symbol().call().await
    }
    
    /// 获取代币小数位数
    pub async fn decimals(&self) -> Result<u8, ContractError<Provider<Http>>> {
        self.contract.decimals().call().await
    }
    
    /// 获取代币总供应量
    pub async fn total_supply(&self) -> Result<U256, ContractError<Provider<Http>>> {
        self.contract.total_supply().call().await
    }
    
    /// 获取账户余额
    /// 
    /// # 参数
    /// 
    /// * `account` - 账户地址
    pub async fn balance_of(&self, account: Address) -> Result<U256, ContractError<Provider<Http>>> {
        self.contract.balance_of(account).call().await
    }
    
    /// 获取授权额度
    /// 
    /// # 参数
    /// 
    /// * `owner` - 所有者地址
    /// * `spender` - 支出者地址
    pub async fn allowance(
        &self,
        owner: Address,
        spender: Address,
    ) -> Result<U256, ContractError<Provider<Http>>> {
        self.contract.allowance(owner, spender).call().await
    }
    
    /// 获取合约地址
    pub fn address(&self) -> Address {
        self.address
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_erc20_creation() {
        // 这个测试只是确保代码能编译
        // 实际的合约调用测试需要实际的 RPC 连接
    }
}

