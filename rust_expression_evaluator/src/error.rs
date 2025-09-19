use std::fmt;

/// 表达式求值错误类型
#[derive(Debug, Clone, PartialEq)]
pub enum EvalError {
    /// 词法分析错误
    LexerError(String),
    /// 语法分析错误
    ParserError(String),
    /// 运行时错误
    RuntimeError(String),
    /// 除零错误
    DivisionByZero,
    /// 无效的表达式
    InvalidExpression(String),
}

impl fmt::Display for EvalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EvalError::LexerError(msg) => write!(f, "词法分析错误: {}", msg),
            EvalError::ParserError(msg) => write!(f, "语法分析错误: {}", msg),
            EvalError::RuntimeError(msg) => write!(f, "运行时错误: {}", msg),
            EvalError::DivisionByZero => write!(f, "除零错误"),
            EvalError::InvalidExpression(msg) => write!(f, "无效表达式: {}", msg),
        }
    }
}

impl std::error::Error for EvalError {}