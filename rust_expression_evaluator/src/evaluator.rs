use crate::error::EvalError;
use crate::parser::{AstNode, BinaryOperator, UnaryOperator};

/// 表达式求值器
pub struct Evaluator;

impl Evaluator {
    pub fn new() -> Self {
        Self
    }

    /// 计算抽象语法树
    pub fn evaluate(&self, ast: &AstNode) -> Result<f64, EvalError> {
        match ast {
            AstNode::Number(n) => Ok(*n),
            AstNode::BinaryOp { left, operator, right } => {
                let left_val = self.evaluate(left)?;
                let right_val = self.evaluate(right)?;
                
                match operator {
                    BinaryOperator::Add => Ok(left_val + right_val),
                    BinaryOperator::Subtract => Ok(left_val - right_val),
                    BinaryOperator::Multiply => Ok(left_val * right_val),
                    BinaryOperator::Divide => {
                        if right_val == 0.0 {
                            Err(EvalError::DivisionByZero)
                        } else {
                            Ok(left_val / right_val)
                        }
                    }
                    BinaryOperator::Power => {
                        // 处理特殊情况
                        if left_val == 0.0 && right_val < 0.0 {
                            Err(EvalError::RuntimeError("0的负次幂未定义".to_string()))
                        } else {
                            Ok(left_val.powf(right_val))
                        }
                    }
                }
            }
            AstNode::UnaryOp { operator, operand } => {
                let operand_val = self.evaluate(operand)?;
                
                match operator {
                    UnaryOperator::Plus => Ok(operand_val),
                    UnaryOperator::Minus => Ok(-operand_val),
                }
            }
        }
    }
}

impl Default for Evaluator {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::tokenize;
    use crate::parser::parse;

    #[test]
    fn test_evaluate_number() {
        let evaluator = Evaluator::new();
        let ast = AstNode::Number(42.0);
        assert_eq!(evaluator.evaluate(&ast).unwrap(), 42.0);
    }

    #[test]
    fn test_evaluate_binary_operations() {
        let evaluator = Evaluator::new();
        
        // 测试加法
        let ast = AstNode::BinaryOp {
            left: Box::new(AstNode::Number(2.0)),
            operator: BinaryOperator::Add,
            right: Box::new(AstNode::Number(3.0)),
        };
        assert_eq!(evaluator.evaluate(&ast).unwrap(), 5.0);

        // 测试减法
        let ast = AstNode::BinaryOp {
            left: Box::new(AstNode::Number(10.0)),
            operator: BinaryOperator::Subtract,
            right: Box::new(AstNode::Number(4.0)),
        };
        assert_eq!(evaluator.evaluate(&ast).unwrap(), 6.0);

        // 测试乘法
        let ast = AstNode::BinaryOp {
            left: Box::new(AstNode::Number(3.0)),
            operator: BinaryOperator::Multiply,
            right: Box::new(AstNode::Number(4.0)),
        };
        assert_eq!(evaluator.evaluate(&ast).unwrap(), 12.0);

        // 测试除法
        let ast = AstNode::BinaryOp {
            left: Box::new(AstNode::Number(15.0)),
            operator: BinaryOperator::Divide,
            right: Box::new(AstNode::Number(3.0)),
        };
        assert_eq!(evaluator.evaluate(&ast).unwrap(), 5.0);
    }

    #[test]
    fn test_evaluate_unary_operations() {
        let evaluator = Evaluator::new();
        
        // 测试正号
        let ast = AstNode::UnaryOp {
            operator: UnaryOperator::Plus,
            operand: Box::new(AstNode::Number(5.0)),
        };
        assert_eq!(evaluator.evaluate(&ast).unwrap(), 5.0);

        // 测试负号
        let ast = AstNode::UnaryOp {
            operator: UnaryOperator::Minus,
            operand: Box::new(AstNode::Number(5.0)),
        };
        assert_eq!(evaluator.evaluate(&ast).unwrap(), -5.0);
    }

    #[test]
    fn test_evaluate_complex_expression() {
        let evaluator = Evaluator::new();
        
        // 测试复杂表达式: (2 + 3) * 4
        let ast = AstNode::BinaryOp {
            left: Box::new(AstNode::BinaryOp {
                left: Box::new(AstNode::Number(2.0)),
                operator: BinaryOperator::Add,
                right: Box::new(AstNode::Number(3.0)),
            }),
            operator: BinaryOperator::Multiply,
            right: Box::new(AstNode::Number(4.0)),
        };
        assert_eq!(evaluator.evaluate(&ast).unwrap(), 20.0);
    }

    #[test]
    fn test_evaluate_division_by_zero() {
        let evaluator = Evaluator::new();
        
        let ast = AstNode::BinaryOp {
            left: Box::new(AstNode::Number(5.0)),
            operator: BinaryOperator::Divide,
            right: Box::new(AstNode::Number(0.0)),
        };
        
        assert!(matches!(evaluator.evaluate(&ast), Err(EvalError::DivisionByZero)));
    }

    #[test]
    fn test_evaluate_power() {
        let evaluator = Evaluator::new();
        
        let ast = AstNode::BinaryOp {
            left: Box::new(AstNode::Number(2.0)),
            operator: BinaryOperator::Power,
            right: Box::new(AstNode::Number(3.0)),
        };
        assert_eq!(evaluator.evaluate(&ast).unwrap(), 8.0);
    }

    #[test]
    fn test_evaluate_full_pipeline() {
        let evaluator = Evaluator::new();
        
        // 测试完整的解析和求值流程
        let expression = "2 + 3 * 4";
        let tokens = tokenize(expression).unwrap();
        let ast = parse(tokens).unwrap();
        let result = evaluator.evaluate(&ast).unwrap();
        
        assert_eq!(result, 14.0);
    }
}