#!/bin/bash

# MCP 服务器测试脚本
# 使用 MCP Inspector 测试服务器

set -e

echo "🧪 MCP DeFi Agent 测试脚本"
echo "=========================="
echo ""

# 检查是否安装了 Node.js
if ! command -v node &> /dev/null; then
    echo "❌ 错误: 未找到 Node.js"
    echo "   请先安装 Node.js: https://nodejs.org/"
    exit 1
fi

echo "✅ Node.js 版本: $(node --version)"
echo ""

# 检查是否安装了 npx
if ! command -v npx &> /dev/null; then
    echo "❌ 错误: 未找到 npx"
    echo "   npx 通常随 Node.js 一起安装"
    exit 1
fi

echo "✅ npx 可用"
echo ""

# 检查 .env 文件
if [ ! -f .env ]; then
    echo "⚠️  警告: 未找到 .env 文件"
    echo "   从 .env.example 复制一个："
    echo "   cp .env.example .env"
    echo ""
fi

# 编译项目
echo "🔨 编译项目..."
cargo build
echo "✅ 编译成功"
echo ""

# 启动 MCP Inspector
echo "🚀 启动 MCP Inspector..."
echo "   浏览器将打开一个测试界面"
echo "   你可以在界面中测试 echo 和 ping 工具"
echo ""
echo "   按 Ctrl+C 停止测试"
echo ""

# 获取当前目录的绝对路径
MANIFEST_PATH="$(pwd)/Cargo.toml"

# 启动 MCP Inspector
npx @modelcontextprotocol/inspector cargo run --manifest-path "$MANIFEST_PATH"

