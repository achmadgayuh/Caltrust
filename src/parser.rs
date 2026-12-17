use crate::lexer::Token;

pub struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, pos: 0 }
    }

    fn peek(&self) -> Option<Token> {
        self.tokens.get(self.pos).copied()
    }

    fn advance(&mut self) -> Option<Token> {
        let tok = self.peek()?;
        self.pos += 1;
        Some(tok)
    }

    pub fn parse(&mut self) -> Result<f64, String> {
        if self.tokens.is_empty() {
            return Err("Empty expression".to_string());
        }

        let result = self.parse_expr()?;

        if let Some(unexpected) = self.peek() {
            return Err(format!("Unexpected token: '{}'", unexpected));
        }

        Ok(result)
    }

    fn parse_expr(&mut self) -> Result<f64, String> {
        let mut left = self.parse_term()?;

        while let Some(tok) = self.peek() {
            match tok {
                Token::Plus => {
                    self.advance();
                    left += self.parse_term()?;
                }
                Token::Minus => {
                    self.advance();
                    left -= self.parse_term()?;
                }
                _ => break,
            }
        }

        Ok(left)
    }

    fn parse_term(&mut self) -> Result<f64, String> {
        let mut left = self.parse_power()?;

        while let Some(tok) = self.peek() {
            match tok {
                Token::Star => {
                    self.advance();
                    left *= self.parse_power()?;
                }
                Token::Slash => {
                    self.advance();
                    let right = self.parse_power()?;
                    if right == 0.0 {
                        return Err("Math error: division by zero".to_string());
                    }
                    left /= right;
                }
                Token::Percent => {
                    self.advance();
                    let right = self.parse_power()?;
                    if right == 0.0 {
                        return Err("Math error: modulo by zero".to_string());
                    }
                    left %= right;
                }
                _ => break,
            }
        }

        Ok(left)
    }

    fn parse_power(&mut self) -> Result<f64, String> {
        let base = self.parse_unary()?;

        if let Some(Token::Caret) = self.peek() {
            self.advance();
            let exponent = self.parse_power()?;
            return Ok(base.powf(exponent));
        }

        Ok(base)
    }

    fn parse_unary(&mut self) -> Result<f64, String> {
        if let Some(tok) = self.peek() {
            match tok {
                Token::Minus => {
                    self.advance();
                    return Ok(-self.parse_unary()?);
                }
                Token::Plus => {
                    self.advance();
                    return self.parse_unary();
                }
                _ => {}
            }
        }

        self.parse_primary()
    }

    fn parse_primary(&mut self) -> Result<f64, String> {
        match self.advance() {
            Some(Token::Number(n)) => Ok(n),
            Some(Token::LParen) => {
                let expr_val = self.parse_expr()?;
                match self.advance() {
                    Some(Token::RParen) => Ok(expr_val),
                    _ => Err("Missing closing parenthesis ')'".to_string()),
                }
            }
            Some(tok) => Err(format!("Expected number or '(', found '{}'", tok)),
            None => Err("Unexpected end of expression".to_string()),
        }
    }
}

pub fn evaluate(tokens: Vec<Token>) -> Result<f64, String> {
    let mut parser = Parser::new(tokens);
    parser.parse()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::tokenize;

    fn eval_str(input: &str) -> Result<f64, String> {
        let tokens = tokenize(input)?;
        evaluate(tokens)
    }

    #[test]
    fn test_operator_precedence() {
        assert_eq!(eval_str("2 + 3 * 4").unwrap(), 14.0);
        assert_eq!(eval_str("(2 + 3) * 4").unwrap(), 20.0);
        assert_eq!(eval_str("2 ^ 3 ^ 2").unwrap(), 512.0);
        assert_eq!(eval_str("-5 + 3").unwrap(), -2.0);
    }

    #[test]
    fn test_syntax_and_math_errors() {
        assert!(eval_str("10 / 0").is_err());
        assert!(eval_str("10 % 0").is_err());
        assert!(eval_str("(10 + 5").is_err());
        assert_eq!(eval_str("10 20").unwrap_err(), "Unexpected token: '20'");
    }
}
