use core::panic;
use std::{iter::Peekable, str::Chars};

#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    Boolean(bool),
    Colon,
    Comma,
    LeftBrace,
    LeftBracket,
    Null,
    Number(f64),
    RightBrace,
    RightBracket,
    String(String),
}

pub fn tokenize(input: &str) -> Vec<Token> {
    let mut tokens = Vec::new();

    // &str is a "string slice" - a view into string data
    // It doesn't own the data, just borrows it
    // .peekable() lets us look ahead without consuming characters
    let mut chars = input.chars().peekable();

    while let Some(&ch) = chars.peek() {
        match ch {
            '"' => {
                tokens.push(read_string(&mut chars));
            }
            '0'..='9' | '-' => {
                tokens.push(read_number(&mut chars));
            }
            't' | 'f' | 'n' => {
                tokens.push(read_literal(&mut chars));
            }
            '{' => {
                tokens.push(Token::LeftBrace);
                chars.next();
            }
            '}' => {
                tokens.push(Token::RightBrace);
                chars.next();
            }
            ':' => {
                tokens.push(Token::Colon);
                chars.next();
            }
            ',' => {
                tokens.push(Token::Comma);
                chars.next();
            }
            '[' => {
                tokens.push(Token::LeftBracket);
                chars.next();
            }
            ']' => {
                tokens.push(Token::RightBracket);
                chars.next();
            }
            _ => {
                chars.next(); // skip other characters for this example
            }
        }
    }

    tokens
}

fn read_string(chars: &mut Peekable<Chars<'_>>) -> Token {
    let mut result = String::new();

    // read the initial "
    chars.next();

    let mut is_escaped = false;
    while let Some(&ch) = chars.peek() {
        if ch == '"' && !is_escaped {
            chars.next();
            break;
        }

        is_escaped = false;
        if ch == '/' {
            is_escaped = true;
        }

        result.push(ch);
        chars.next();
    }

    Token::String(result)
}

fn read_number(chars: &mut Peekable<Chars<'_>>) -> Token {
    let mut result: String = String::new();

    while let Some(&ch) = chars.peek() {
        if !ch.is_ascii_digit() && ch != '.' && ch != '-' {
            break;
        }

        result.push(ch);
        chars.next();
    }

    Token::Number(result.parse::<f64>().unwrap())
}

fn read_literal(chars: &mut Peekable<Chars<'_>>) -> Token {
    let mut result: String = String::new();

    while let Some(&ch) = chars.peek() {
        if !ch.is_ascii_alphabetic() {
            break;
        }

        result.push(ch);
        chars.next();
    }

    match result.as_str() {
        "true" => Token::Boolean(true),
        "false" => return Token::Boolean(false),
        "null" => return Token::Null,
        _ => panic!("not valid literal"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_empty_braces() {
        let tokens = tokenize("{}");
        assert_eq!(tokens.len(), 2);
        assert_eq!(tokens[0], Token::LeftBrace);
        assert_eq!(tokens[1], Token::RightBrace);
    }

    // string tests
    #[test]
    fn test_simple_string() {
        let tokens = tokenize(r#""hello""#);
        assert_eq!(tokens.len(), 1);
        assert_eq!(tokens[0], Token::String("hello".to_string()));
    }

    #[test]
    fn test_tokenize_string() {
        let tokens = tokenize(r#""hello world""#);

        assert_eq!(tokens.len(), 1);
        assert_eq!(tokens[0], Token::String("hello world".to_string()));
    }

    #[test]
    fn test_empty_string() {
        // Outer boundary: adjacent quotes with no inner content
        let tokens = tokenize(r#""""#);
        assert_eq!(tokens.len(), 1);
        assert_eq!(tokens[0], Token::String("".to_string()));
    }

    #[test]
    fn test_string_containing_json_special_chars() {
        // Inner handling: JSON delimiters inside strings don't break tokenization
        let tokens = tokenize(r#""{key: value}""#);
        assert_eq!(tokens.len(), 1);
        assert_eq!(tokens[0], Token::String("{key: value}".to_string()));
    }

    #[test]
    fn test_string_with_keyword_like_content() {
        // Inner handling: "true", "false", "null" inside strings stay as string content
        let tokens = tokenize(r#""not true or false""#);
        assert_eq!(tokens.len(), 1);
        assert_eq!(tokens[0], Token::String("not true or false".to_string()));
    }

    #[test]
    fn test_string_with_number_like_content() {
        // Inner handling: numeric content inside strings doesn't become Number tokens
        let tokens = tokenize(r#""phone: 555-1234""#);
        assert_eq!(tokens.len(), 1);
        assert_eq!(tokens[0], Token::String("phone: 555-1234".to_string()));
    }

    // number tests
    #[test]
    fn test_number() {
        let tokens = tokenize("42");
        assert_eq!(tokens.len(), 1);
        assert_eq!(tokens[0], Token::Number(42.0));
    }

    #[test]
    fn test_negative_number() {
        let tokens = tokenize("-42");
        assert_eq!(tokens.len(), 1);
        assert_eq!(tokens[0], Token::Number(-42.0));
    }

    #[test]
    fn test_decimal_number() {
        let tokens = tokenize("0.5");
        assert_eq!(tokens.len(), 1);
        assert_eq!(tokens[0], Token::Number(0.5));
    }

    #[test]
    fn test_leading_decimal_not_a_number() {
        // .5 is invalid JSON - numbers must have leading digit (0.5 is valid)
        let tokens = tokenize(".5");
        // Should NOT be interpreted as 0.5
        assert!(!tokens.contains(&Token::Number(0.5)));
    }

    // keyword tests
    #[test]
    fn test_boolean_and_null() {
        let tokens = tokenize("true false null");
        assert_eq!(tokens.len(), 3);
        assert_eq!(tokens[0], Token::Boolean(true));
        assert_eq!(tokens[1], Token::Boolean(false));
        assert_eq!(tokens[2], Token::Null);
    }

    // complete integration
    #[test]
    fn test_simple_object() {
        let tokens = tokenize(r#"{"name": "Alice"}"#);
        assert_eq!(tokens.len(), 5);
        assert_eq!(tokens[0], Token::LeftBrace);
        assert_eq!(tokens[1], Token::String("name".to_string()));
        assert_eq!(tokens[2], Token::Colon);
        assert_eq!(tokens[3], Token::String("Alice".to_string()));
        assert_eq!(tokens[4], Token::RightBrace);
    }

    #[test]
    fn test_multiple_values() {
        let tokens = tokenize(r#"{"age": 30, "active": true}"#);

        // Verify we have the right tokens
        assert!(tokens.contains(&Token::String("age".to_string())));
        assert!(tokens.contains(&Token::Number(30.0)));
        assert!(tokens.contains(&Token::Comma));
        assert!(tokens.contains(&Token::String("active".to_string())));
        assert!(tokens.contains(&Token::Boolean(true)));
    }

    #[test]
    fn test_array() {
        let tokens = tokenize(r#"[1, 2, 3]"#);

        // Verify we have the right tokens
        assert_eq!(tokens.len(), 7);
        assert_eq!(tokens[0], Token::LeftBracket);
        assert_eq!(tokens[1], Token::Number(1.0));
        assert_eq!(tokens[2], Token::Comma);
        assert_eq!(tokens[3], Token::Number(2.0));
        assert_eq!(tokens[4], Token::Comma);
        assert_eq!(tokens[5], Token::Number(3.0));
        assert_eq!(tokens[6], Token::RightBracket);
    }

    #[test]
    fn test_nested_objects() {
        let tokens = tokenize(r#"{"user": {"name": "Alice"}}"#);

        assert_eq!(
            tokens,
            vec![
                Token::LeftBrace,
                Token::String("user".to_string()),
                Token::Colon,
                Token::LeftBrace,
                Token::String("name".to_string()),
                Token::Colon,
                Token::String("Alice".to_string()),
                Token::RightBrace,
                Token::RightBrace,
            ]
        );
    }

    #[test]
    fn test_zero() {
        assert_eq!(tokenize("0"), vec![Token::Number(0.0)]);
    }

    #[test]
    fn test_negative_decimal() {
        assert_eq!(tokenize("-0.5"), vec![Token::Number(-0.5)]);
    }

    #[test]
    fn test_empty_input() {
        assert!(tokenize("").is_empty());
    }

    #[test]
    fn test_whitespace_only() {
        assert!(tokenize(" \t\n\r ").is_empty());
    }

    #[test]
    fn test_complex_json() {
        let input = include_str!("../test_data/simple_example.json");

        assert_eq!(
            tokenize(input),
            vec![
                Token::LeftBrace,
                Token::String("name".to_string()),
                Token::Colon,
                Token::String("Alice Johnson".to_string()),
                Token::Comma,
                Token::String("age".to_string()),
                Token::Colon,
                Token::Number(28.0),
                Token::Comma,
                Token::String("email".to_string()),
                Token::Colon,
                Token::String("alice@example.com".to_string()),
                Token::Comma,
                Token::String("active".to_string()),
                Token::Colon,
                Token::Boolean(true),
                Token::Comma,
                // Preferences
                Token::String("preferences".to_string()),
                Token::Colon,
                Token::LeftBrace,
                Token::String("theme".to_string()),
                Token::Colon,
                Token::String("dark".to_string()),
                Token::Comma,
                Token::String("notifications".to_string()),
                Token::Colon,
                Token::Boolean(true),
                Token::Comma,
                Token::String("language".to_string()),
                Token::Colon,
                Token::String("en".to_string()),
                Token::RightBrace,
                Token::Comma,
                // Tags
                Token::String("tags".to_string()),
                Token::Colon,
                Token::LeftBracket,
                Token::String("developer".to_string()),
                Token::Comma,
                Token::String("rust".to_string()),
                Token::Comma,
                Token::String("python".to_string()),
                Token::RightBracket,
                Token::Comma,
                // Metadata
                Token::String("metadata".to_string()),
                Token::Colon,
                Token::LeftBrace,
                Token::String("created".to_string()),
                Token::Colon,
                Token::String("2023-01-15T10:30:00Z".to_string()),
                Token::Comma,
                Token::String("updated".to_string()),
                Token::Colon,
                Token::String("2023-12-01T15:45:30Z".to_string()),
                Token::RightBrace,
                Token::RightBrace,
            ]
        );
    }
}
