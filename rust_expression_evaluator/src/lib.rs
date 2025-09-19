pub mod lexer;
pub mod parser;
pub mod evaluator;
pub mod error;

pub use error::EvalError;
pub use evaluator::Evaluator;

/// 表达式执行器的主要接口
pub struct ExpressionEvaluator {
    evaluator: Evaluator,
}

impl ExpressionEvaluator {
    /// 创建新的表达式执行器
    pub fn new() -> Self {
        Self {
            evaluator: Evaluator::new(),
        }
    }

    /// 计算表达式
    pub fn evaluate(&self, expression: &str) -> Result<f64, EvalError> {
        let tokens = lexer::tokenize(expression)?;
        let ast = parser::parse(tokens)?;
        self.evaluator.evaluate(&ast)
    }
}

impl Default for ExpressionEvaluator {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_arithmetic() {
        let evaluator = ExpressionEvaluator::new();
        
        assert_eq!(evaluator.evaluate("2 + 3").unwrap(), 5.0);
        assert_eq!(evaluator.evaluate("10 - 4").unwrap(), 6.0);
        assert_eq!(evaluator.evaluate("3 * 4").unwrap(), 12.0);
        assert_eq!(evaluator.evaluate("15 / 3").unwrap(), 5.0);
    }

    #[test]
    fn test_complex_expressions() {
        let evaluator = ExpressionEvaluator::new();
        
        assert_eq!(evaluator.evaluate("2 + 3 * 4").unwrap(), 14.0);
        assert_eq!(evaluator.evaluate("(2 + 3) * 4").unwrap(), 20.0);
        assert_eq!(evaluator.evaluate("2 * (3 + 4)").unwrap(), 14.0);
    }

    #[test]
    fn test_decimal_numbers() {
        let evaluator = ExpressionEvaluator::new();
        
        assert_eq!(evaluator.evaluate("3.14 + 2.86").unwrap(), 6.0);
        assert_eq!(evaluator.evaluate("10.5 / 2.5").unwrap(), 4.2);
    }
}