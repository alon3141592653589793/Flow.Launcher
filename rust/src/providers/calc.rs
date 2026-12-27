use super::ProviderHit;
use crate::search::Action;

pub fn query(text: &str) -> Vec<ProviderHit> {
    let expression = text.strip_prefix('=').unwrap_or(text).trim();
    if expression.is_empty() {
        return Vec::new();
    }

    let arithmetic = expression
        .chars()
        .all(|c| c.is_ascii_digit() || "+-*/%^(). ".contains(c));
    let has_operator = expression.chars().any(|c| "+-*/%^".contains(c));
    if !arithmetic || !has_operator {
        return Vec::new();
    }

    let value = match Parser::new(expression).parse() {
        Some(value) if value.is_finite() => value,
        _ => return Vec::new(),
    };

    let formatted = format_number(value);
    vec![ProviderHit {
        title: formatted.clone(),
        subtitle: format!("Calculator \u{00b7} {} \u{00b7} Enter copies the result", expression),
        action: Action::Copy(formatted),
        source: "Calculator",
    }]
}

fn format_number(value: f64) -> String {
    if value.fract().abs() < 1e-10 && value.abs() < 1e15 {
        return format!("{}", value as i64);
    }
    let text = format!("{:.10}", value);
    text.trim_end_matches('0').trim_end_matches('.').to_string()
}

struct Parser {
    chars: Vec<char>,
    pos: usize,
}

impl Parser {
    fn new(text: &str) -> Self {
        Parser {
            chars: text.chars().filter(|c| !c.is_whitespace()).collect(),
            pos: 0,
        }
    }

    fn parse(mut self) -> Option<f64> {
        let value = self.expression()?;
        if self.pos == self.chars.len() {
            Some(value)
        } else {
            None
        }
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn expression(&mut self) -> Option<f64> {
        let mut value = self.term()?;
        while let Some(op) = self.peek() {
            if op != '+' && op != '-' {
                break;
            }
            self.pos += 1;
            let rhs = self.term()?;
            value = if op == '+' { value + rhs } else { value - rhs };
        }
        Some(value)
    }

    fn term(&mut self) -> Option<f64> {
        let mut value = self.power()?;
        while let Some(op) = self.peek() {
            if op != '*' && op != '/' && op != '%' {
                break;
            }
            self.pos += 1;
            let rhs = self.power()?;
            value = match op {
                '*' => value * rhs,
                '/' => {
                    if rhs == 0.0 {
                        return None;
                    }
                    value / rhs
                }
                _ => {
                    if rhs == 0.0 {
                        return None;
                    }
                    value % rhs
                }
            };
        }
        Some(value)
    }

    fn power(&mut self) -> Option<f64> {
        let base = self.unary()?;
        if self.peek() == Some('^') {
            self.pos += 1;
            let exponent = self.power()?;
            return Some(base.powf(exponent));
        }
        Some(base)
    }

    fn unary(&mut self) -> Option<f64> {
        match self.peek() {
            Some('-') => {
                self.pos += 1;
                Some(-self.unary()?)
            }
            Some('+') => {
                self.pos += 1;
                self.unary()
            }
            _ => self.atom(),
        }
    }

    fn atom(&mut self) -> Option<f64> {
        if self.peek() == Some('(') {
            self.pos += 1;
            let value = self.expression()?;
            if self.peek() != Some(')') {
                return None;
            }
            self.pos += 1;
            return Some(value);
        }

        let start = self.pos;
        while let Some(c) = self.peek() {
            if c.is_ascii_digit() || c == '.' {
                self.pos += 1;
            } else {
                break;
            }
        }
        if start == self.pos {
            return None;
        }
        let text: String = self.chars[start..self.pos].iter().collect();
        text.parse::<f64>().ok()
    }
}
