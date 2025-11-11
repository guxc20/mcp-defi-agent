//! Uniswap V2 合约接口
//!
//! 提供与 Uniswap V2 协议交互的功能

use ethers::prelude::*;
use std::sync::Arc;

// Uniswap V2 Pair 合约接口
abigen!(
    UniswapV2Pair,
    r#"[
        function getReserves() external view returns (uint112 reserve0, uint112 reserve1, uint32 blockTimestampLast)
        function token0() external view returns (address)
        function token1() external view returns (address)
        function price0CumulativeLast() external view returns (uint256)
        function price1CumulativeLast() external view returns (uint256)
        function kLast() external view returns (uint256)
    ]"#
);

// Uniswap V2 Factory 合约接口
abigen!(
    UniswapV2Factory,
    r#"[
        function getPair(address tokenA, address tokenB) external view returns (address pair)
        function allPairs(uint256) external view returns (address pair)
        function allPairsLength() external view returns (uint256)
        function feeTo() external view returns (address)
        function feeToSetter() external view returns (address)
    ]"#
);

// Uniswap V2 Router 合约接口
abigen!(
    UniswapV2Router,
    r#"[
        function factory() external pure returns (address)
        function WETH() external pure returns (address)
        function getAmountsOut(uint256 amountIn, address[] memory path) external view returns (uint256[] memory amounts)
        function getAmountsIn(uint256 amountOut, address[] memory path) external view returns (uint256[] memory amounts)
        function quote(uint256 amountA, uint256 reserveA, uint256 reserveB) external pure returns (uint256 amountB)
        function swapExactTokensForTokens(uint256 amountIn, uint256 amountOutMin, address[] calldata path, address to, uint256 deadline) external returns (uint256[] memory amounts)
        function swapTokensForExactTokens(uint256 amountOut, uint256 amountInMax, address[] calldata path, address to, uint256 deadline) external returns (uint256[] memory amounts)
        function swapExactETHForTokens(uint256 amountOutMin, address[] calldata path, address to, uint256 deadline) external payable returns (uint256[] memory amounts)
        function swapTokensForExactETH(uint256 amountOut, uint256 amountInMax, address[] calldata path, address to, uint256 deadline) external returns (uint256[] memory amounts)
        function swapExactTokensForETH(uint256 amountIn, uint256 amountOutMin, address[] calldata path, address to, uint256 deadline) external returns (uint256[] memory amounts)
        function swapETHForExactTokens(uint256 amountOut, address[] calldata path, address to, uint256 deadline) external payable returns (uint256[] memory amounts)
    ]"#
);

/// Uniswap V2 Pair 包装器
pub struct UniswapPair {
    contract: UniswapV2Pair<Provider<Http>>,
    address: Address,
}

impl UniswapPair {
    /// 创建新的 Uniswap Pair 实例
    pub fn new(address: Address, provider: Arc<Provider<Http>>) -> Self {
        let contract = UniswapV2Pair::new(address, provider);
        Self { contract, address }
    }

    /// 获取储备量
    /// 
    /// 返回 (reserve0, reserve1, blockTimestampLast)
    pub async fn get_reserves(&self) -> Result<(U256, U256, u32), ContractError<Provider<Http>>> {
        let (reserve0, reserve1, timestamp) = self.contract.get_reserves().call().await?;
        Ok((U256::from(reserve0), U256::from(reserve1), timestamp))
    }

    /// 获取 token0 地址
    pub async fn token0(&self) -> Result<Address, ContractError<Provider<Http>>> {
        self.contract.token_0().call().await
    }

    /// 获取 token1 地址
    pub async fn token1(&self) -> Result<Address, ContractError<Provider<Http>>> {
        self.contract.token_1().call().await
    }

    /// 获取 Pair 地址
    pub fn address(&self) -> Address {
        self.address
    }
}

/// Uniswap V2 Factory 包装器
pub struct UniswapFactory {
    contract: UniswapV2Factory<Provider<Http>>,
    address: Address,
}

impl UniswapFactory {
    /// 创建新的 Uniswap Factory 实例
    pub fn new(address: Address, provider: Arc<Provider<Http>>) -> Self {
        let contract = UniswapV2Factory::new(address, provider);
        Self { contract, address }
    }

    /// 获取交易对地址
    pub async fn get_pair(
        &self,
        token_a: Address,
        token_b: Address,
    ) -> Result<Address, ContractError<Provider<Http>>> {
        self.contract.get_pair(token_a, token_b).call().await
    }

    /// 获取所有交易对数量
    pub async fn all_pairs_length(&self) -> Result<U256, ContractError<Provider<Http>>> {
        self.contract.all_pairs_length().call().await
    }
}

/// Uniswap V2 Router 包装器
pub struct UniswapRouter {
    contract: UniswapV2Router<Provider<Http>>,
    address: Address,
}

impl UniswapRouter {
    /// 创建新的 Uniswap Router 实例
    pub fn new(address: Address, provider: Arc<Provider<Http>>) -> Self {
        let contract = UniswapV2Router::new(address, provider);
        Self { contract, address }
    }

    /// 获取 Factory 地址
    pub async fn factory(&self) -> Result<Address, ContractError<Provider<Http>>> {
        self.contract.factory().call().await
    }

    /// 获取 WETH 地址
    pub async fn weth(&self) -> Result<Address, ContractError<Provider<Http>>> {
        self.contract.weth().call().await
    }

    /// 获取输出金额
    /// 
    /// 给定输入金额和路径，计算输出金额
    pub async fn get_amounts_out(
        &self,
        amount_in: U256,
        path: Vec<Address>,
    ) -> Result<Vec<U256>, ContractError<Provider<Http>>> {
        self.contract.get_amounts_out(amount_in, path).call().await
    }

    /// 获取输入金额
    /// 
    /// 给定输出金额和路径，计算所需输入金额
    pub async fn get_amounts_in(
        &self,
        amount_out: U256,
        path: Vec<Address>,
    ) -> Result<Vec<U256>, ContractError<Provider<Http>>> {
        self.contract.get_amounts_in(amount_out, path).call().await
    }

    /// 计算报价
    /// 
    /// 给定金额 A 和储备量，计算金额 B
    pub async fn quote(
        &self,
        amount_a: U256,
        reserve_a: U256,
        reserve_b: U256,
    ) -> Result<U256, ContractError<Provider<Http>>> {
        self.contract.quote(amount_a, reserve_a, reserve_b).call().await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_uniswap_pair_creation() {
        // 测试创建 Uniswap Pair 实例
        // 这只是一个编译测试，不实际调用合约
        let provider = Provider::<Http>::try_from("http://localhost:8545").unwrap();
        let provider = Arc::new(provider);
        let pair_address: Address = "0x0000000000000000000000000000000000000001"
            .parse()
            .unwrap();
        
        let _pair = UniswapPair::new(pair_address, provider);
        // 如果能编译通过，说明接口定义正确
    }

    #[test]
    fn test_uniswap_factory_creation() {
        let provider = Provider::<Http>::try_from("http://localhost:8545").unwrap();
        let provider = Arc::new(provider);
        let factory_address: Address = "0x0000000000000000000000000000000000000002"
            .parse()
            .unwrap();
        
        let _factory = UniswapFactory::new(factory_address, provider);
    }

    #[test]
    fn test_uniswap_router_creation() {
        let provider = Provider::<Http>::try_from("http://localhost:8545").unwrap();
        let provider = Arc::new(provider);
        let router_address: Address = "0x0000000000000000000000000000000000000003"
            .parse()
            .unwrap();
        
        let _router = UniswapRouter::new(router_address, provider);
    }
}

