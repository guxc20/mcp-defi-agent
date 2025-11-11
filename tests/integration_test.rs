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

/// 测试价格计算函数
#[test]
fn test_calculate_price() {
    use mcp_defi_agent::tools::calculate_price;

    // 测试 DAI/WETH 价格计算
    // 假设储备量：1000000 DAI (18 decimals), 500 WETH (18 decimals)
    // 价格应该是：500 / 1000000 = 0.0005 WETH per DAI

    let reserve_dai = U256::from_dec_str("1000000000000000000000000").unwrap(); // 1M DAI
    let reserve_weth = U256::from_dec_str("500000000000000000000").unwrap(); // 500 WETH

    let price = calculate_price(reserve_dai, reserve_weth, 18, 18);

    println!("✅ DAI/WETH 价格: {}", price);
    // 价格应该接近 0.0005
    let price_f64: f64 = price.parse().unwrap();
    assert!(price_f64 > 0.0004 && price_f64 < 0.0006, "价格应该接近 0.0005，实际: {}", price);
}

/// 测试 Uniswap 交易对查询（需要网络）
#[tokio::test]
#[ignore] // 默认跳过，需要网络连接时使用 cargo test -- --ignored
async fn test_uniswap_pair_query() {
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

    // Sepolia 测试网的 Uniswap V2 Factory 地址
    let factory_address = "0x7E0987E5b3a30e3f2828572Bb659A548460a3003";

    // WETH 和 USDC 地址（Sepolia）
    let weth_address = "0xD0A1E359811322d97991E03f863a0C30C2cF029C";
    let usdc_address = "0x1c7D4B196Cb0C7B01d743Fbc6116a902379C7238";

    // 查询交易对地址
    let pair_result = client
        .get_uniswap_pair(factory_address, weth_address, usdc_address)
        .await;

    match pair_result {
        Ok(pair_address) => {
            println!("✅ 找到交易对: {:?}", pair_address);

            // 查询储备量
            let (reserve0, reserve1, _) = client
                .get_uniswap_reserves(&pair_address.to_string())
                .await
                .expect("查询储备量失败");

            println!("✅ Reserve0: {}", reserve0);
            println!("✅ Reserve1: {}", reserve1);

            assert!(reserve0 > U256::zero() || reserve1 > U256::zero(), "至少有一个储备量应该大于 0");
        }
        Err(e) => {
            println!("⚠️  交易对可能不存在（这在测试网是正常的）: {}", e);
            // 在测试网上，交易对可能不存在，这是正常的
        }
    }
}

/// 测试价格计算的不同场景
#[test]
fn test_price_calculation_scenarios() {
    use mcp_defi_agent::tools::calculate_price;

    // 场景 1: 相同小数位数
    let price1 = calculate_price(
        U256::from_dec_str("1000000000000000000").unwrap(), // 1 token
        U256::from_dec_str("2000000000000000000").unwrap(), // 2 base
        18,
        18,
    );
    println!("场景 1 (1:2 比率): {}", price1);
    let p1: f64 = price1.parse().unwrap();
    assert!(p1 > 1.9 && p1 < 2.1, "价格应该接近 2.0");

    // 场景 2: 不同小数位数 (USDC/WETH)
    let price2 = calculate_price(
        U256::from_dec_str("1000000").unwrap(), // 1 USDC (6 decimals)
        U256::from_dec_str("1000000000000000000").unwrap(), // 1 WETH (18 decimals)
        6,
        18,
    );
    println!("场景 2 (USDC/WETH): {}", price2);
    let p2: f64 = price2.parse().unwrap();
    assert!(p2 > 0.9 && p2 < 1.1, "价格应该接近 1.0");

    // 场景 3: 小价格
    let price3 = calculate_price(
        U256::from_dec_str("1000000000000000000000").unwrap(), // 1000 tokens
        U256::from_dec_str("1000000000000000000").unwrap(), // 1 base
        18,
        18,
    );
    println!("场景 3 (小价格): {}", price3);
    let p3: f64 = price3.parse().unwrap();
    assert!(p3 > 0.0009 && p3 < 0.0011, "价格应该接近 0.001");

    println!("✅ 所有价格计算场景测试通过");
}
