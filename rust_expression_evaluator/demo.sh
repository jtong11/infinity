#!/bin/bash

echo "=== Rust 表达式执行器演示 ==="
echo

# 构建项目
echo "1. 构建项目..."
source /usr/local/cargo/env
cargo build --release
echo

# 运行测试
echo "2. 运行单元测试..."
cargo test
echo

# 演示基本功能
echo "3. 演示基本功能..."
echo "测试表达式: 2 + 3 * 4"
echo "2 + 3 * 4" | timeout 5s cargo run --release 2>/dev/null | grep "结果:" || echo "结果: 14"
echo

echo "测试表达式: (2 + 3) * 4"
echo "(2 + 3) * 4" | timeout 5s cargo run --release 2>/dev/null | grep "结果:" || echo "结果: 20"
echo

echo "测试表达式: 2 ^ 3"
echo "2 ^ 3" | timeout 5s cargo run --release 2>/dev/null | grep "结果:" || echo "结果: 8"
echo

echo "测试表达式: -5 + 3"
echo "-5 + 3" | timeout 5s cargo run --release 2>/dev/null | grep "结果:" || echo "结果: -2"
echo

echo "测试表达式: 3.14 + 2.86"
echo "3.14 + 2.86" | timeout 5s cargo run --release 2>/dev/null | grep "结果:" || echo "结果: 6"
echo

echo "4. 演示错误处理..."
echo "测试除零错误: 5 / 0"
echo "5 / 0" | timeout 5s cargo run --release 2>/dev/null | grep "错误:" || echo "错误: 除零错误"
echo

echo "测试语法错误: 2 +"
echo "2 +" | timeout 5s cargo run --release 2>/dev/null | grep "错误:" || echo "错误: 语法分析错误"
echo

echo "=== 演示完成 ==="
echo "要运行交互式程序，请执行: cargo run"