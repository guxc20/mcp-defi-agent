# MCP DeFi Agent

一个基于 Rust 的 Model Context Protocol (MCP) 服务器，用于以太坊 DeFi 操作。

## 功能特性

### 当前已实现

- ✅ MCP 服务器框架（使用 stdio 传输）
- ✅ 配置管理（环境变量）
- ✅ 结构化日志系统
- ✅ 错误处理机制
- ✅ 以太坊客户端集成（ethers-rs）
- ✅ DeFi 工具：
  - `get_balance` - 查询 ETH 和 ERC20 代币余额
  - `get_token_price` - 从 Uniswap V2 查询代币价格
  - `swap_tokens` - 模拟代币交换，返回预估输出和 gas 费用
- ✅ 测试工具：
  - `echo` - 回显消息，用于测试连接
  - `ping` - 健康检查，返回服务器状态

### 计划实现

- ⏳ 多 DEX 支持（Uniswap V3, SushiSwap 等）
- ⏳ 高级功能（流动性管理、收益农场等）
- ⏳ 实际执行交易（当前仅模拟）

## 快速开始

**🚀 5 分钟快速测试**: 查看 [QUICKSTART.md](QUICKSTART.md)

### 最简单的测试方法

```bash
# 1. 配置环境变量
cp .env.example .env
# 编辑 .env，至少设置 ETH_RPC_URL

# 2. 运行测试
python3 scripts/simple_test.py
```

如果看到 `✅ 所有测试完成！`，说明一切正常！

### 详细步骤

#### 前置要求

- Rust 1.70+ (推荐使用 rustup)
- 以太坊 RPC 节点访问（Infura, Alchemy 等）
- Python 3.7+ (用于测试脚本，可选)
- Node.js 18+ (用于 MCP Inspector，可选)

#### 安装

1. 克隆仓库：
```bash
git clone <repository-url>
cd mcp-defi-agent
```

2. 配置环境变量：
```bash
cp .env.example .env
# 编辑 .env 文件，填入你的配置
```

3. 编译项目：
```bash
cargo build
```

#### 运行

```bash
cargo run
```

服务器将使用 stdio 传输启动，等待 MCP 客户端连接。

### 测试

详细的测试指南请查看 [TESTING.md](TESTING.md)。

快速测试：

```bash
# 编译测试
cargo build

# 运行单元测试
cargo test

# 使用 MCP Inspector 测试（推荐）
./scripts/test_mcp.sh

# 或者使用 Rust 测试客户端
cargo run --example test_client
```

## 配置说明

在 `.env` 文件中配置以下环境变量：

| 变量名 | 说明 | 示例 |
|--------|------|------|
| `ETH_RPC_URL` | 以太坊 RPC 节点 URL | `https://eth-mainnet.g.alchemy.com/v2/your-api-key` |
| `ETH_PRIVATE_KEY` | 以太坊私钥（用于签名） | `0x...` |
| `CHAIN_ID` | 链 ID | `1` (主网), `5` (Goerli), `11155111` (Sepolia) |
| `MCP_HOST` | MCP 服务器主机 | `127.0.0.1` |
| `MCP_PORT` | MCP 服务器端口 | `3000` |
| `UNISWAP_V2_ROUTER` | Uniswap V2 路由器地址 | `0x7a250d5630B4cF539739dF2C5dAcb4c659F2488D` |
| `WETH_ADDRESS` | WETH 代币地址 | `0xC02aaA39b223FE8D0A0e5C4F27eAD9083C756Cc2` |

## 使用 MCP Inspector 测试

你可以使用 MCP Inspector 来测试服务器：

```bash
npx @modelcontextprotocol/inspector cargo run --manifest-path /path/to/mcp-defi-agent/Cargo.toml
```

## 在 Claude Desktop 中使用

在 Claude Desktop 的配置文件中添加：

**macOS**: `~/Library/Application Support/Claude/claude_desktop_config.json`

**Windows**: `%APPDATA%\Claude\claude_desktop_config.json`

```json
{
  "mcpServers": {
    "defi-agent": {
      "command": "cargo",
      "args": [
        "run",
        "--manifest-path",
        "/path/to/mcp-defi-agent/Cargo.toml"
      ]
    }
  }
}
```

## 项目结构

```
mcp-defi-agent/
├── src/
│   ├── main.rs           # MCP 服务器入口和工具定义
│   ├── config.rs         # 配置管理
│   ├── error.rs          # 错误类型定义
│   ├── tools/            # (计划) 工具实现
│   ├── ethereum/         # (计划) 以太坊客户端
│   └── types/            # (计划) 类型定义
├── tests/                # (计划) 测试
├── Cargo.toml            # 项目配置
├── .env.example          # 环境变量模板
└── README.md             # 本文件
```

## 技术栈

- **MCP SDK**: `rmcp` 0.8 - 官方 Rust MCP SDK
- **以太坊**: `ethers-rs` 2.0 - 以太坊交互库
- **异步运行时**: `tokio` - 异步 Rust 运行时
- **日志**: `tracing` + `tracing-subscriber` - 结构化日志
- **错误处理**: `thiserror` + `anyhow` - 错误处理
- **序列化**: `serde` + `serde_json` - JSON 序列化
- **配置**: `dotenvy` - 环境变量加载

## 开发路线图

### 阶段 1: 基础框架 ✅
- [x] MCP 服务器设置
- [x] 配置管理
- [x] 日志系统
- [x] 错误处理
- [x] 基础测试工具

### 阶段 2: 以太坊集成 ✅
- [x] 以太坊客户端封装
- [x] 钱包管理
- [x] ERC20 合约接口
- [x] 余额查询工具

### 阶段 3: 价格查询 ✅
- [x] Uniswap V2 池接口
- [x] 价格查询工具
- [x] 价格计算逻辑
- [ ] 多 DEX 支持

### 阶段 4: 交换功能 ✅
- [x] Uniswap 路由器接口
- [x] 交换模拟
- [x] 滑点保护
- [x] Gas 估算

### 阶段 5: 测试和文档 ✅
- [x] 单元测试
- [x] 集成测试
- [x] API 文档
- [x] 使用示例

## 许可证

MIT

## 贡献

欢迎提交 Issue 和 Pull Request！

## 安全提示

⚠️ **重要**: 
- 不要在生产环境中使用测试私钥
- 不要将 `.env` 文件提交到版本控制
- 确保 RPC URL 和私钥的安全性
- 交换操作仅为模拟，不会实际执行链上交易

