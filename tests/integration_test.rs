//! 集成测试
//!
//! 测试 MCP DeFi Agent 的三个核心工具：
//! - get_balance: 查询 ETH 和 ERC20 代币余额
//! - get_token_price: 查询代币价格
//! - swap_tokens: 模拟 Uniswap V2 代币交换
//!
//! 运行方式：
//! ```bash
//! # 运行所有测试（跳过需要网络的测试）
//! cargo test
//!
//! # 运行包括网络测试
//! cargo test -- --ignored
//! ```

use ethers::types::U256;

/// 测试 get_balance 工具 - ETH 余额查询（需要网络）
#[tokio::test]
#[ignore] // 默认跳过，需要网络连接时使用 cargo test -- --ignored
async fn test_get_balance_eth() {
    use mcp_defi_agent::ethereum::EthereumClient;

    // 从环境变量加载配置
    dotenvy::dotenv().ok();
    let rpc_url = std::env::var("ETH_RPC_URL").expect("ETH_RPC_URL 未设置");
    let chain_id: u64 = std::env::var("CHAIN_ID")
        .unwrap_or_else(|_| "1".to_string())
        .parse()
        .expect("CHAIN_ID 格式错误");

    // 创建客户端
    let client = EthereumClient::new(&rpc_url, chain_id)
        .await
        .expect("创建以太坊客户端失败");

    // 测试查询 Vitalik 的 ETH 余额
    let test_address = "0xd8dA6BF26964aF9D7eEd9e03E53415D37aA96045";
    let balance = client
        .get_eth_balance(test_address)
        .await
        .expect("查询 ETH 余额失败");

    println!("✅ get_balance (ETH): {} wei", balance);
    assert!(balance >= U256::zero(), "余额应该大于等于 0");
}

/// 测试 get_balance 工具 - ERC20 代币余额查询（需要网络）
#[tokio::test]
#[ignore] // 默认跳过，需要网络连接时使用 cargo test -- --ignored
async fn test_get_balance_erc20() {
    use mcp_defi_agent::ethereum::EthereumClient;

    // 从环境变量加载配置
    dotenvy::dotenv().ok();
    let rpc_url = std::env::var("ETH_RPC_URL").expect("ETH_RPC_URL 未设置");
    let chain_id: u64 = std::env::var("CHAIN_ID")
        .unwrap_or_else(|_| "1".to_string())
        .parse()
        .expect("CHAIN_ID 格式错误");

    // 创建客户端
    let client = EthereumClient::new(&rpc_url, chain_id)
        .await
        .expect("创建以太坊客户端失败");

    // 主网 USDC 地址
    let usdc_address = "0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48";
    let test_wallet = "0xd8dA6BF26964aF9D7eEd9e03E53415D37aA96045";

    // 查询代币信息
    let decimals = client
        .get_token_decimals(usdc_address)
        .await
        .expect("查询 decimals 失败");
    println!("✅ USDC decimals: {}", decimals);
    assert_eq!(decimals, 6, "USDC decimals 应该是 6");

    let symbol = client
        .get_token_symbol(usdc_address)
        .await
        .expect("查询 symbol 失败");
    println!("✅ USDC symbol: {}", symbol);
    assert_eq!(symbol, "USDC", "symbol 应该是 USDC");

    let balance = client
        .get_token_balance(usdc_address, test_wallet)
        .await
        .expect("查询余额失败");
    println!("✅ get_balance (USDC): {} (raw)", balance);
    assert!(balance >= U256::zero(), "余额应该大于等于 0");
}

/// 测试 get_token_price 工具 - 查询 Uniswap V2 价格（需要网络）
#[tokio::test]
#[ignore] // 默认跳过，需要网络连接时使用 cargo test -- --ignored
async fn test_get_token_price() {
    use mcp_defi_agent::ethereum::EthereumClient;

    // 从环境变量加载配置
    dotenvy::dotenv().ok();
    let rpc_url = std::env::var("ETH_RPC_URL").expect("ETH_RPC_URL 未设置");
    let chain_id: u64 = std::env::var("CHAIN_ID")
        .unwrap_or_else(|_| "1".to_string())
        .parse()
        .expect("CHAIN_ID 格式错误");

    // 创建客户端
    let client = EthereumClient::new(&rpc_url, chain_id)
        .await
        .expect("创建以太坊客户端失败");

    // 主网 Uniswap V2 Factory 地址
    let factory_address = "0x5C69bEe701ef814a2B6a3EDD4B1652CB9cc5aA6f";

    // UNI 和 WETH 地址（主网）
    let uni_address = "0x1f9840a85d5aF5bf1D1762F925BDADdC4201F984";
    let weth_address = "0xC02aaA39b223FE8D0A0e5C4F27eAD9083C756Cc2";

    // 查询交易对地址
    let pair_address = client
        .get_uniswap_pair(factory_address, uni_address, weth_address)
        .await
        .expect("查询交易对失败");

    println!("✅ 找到 UNI/WETH 交易对: {:?}", pair_address);

    // 查询储备量（需要完整的地址字符串，带 0x 前缀）
    let pair_address_str = format!("{:?}", pair_address);
    let (reserve0, reserve1, _) = client
        .get_uniswap_reserves(&pair_address_str)
        .await
        .expect("查询储备量失败");

    println!("✅ get_token_price - Reserve0: {}", reserve0);
    println!("✅ get_token_price - Reserve1: {}", reserve1);

    assert!(reserve0 > U256::zero() && reserve1 > U256::zero(), "储备量应该大于 0");
}

/// 测试 swap_tokens 工具 - 模拟代币交换（需要网络）
#[tokio::test]
#[ignore] // 默认跳过，需要网络连接时使用 cargo test -- --ignored
async fn test_swap_tokens() {
    use mcp_defi_agent::ethereum::EthereumClient;

    // 从环境变量加载配置
    dotenvy::dotenv().ok();
    let rpc_url = std::env::var("ETH_RPC_URL").expect("ETH_RPC_URL 未设置");
    let chain_id: u64 = std::env::var("CHAIN_ID")
        .unwrap_or_else(|_| "1".to_string())
        .parse()
        .expect("CHAIN_ID 格式错误");

    // 创建客户端
    let client = EthereumClient::new(&rpc_url, chain_id)
        .await
        .expect("创建以太坊客户端失败");

    // 主网 Uniswap V2 Router 地址
    let router_address = "0x7a250d5630B4cF539739dF2C5dAcb4c659F2488D";

    // UNI 和 WETH 地址（主网）
    let uni_address: ethers::types::Address = "0x1f9840a85d5aF5bf1D1762F925BDADdC4201F984".parse().unwrap();
    let weth_address: ethers::types::Address = "0xC02aaA39b223FE8D0A0e5C4F27eAD9083C756Cc2".parse().unwrap();

    // 构建交易路径
    let path = vec![uni_address, weth_address];

    // 1 UNI (18 decimals)
    let amount_in = U256::from_dec_str("1000000000000000000").unwrap();

    // 查询预期输出
    let amounts_out = client
        .get_amounts_out(router_address, amount_in, path)
        .await
        .expect("查询输出数量失败");

    println!("✅ swap_tokens - 输入: 1 UNI");
    println!("✅ swap_tokens - 预期输出: {} WETH (raw)", amounts_out[1]);

    assert!(amounts_out[1] > U256::zero(), "输出数量应该大于 0");
    assert_eq!(amounts_out.len(), 2, "路径长度应该是 2");
}

/// 测试基本功能 - 确保编译通过
#[test]
fn test_basic_functionality() {
    use mcp_defi_agent::tools::format_balance;

    // 测试余额格式化
    let balance = U256::from_dec_str("1000000000000000000").unwrap();
    assert_eq!(format_balance(balance, 18), "1");

    println!("✅ 基本功能测试通过");
}
