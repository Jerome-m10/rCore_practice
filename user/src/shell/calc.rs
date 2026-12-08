use super::input::LineEditor;

struct Parser<'a> {
    input: &'a [u8],
    position: usize,
}

impl<'a> Parser<'a> {
    fn new(input: &'a str) -> Self {
        Self {
            input: input.as_bytes(),
            position: 0,
        }
    }

    fn parse(mut self) -> Result<i64, &'static str> {
        let value = self.parse_expression()?;
        self.skip_whitespace();
        if self.position != self.input.len() {
            return Err("unexpected character");
        }
        Ok(value)
    }

    fn parse_expression(&mut self) -> Result<i64, &'static str> {
        let mut value = self.parse_term()?;
        loop {
            self.skip_whitespace();
            if self.consume(b'+') {
                value = value
                    .checked_add(self.parse_term()?)
                    .ok_or("integer overflow")?;
            } else if self.consume(b'-') {
                value = value
                    .checked_sub(self.parse_term()?)
                    .ok_or("integer overflow")?;
            } else {
                return Ok(value);
            }
        }
    }

    fn parse_term(&mut self) -> Result<i64, &'static str> {
        let mut value = self.parse_factor()?;
        loop {
            self.skip_whitespace();
            if self.consume(b'*') {
                value = value
                    .checked_mul(self.parse_factor()?)
                    .ok_or("integer overflow")?;
            } else if self.consume(b'/') {
                let divisor = self.parse_factor()?;
                if divisor == 0 {
                    return Err("division by zero");
                }
                value = value.checked_div(divisor).ok_or("integer overflow")?;
            } else if self.consume(b'%') {
                let divisor = self.parse_factor()?;
                if divisor == 0 {
                    return Err("division by zero");
                }
                value = value.checked_rem(divisor).ok_or("integer overflow")?;
            } else {
                return Ok(value);
            }
        }
    }

    fn parse_factor(&mut self) -> Result<i64, &'static str> {
        self.skip_whitespace();
        if self.consume(b'+') {
            return self.parse_factor();
        }
        if self.consume(b'-') {
            return self.parse_factor()?.checked_neg().ok_or("integer overflow");
        }
        if self.consume(b'(') {
            let value = self.parse_expression()?;
            self.skip_whitespace();
            if !self.consume(b')') {
                return Err("missing ')'");
            }
            return Ok(value);
        }
        self.parse_number()
    }

    fn parse_number(&mut self) -> Result<i64, &'static str> {
        self.skip_whitespace();
        let mut value: i64 = 0;
        let start = self.position;
        while let Some(byte) = self.input.get(self.position) {
            if !byte.is_ascii_digit() {
                break;
            }
            value = value
                .checked_mul(10)
                .and_then(|number| number.checked_add((byte - b'0') as i64))
                .ok_or("integer overflow")?;
            self.position += 1;
        }
        if self.position == start {
            Err("expected a number")
        } else {
            Ok(value)
        }
    }

    fn skip_whitespace(&mut self) {
        while self
            .input
            .get(self.position)
            .is_some_and(u8::is_ascii_whitespace)
        {
            self.position += 1;
        }
    }

    fn consume(&mut self, expected: u8) -> bool {
        if self.input.get(self.position) == Some(&expected) {
            self.position += 1;
            true
        } else {
            false
        }
    }
}

pub fn run_once(expression: &str) {
    match Parser::new(expression).parse() {
        Ok(value) => {
            println!("{}", value);
        }
        Err(error) => {
            println!("calc: {}", error);
        }
    }
}

pub fn run() {
    println!("Calculator: + - * / % and parentheses are supported.");
    println!("Type 'back' to return to Mini Shell.");

    let mut editor = LineEditor::new();
    loop {
        print!("calc> ");
        let line = editor.read_line();
        let expression = line.trim();

        if expression.eq_ignore_ascii_case("back") {
            return;
        }
        if expression.is_empty() {
            continue;
        }
        if expression.eq_ignore_ascii_case("help") {
            println!("Enter an expression such as (2 + 3) * 4, or 'back'.");
            continue;
        }
        run_once(expression);
    }
}
