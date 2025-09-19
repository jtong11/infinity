# Rust 表达式执行器

一个用Rust编写的数学表达式执行器，支持基本的算术运算、括号、幂运算和负数。

## 功能特性

- ✅ 基本算术运算：加法(+)、减法(-)、乘法(*)、除法(/)
- ✅ 幂运算：使用 `^` 符号
- ✅ 括号支持：改变运算优先级
- ✅ 负数支持：一元负号
- ✅ 小数支持：浮点数运算
- ✅ 错误处理：友好的错误信息
- ✅ 完整的测试覆盖

## 支持的运算符

| 运算符 | 描述 | 示例 |
|--------|------|------|
| `+` | 加法 | `2 + 3` |
| `-` | 减法 | `5 - 2` |
| `*` | 乘法 | `3 * 4` |
| `/` | 除法 | `10 / 2` |
| `^` | 幂运算 | `2 ^ 3` |
| `( )` | 括号 | `(2 + 3) * 4` |
| `+` | 正号 | `+5` |
| `-` | 负号 | `-5` |

## 安装和运行

### 前提条件

确保您的系统已安装Rust。如果没有安装，请访问 [rustup.rs](https://rustup.rs/) 进行安装。

### 构建项目

```bash
cargo build --release
```

### 运行示例程序

```bash
cargo run
```

这将启动一个交互式命令行程序，您可以输入数学表达式进行计算。

### 运行测试

```bash
cargo test
```

## 使用示例

### 基本运算

```rust
use expression_evaluator::ExpressionEvaluator;

let evaluator = ExpressionEvaluator::new();

// 基本算术
assert_eq!(evaluator.evaluate("2 + 3").unwrap(), 5.0);
assert_eq!(evaluator.evaluate("10 - 4").unwrap(), 6.0);
assert_eq!(evaluator.evaluate("3 * 4").unwrap(), 12.0);
assert_eq!(evaluator.evaluate("15 / 3").unwrap(), 5.0);
```

### 复杂表达式

```rust
// 运算符优先级
assert_eq!(evaluator.evaluate("2 + 3 * 4").unwrap(), 14.0);

// 括号改变优先级
assert_eq!(evaluator.evaluate("(2 + 3) * 4").unwrap(), 20.0);

// 幂运算
assert_eq!(evaluator.evaluate("2 ^ 3").unwrap(), 8.0);

// 负数
assert_eq!(evaluator.evaluate("-5 + 3").unwrap(), -2.0);
```

### 小数运算

```rust
assert_eq!(evaluator.evaluate("3.14 + 2.86").unwrap(), 6.0);
assert_eq!(evaluator.evaluate("10.5 / 2.5").unwrap(), 4.2);
```

## 错误处理

表达式执行器提供了友好的错误信息：

```rust
// 除零错误
match evaluator.evaluate("5 / 0") {
    Err(EvalError::DivisionByZero) => println!("除零错误"),
    _ => {}
}

// 语法错误
match evaluator.evaluate("2 +") {
    Err(EvalError::ParserError(msg)) => println!("语法错误: {}", msg),
    _ => {}
}

// 词法错误
match evaluator.evaluate("2 @ 3") {
    Err(EvalError::LexerError(msg)) => println!("词法错误: {}", msg),
    _ => {}
}
```

## 项目结构

```
src/
├── lib.rs          # 主库文件，提供公共API
├── main.rs         # 示例程序
├── lexer.rs        # 词法分析器
├── parser.rs       # 语法分析器
├── evaluator.rs    # 表达式求值器
└── error.rs        # 错误类型定义
```

## 技术实现

### 词法分析 (Lexer)

将输入字符串分解为词法单元（Token），包括：
- 数字字面量
- 运算符符号
- 括号

### 语法分析 (Parser)

使用递归下降解析器构建抽象语法树（AST），支持：
- 运算符优先级
- 左结合性
- 括号分组

### 表达式求值 (Evaluator)

遍历抽象语法树进行求值，包括：
- 基本运算
- 错误检查（如除零）
- 特殊值处理

## 许可证

MIT License