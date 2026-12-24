//! Numeris arithmetic expression calculator.

mod ui;

pub use ui::NumerisWorkspace;

/// Calculates arithmetic with parentheses and unary signs.
pub fn calculate(expression: &str) -> Result<f64, &'static str> {
    let mut parser = Parser {
        input: expression.as_bytes(),
        cursor: 0,
    };
    let value = parser.expression()?;
    parser.whitespace();
    if parser.cursor != parser.input.len() {
        return Err("Unexpected input");
    }
    if value.is_finite() {
        Ok(value)
    } else {
        Err("Result is not finite")
    }
}

struct Parser<'a> {
    input: &'a [u8],
    cursor: usize,
}

impl Parser<'_> {
    fn expression(&mut self) -> Result<f64, &'static str> {
        let mut value = self.term()?;
        loop {
            self.whitespace();
            match self.peek() {
                Some(b'+') => {
                    self.cursor += 1;
                    value += self.term()?;
                }
                Some(b'-') => {
                    self.cursor += 1;
                    value -= self.term()?;
                }
                _ => return Ok(value),
            }
        }
    }

    fn term(&mut self) -> Result<f64, &'static str> {
        let mut value = self.factor()?;
        loop {
            self.whitespace();
            match self.peek() {
                Some(b'*') => {
                    self.cursor += 1;
                    value *= self.factor()?;
                }
                Some(b'/') => {
                    self.cursor += 1;
                    let divisor = self.factor()?;
                    if divisor == 0.0 {
                        return Err("Division by zero");
                    }
                    value /= divisor;
                }
                _ => return Ok(value),
            }
        }
    }

    fn factor(&mut self) -> Result<f64, &'static str> {
        self.whitespace();
        match self.peek() {
            Some(b'+') => {
                self.cursor += 1;
                self.factor()
            }
            Some(b'-') => {
                self.cursor += 1;
                Ok(-self.factor()?)
            }
            Some(b'(') => {
                self.cursor += 1;
                let value = self.expression()?;
                self.whitespace();
                if self.peek() != Some(b')') {
                    return Err("Missing closing parenthesis");
                }
                self.cursor += 1;
                Ok(value)
            }
            Some(byte) if byte.is_ascii_digit() || byte == b'.' => self.number(),
            _ => Err("Expected a number"),
        }
    }

    fn number(&mut self) -> Result<f64, &'static str> {
        let start = self.cursor;
        while self
            .peek()
            .is_some_and(|byte| byte.is_ascii_digit() || byte == b'.')
        {
            self.cursor += 1;
        }
        std::str::from_utf8(&self.input[start..self.cursor])
            .map_err(|_| "Invalid number")?
            .parse()
            .map_err(|_| "Invalid number")
    }

    fn whitespace(&mut self) {
        while self.peek().is_some_and(|byte| byte.is_ascii_whitespace()) {
            self.cursor += 1;
        }
    }

    fn peek(&self) -> Option<u8> {
        self.input.get(self.cursor).copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn respects_precedence_unary_signs_and_parentheses() {
        assert_eq!(calculate("2 + 3 * 4"), Ok(14.0));
        assert_eq!(calculate("-(2 + 3) * 4"), Ok(-20.0));
    }

    #[test]
    fn reports_invalid_input_and_division_by_zero() {
        assert_eq!(calculate("1/0"), Err("Division by zero"));
        assert!(calculate("2 +").is_err());
        assert!(calculate("1)bad").is_err());
    }
}
