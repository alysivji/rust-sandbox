#[derive(Debug, Clone, PartialEq)]
enum Token {
    LeftBrace,
    RightBrace,
    LeftBracket,
    RightBracket,
    Comma,
    Colon,
    String(String),
    Number(f64),
    Boolean(bool),
    Null
}

pub fn tokenize(input: &str) -> Vec<Token> {
    Vec:new()
}

#[cfg(test)]
mod tests {
    use super::*;

    // Tests will be added here, one step at a time.
}
