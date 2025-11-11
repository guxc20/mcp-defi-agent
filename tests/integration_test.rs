//! 集成测试
//!
//! 测试 MCP DeFi Agent 的所有功能
//!
//! 运行方式：
//! ```bash
//! cargo test
//! ```

use ethers::types::U256;

/// 测试余额格式化函数 - 基本功能
#[test]
fn test_format_balance_basic() {
    use mcp_defi_agent::tools::format_balance;

    // 测试 1 ETH
    let balance = U256::from_dec_str("1000000000000000000").unwrap();
    assert_eq!(format_balance(balance, 18), "1");

    // 测试 1.5 ETH
    let balance = U256::from_dec_str("1500000000000000000").unwrap();
    assert_eq!(format_balance(balance, 18), "1.5");

    // 测试 0 余额
    let balance = U256::zero();
    assert_eq!(format_balance(balance, 18), "0");

    // 测试 1 wei
    let balance = U256::from(1u64);
    assert_eq!(format_balance(balance, 18), "0.000000000000000001");

    println!("✅ 基本余额格式化测试通过");
}

/// 测试 USDC 格式化（6 位小数）
#[test]
fn test_format_balance_usdc() {
    use mcp_defi_agent::tools::format_balance;

    // 测试 1 USDC
    let balance = U256::from_dec_str("1000000").unwrap();
    assert_eq!(format_balance(balance, 6), "1");

    // 测试 1.5 USDC
    let balance = U256::from_dec_str("1500000").unwrap();
    assert_eq!(format_balance(balance, 6), "1.5");

    // 测试 1000 USDC
    let balance = U256::from_dec_str("1000000000").unwrap();
    assert_eq!(format_balance(balance, 6), "1000");

    println!("✅ USDC 格式化测试通过");
}

/// 测试大数值格式化
#[test]
fn test_format_large_balance() {
    use mcp_defi_agent::tools::format_balance;

    // 测试非常大的余额
    let balance = U256::from_dec_str("1234567890123456789012345678").unwrap();
    let formatted = format_balance(balance, 18);
    assert_eq!(formatted, "1234567890.123456789012345678");

    println!("✅ 大数值格式化测试通过");
}

/// 测试以太坊客户端连接（需要网络）
#[tokio::test]
#[ignore] // 默认跳过，需要网络连接时使用 cargo test -- --ignored
async fn test_ethereum_client_connection() {
    use mcp_defi_agent::ethereum::EthereumClient;

    // 从环境变量加载配置
    dotenvy::dotenv().ok();
    let rpc_url = std::env::var("ETH_RPC_URL").expect("ETH_RPC_URL 未设置");
    let chain_id: u64 = std::env::var("CHAIN_ID")
        .unwrap_or_else(|_| "11155111".to_string())
        .parse()
        .expect("CHAIN_ID 格式错误");

    // 创建客户端
    let client = EthereumClient::new(&rpc_url, chain_id)
        .await
        .expect("创建以太坊客户端失败");

    println!("✅ 成功连接到以太坊网络");

    // 测试查询 ETH 余额
    let test_address = "0xd8dA6BF26964aF9D7eEd9e03E53415D37aA96045"; // Vitalik
    let balance = client
        .get_eth_balance(test_address)
        .await
        .expect("查询 ETH 余额失败");

    println!("✅ 成功查询 ETH 余额: {} wei", balance);
    assert!(balance >= U256::zero(), "余额应该大于等于 0");
}

/// 测试 ERC20 代币查询（需要网络）
#[tokio::test]
#[ignore] // 默认跳过，需要网络连接时使用 cargo test -- --ignored
async fn test_erc20_token_query() {
    use mcp_defi_agent::ethereum::EthereumClient;

    // 从环境变量加载配置
    dotenvy::dotenv().ok();
    let rpc_url = std::env::var("ETH_RPC_URL").expect("ETH_RPC_URL 未设置");
    let chain_id: u64 = std::env::var("CHAIN_ID")
        .unwrap_or_else(|_| "11155111".to_string())
        .parse()
        .expect("CHAIN_ID 格式错误");

    // 创建客户端
    let client = EthereumClient::new(&rpc_url, chain_id)
        .await
        .expect("创建以太坊客户端失败");

    // Sepolia USDC 地址
    let usdc_address = "0x1c7D4B196Cb0C7B01d743Fbc6116a902379C7238";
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
    println!("✅ USDC balance: {} (raw)", balance);
    assert!(balance >= U256::zero(), "余额应该大于等于 0");
}

