# 测试指南

本文档介绍如何测试 MCP DeFi Agent。

## 📋 目录

1. [快速测试](#快速测试)
2. [使用 MCP Inspector](#使用-mcp-inspector)
3. [使用 Rust 测试客户端](#使用-rust-测试客户端)
4. [手动测试](#手动测试)
5. [在 Claude Desktop 中测试](#在-claude-desktop-中测试)

---

## 快速测试

### 1. 编译测试

确保代码能够编译：

```bash
cargo build
```

### 2. 运行测试

运行单元测试和集成测试：

```bash
cargo test
```

### 3. 运行服务器

直接运行服务器（会等待 stdio 输入）：

```bash
cargo run
```

服务器启动后会显示：
```
🚀 MCP DeFi Agent 启动中...
✅ 已注册工具: echo, ping
📡 MCP 服务器使用 stdio 传输，等待客户端连接...
```

按 `Ctrl+C` 停止服务器。

---

## 使用 MCP Inspector

MCP Inspector 是官方提供的可视化测试工具。

### 前置要求

- Node.js 18+ 和 npm/npx

### 方法 1: 使用脚本（推荐）

```bash
./scripts/test_mcp.sh
```

这个脚本会：
1. 检查环境
2. 编译项目
3. 启动 MCP Inspector
4. 在浏览器中打开测试界面

### 方法 2: 手动启动

```bash
npx @modelcontextprotocol/inspector cargo run --manifest-path $(pwd)/Cargo.toml
```

### 使用 Inspector

1. **查看工具列表**
   - 在左侧面板可以看到所有可用的工具
   - 应该能看到 `echo` 和 `ping` 两个工具

2. **测试 ping 工具**
   - 点击 `ping` 工具
   - 点击 "Call Tool" 按钮
   - 查看返回结果，应该包含：
     ```json
     {
       "status": "ok",
       "message": "MCP DeFi Agent 运行正常",
       "timestamp": "...",
       "rpc_url": "..."
     }
     ```

3. **测试 echo 工具**
   - 点击 `echo` 工具
   - 在参数输入框中输入：
     ```json
     {
       "message": "Hello MCP!"
     }
     ```
   - 点击 "Call Tool" 按钮
   - 查看返回结果，应该包含：
     ```json
     {
       "message": "收到消息: Hello MCP!",
       "timestamp": "...",
       "config_loaded": true
     }
     ```

---

## 使用 Rust 测试客户端

我们提供了一个 Rust 编写的测试客户端。

### 运行测试客户端

```bash
cargo run --example test_client
```

这个客户端会：
1. 启动 MCP 服务器
2. 连接到服务器
3. 列出所有可用工具
4. 测试 `ping` 工具
5. 测试 `echo` 工具
6. 关闭连接

### 预期输出

```
🚀 启动 MCP DeFi Agent 客户端...

✅ 连接到服务器:
   协议版本: V_2024_11_05
   服务器信息: ...

📋 列出所有可用工具...
   找到 2 个工具:
   - ping: 健康检查，返回服务器状态
   - echo: 回显消息，用于测试 MCP 服务器连接

🏓 测试 ping 工具...
   结果: ...

📢 测试 echo 工具...
   结果: ...

👋 关闭连接...
✅ 测试完成！
```

---

## 手动测试

如果你想手动测试 MCP 协议，可以使用 JSON-RPC 格式的消息。

### 1. 启动服务器

```bash
cargo run
```

### 2. 发送测试消息

服务器使用 stdio 传输，你可以通过标准输入发送 JSON-RPC 消息。

#### 初始化请求

```json
{
  "jsonrpc": "2.0",
  "id": 1,
  "method": "initialize",
  "params": {
    "protocolVersion": "2024-11-05",
    "capabilities": {},
    "clientInfo": {
      "name": "test-client",
      "version": "1.0.0"
    }
  }
}
```

#### 列出工具

```json
{
  "jsonrpc": "2.0",
  "id": 2,
  "method": "tools/list",
  "params": {}
}
```

#### 调用 ping 工具

```json
{
  "jsonrpc": "2.0",
  "id": 3,
  "method": "tools/call",
  "params": {
    "name": "ping",
    "arguments": {}
  }
}
```

#### 调用 echo 工具

```json
{
  "jsonrpc": "2.0",
  "id": 4,
  "method": "tools/call",
  "params": {
    "name": "echo",
    "arguments": {
      "message": "Hello!"
    }
  }
}
```

---

## 在 Claude Desktop 中测试

### 1. 配置 Claude Desktop

编辑配置文件：

**macOS**: `~/Library/Application Support/Claude/claude_desktop_config.json`

**Windows**: `%APPDATA%\Claude\claude_desktop_config.json`

添加以下配置：

```json
{
  "mcpServers": {
    "defi-agent": {
      "command": "cargo",
      "args": [
        "run",
        "--manifest-path",
        "/Users/guxc/GolandProjects/mcp-defi-agent/Cargo.toml"
      ],
      "env": {
        "RUST_LOG": "info"
      }
    }
  }
}
```

### 2. 重启 Claude Desktop

完全退出并重新启动 Claude Desktop。

### 3. 测试工具

在 Claude Desktop 中，你可以：

1. **查看可用工具**
   - 点击工具图标（🔧）
   - 应该能看到 `defi-agent` 服务器
   - 展开后可以看到 `echo` 和 `ping` 工具

2. **使用工具**
   - 在对话中说："请使用 ping 工具检查 DeFi Agent 的状态"
   - 或者："请使用 echo 工具发送消息 'Hello'"
   - Claude 会自动调用相应的工具并显示结果

---

## 故障排查

### 问题 1: 编译失败

**症状**: `cargo build` 失败

**解决方案**:
1. 确保 Rust 版本 >= 1.70: `rustc --version`
2. 更新 Rust: `rustup update`
3. 清理并重新编译: `cargo clean && cargo build`

### 问题 2: 环境变量错误

**症状**: 启动时报错 "ETH_RPC_URL 环境变量未设置"

**解决方案**:
1. 确保 `.env` 文件存在: `ls -la .env`
2. 如果不存在，复制模板: `cp .env.example .env`
3. 编辑 `.env` 文件，填入正确的配置

### 问题 3: MCP Inspector 无法启动

**症状**: `npx @modelcontextprotocol/inspector` 失败

**解决方案**:
1. 检查 Node.js 版本: `node --version` (需要 >= 18)
2. 更新 npm: `npm install -g npm@latest`
3. 清除 npx 缓存: `npx clear-npx-cache`

### 问题 4: Claude Desktop 无法连接

**症状**: Claude Desktop 中看不到工具

**解决方案**:
1. 检查配置文件路径是否正确
2. 确保 Cargo.toml 的绝对路径正确
3. 查看 Claude Desktop 的日志文件
4. 完全退出并重启 Claude Desktop

---

## 下一步

测试通过后，你可以：

1. 开始实现 DeFi 功能（`get_balance`, `get_token_price`, `swap_tokens`）
2. 添加更多测试用例
3. 编写文档和示例

---

## 参考资源

- [MCP 官方文档](https://modelcontextprotocol.io/)
- [rmcp Rust SDK](https://docs.rs/rmcp/)
- [MCP Inspector](https://github.com/modelcontextprotocol/inspector)
- [Claude Desktop 配置](https://docs.anthropic.com/claude/docs/mcp)

