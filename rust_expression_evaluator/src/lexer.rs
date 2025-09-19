use crate::error::EvalError;

/// 词法单元类型
#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    /// 数字
    Number(f64),
    /// 加号
    Plus,
    /// 减号
    Minus,
    /// 乘号
    Multiply,
    /// 除号
    Divide,
    /// 左括号
    LeftParen,
    /// 右括号
    RightParen,
    /// 幂运算
    Power,
}

/// 词法分析器
pub struct Lexer {
    input: Vec<char>,
    position: usize,
}

impl Lexer {
    pub fn new(input: &str) -> Self {
        Self {
            input: input.chars().collect(),
            position: 0,
        }
    }

    /// 获取当前位置的字符
    fn current_char(&self) -> Option<char> {
        self.input.get(self.position).copied()
    }

    /// 前进到下一个字符
    fn advance(&mut self) {
        self.position += 1;
    }

    /// 跳过空白字符
    fn skip_whitespace(&mut self) {
        while let Some(ch) = self.current_char() {
            if ch.is_whitespace() {
                self.advance();
            } else {
                break;
            }
        }
    }

    /// 解析数字
    fn parse_number(&mut self) -> Result<f64, EvalError> {
        let mut number_str = String::new();
        
        while let Some(ch) = self.current_char() {
            if ch.is_ascii_digit() || ch == '.' {
                number_str.push(ch);
                self.advance();
            } else {
                break;
            }
        }

        number_str.parse::<f64>()
            .map_err(|_| EvalError::LexerError(format!("无效的数字: {}", number_str)))
    }

    /// 获取下一个词法单元
    pub fn next_token(&mut self) -> Result<Option<Token>, EvalError> {
        self.skip_whitespace();

        match self.current_char() {
            Some(ch) => {
                let token = match ch {
                    '+' => {
                        self.advance();
                        Token::Plus
                    }
                    '-' => {
                        self.advance();
                        Token::Minus
                    }
                    '*' => {
                        self.advance();
                        Token::Multiply
                    }
                    '/' => {
                        self.advance();
                        Token::Divide
                    }
                    '(' => {
                        self.advance();
                        Token::LeftParen
                    }
                    ')' => {
                        self.advance();
                        Token::RightParen
                    }
                    '^' => {
                        self.advance();
                        Token::Power
                    }
                    _ if ch.is_ascii_digit() => {
                        Token::Number(self.parse_number()?)
                    }
                    _ => {
                        return Err(EvalError::LexerError(format!("未知字符: {}", ch)));
                    }
                };
                Ok(Some(token))
            }
            None => Ok(None),
        }
    }
}

/// 将输入字符串转换为词法单元列表
pub fn tokenize(input: &str) -> Result<Vec<Token>, EvalError> {
    let mut lexer = Lexer::new(input);
    let mut tokens = Vec::new();

    while let Some(token) = lexer.next_token()? {
        tokens.push(token);
    }

    Ok(tokens)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tokenize_simple() {
        let tokens = tokenize("2 + 3").unwrap();
        assert_eq!(tokens, vec![
            Token::Number(2.0),
            Token::Plus,
            Token::Number(3.0),
        ]);
    }

    #[test]
    fn test_tokenize_complex() {
        let tokens = tokenize("(2 + 3) * 4").unwrap();
        assert_eq!(tokens, vec![
            Token::LeftParen,
            Token::Number(2.0),
            Token::Plus,
            Token::Number(3.0),
            Token::RightParen,
            Token::Multiply,
            Token::Number(4.0),
        ]);
    }

    #[test]
    fn test_tokenize_decimal() {
        let tokens = tokenize("3.14 + 2.86").unwrap();
        assert_eq!(tokens, vec![
            Token::Number(3.14),
            Token::Plus,
            Token::Number(2.86),
        ]);
    }
}