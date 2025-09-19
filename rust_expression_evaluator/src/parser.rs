use crate::error::EvalError;
use crate::lexer::Token;

/// 抽象语法树节点
#[derive(Debug, Clone, PartialEq)]
pub enum AstNode {
    /// 数字字面量
    Number(f64),
    /// 二元运算
    BinaryOp {
        left: Box<AstNode>,
        operator: BinaryOperator,
        right: Box<AstNode>,
    },
    /// 一元运算
    UnaryOp {
        operator: UnaryOperator,
        operand: Box<AstNode>,
    },
}

/// 二元运算符
#[derive(Debug, Clone, PartialEq)]
pub enum BinaryOperator {
    Add,
    Subtract,
    Multiply,
    Divide,
    Power,
}

/// 一元运算符
#[derive(Debug, Clone, PartialEq)]
pub enum UnaryOperator {
    Plus,
    Minus,
}

/// 语法分析器
pub struct Parser {
    tokens: Vec<Token>,
    position: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, position: 0 }
    }

    /// 获取当前位置的词法单元
    fn current_token(&self) -> Option<&Token> {
        self.tokens.get(self.position)
    }

    /// 前进到下一个词法单元
    fn advance(&mut self) {
        self.position += 1;
    }

    /// 检查当前词法单元是否匹配指定类型
    fn matches(&mut self, expected: &Token) -> bool {
        if let Some(token) = self.current_token() {
            if std::mem::discriminant(token) == std::mem::discriminant(expected) {
                self.advance();
                return true;
            }
        }
        false
    }

    /// 解析表达式 (最低优先级)
    pub fn parse_expression(&mut self) -> Result<AstNode, EvalError> {
        self.parse_addition()
    }

    /// 解析加法表达式
    fn parse_addition(&mut self) -> Result<AstNode, EvalError> {
        let mut left = self.parse_multiplication()?;

        while let Some(token) = self.current_token() {
            match token {
                Token::Plus => {
                    self.advance();
                    let right = self.parse_multiplication()?;
                    left = AstNode::BinaryOp {
                        left: Box::new(left),
                        operator: BinaryOperator::Add,
                        right: Box::new(right),
                    };
                }
                Token::Minus => {
                    self.advance();
                    let right = self.parse_multiplication()?;
                    left = AstNode::BinaryOp {
                        left: Box::new(left),
                        operator: BinaryOperator::Subtract,
                        right: Box::new(right),
                    };
                }
                _ => break,
            }
        }

        Ok(left)
    }

    /// 解析乘法表达式
    fn parse_multiplication(&mut self) -> Result<AstNode, EvalError> {
        let mut left = self.parse_power()?;

        while let Some(token) = self.current_token() {
            match token {
                Token::Multiply => {
                    self.advance();
                    let right = self.parse_power()?;
                    left = AstNode::BinaryOp {
                        left: Box::new(left),
                        operator: BinaryOperator::Multiply,
                        right: Box::new(right),
                    };
                }
                Token::Divide => {
                    self.advance();
                    let right = self.parse_power()?;
                    left = AstNode::BinaryOp {
                        left: Box::new(left),
                        operator: BinaryOperator::Divide,
                        right: Box::new(right),
                    };
                }
                _ => break,
            }
        }

        Ok(left)
    }

    /// 解析幂运算表达式
    fn parse_power(&mut self) -> Result<AstNode, EvalError> {
        let mut left = self.parse_unary()?;

        while let Some(token) = self.current_token() {
            match token {
                Token::Power => {
                    self.advance();
                    let right = self.parse_unary()?;
                    left = AstNode::BinaryOp {
                        left: Box::new(left),
                        operator: BinaryOperator::Power,
                        right: Box::new(right),
                    };
                }
                _ => break,
            }
        }

        Ok(left)
    }

    /// 解析一元表达式
    fn parse_unary(&mut self) -> Result<AstNode, EvalError> {
        match self.current_token() {
            Some(Token::Plus) => {
                self.advance();
                let operand = self.parse_primary()?;
                Ok(AstNode::UnaryOp {
                    operator: UnaryOperator::Plus,
                    operand: Box::new(operand),
                })
            }
            Some(Token::Minus) => {
                self.advance();
                let operand = self.parse_primary()?;
                Ok(AstNode::UnaryOp {
                    operator: UnaryOperator::Minus,
                    operand: Box::new(operand),
                })
            }
            _ => self.parse_primary(),
        }
    }

    /// 解析基本表达式 (数字和括号)
    fn parse_primary(&mut self) -> Result<AstNode, EvalError> {
        match self.current_token() {
            Some(Token::Number(n)) => {
                let value = *n;
                self.advance();
                Ok(AstNode::Number(value))
            }
            Some(Token::LeftParen) => {
                self.advance(); // 跳过 '('
                let expr = self.parse_expression()?;
                if self.matches(&Token::RightParen) {
                    Ok(expr)
                } else {
                    Err(EvalError::ParserError("期望右括号 ')'".to_string()))
                }
            }
            Some(token) => Err(EvalError::ParserError(format!(
                "意外的词法单元: {:?}",
                token
            ))),
            None => Err(EvalError::ParserError("意外的表达式结束".to_string())),
        }
    }
}

/// 解析词法单元列表为抽象语法树
pub fn parse(tokens: Vec<Token>) -> Result<AstNode, EvalError> {
    let mut parser = Parser::new(tokens);
    let ast = parser.parse_expression()?;
    
    // 检查是否还有未处理的词法单元
    if parser.current_token().is_some() {
        return Err(EvalError::ParserError("表达式解析不完整".to_string()));
    }
    
    Ok(ast)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::tokenize;

    #[test]
    fn test_parse_simple() {
        let tokens = tokenize("2 + 3").unwrap();
        let ast = parse(tokens).unwrap();
        
        assert_eq!(ast, AstNode::BinaryOp {
            left: Box::new(AstNode::Number(2.0)),
            operator: BinaryOperator::Add,
            right: Box::new(AstNode::Number(3.0)),
        });
    }

    #[test]
    fn test_parse_with_parentheses() {
        let tokens = tokenize("(2 + 3) * 4").unwrap();
        let ast = parse(tokens).unwrap();
        
        assert_eq!(ast, AstNode::BinaryOp {
            left: Box::new(AstNode::BinaryOp {
                left: Box::new(AstNode::Number(2.0)),
                operator: BinaryOperator::Add,
                right: Box::new(AstNode::Number(3.0)),
            }),
            operator: BinaryOperator::Multiply,
            right: Box::new(AstNode::Number(4.0)),
        });
    }

    #[test]
    fn test_parse_unary() {
        let tokens = tokenize("-5").unwrap();
        let ast = parse(tokens).unwrap();
        
        assert_eq!(ast, AstNode::UnaryOp {
            operator: UnaryOperator::Minus,
            operand: Box::new(AstNode::Number(5.0)),
        });
    }
}