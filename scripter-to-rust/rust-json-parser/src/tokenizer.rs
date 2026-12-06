#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    LeftBrace,
    RightBrace,
    String(String),
    Number(f64),
    //     LeftBracket,
    //     RightBracket,
    //     Comma,
    //     Colon,
    //     Boolean(bool),
    //     Null
}

pub fn tokenize(input: &str) -> Vec<Token> {
    // this feels like a state machine since we're gonna be in different modes,
    // each mode reads things in a different way

    let mut tokens: Vec<Token> = Vec::new();

    let mut is_reading_string: bool = false;
    let mut string_token: String = String::new();
    let mut is_escaped: bool = false;

    let mut is_reading_number: bool = false;
    let mut number_token: String = String::new();

    for character in input.chars() {
        if is_reading_string {

            if character == '"' && !is_escaped {
                tokens.push(Token::String(string_token.clone()));
                is_reading_string = false;
                continue;
            }

            is_escaped = false;
            if character == '/' {
                is_escaped = true
            }

            string_token.push(character);
            continue;
        }

        if is_reading_number {
            println!("{character:?}");
            let result = character.is_ascii_digit();
            println!("{result:?}");
            if character.is_ascii_digit() || character == '.' {
                number_token.push(character);
            } else {
                println!("here");
                // we should probably raise an Exception if we can't parse
                let number: f64 = number_token.parse::<f64>().unwrap();
                tokens.push(Token::Number(number));
                is_reading_number = false;
            }
            println!("{number_token:?}");
            continue;
        }

        println!("hre2");

        match character {
            '{' => tokens.push(Token::LeftBrace),
            '}' => tokens.push(Token::RightBrace),
            '"' => {
                is_reading_string = true;
                string_token.clear();
            },
            '0'..='9' | '-' | '.'  => {
                is_reading_number = true;
                number_token.push(character);
            }
            _ => (),
        }
    }

    tokens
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

    // #[test]
    // fn test_negative_number() {
    //     let tokens = tokenize("-42");
    //     assert_eq!(tokens.len(), 1);
    //     assert_eq!(tokens[0], Token::Number(-42.0));
    // }

    // #[test]
    // fn test_decimal_number() {
    //     let tokens = tokenize("0.5");
    //     assert_eq!(tokens.len(), 1);
    //     assert_eq!(tokens[0], Token::Number(0.5));
    // }

    // #[test]
    // fn test_leading_decimal_not_a_number() {
    //     // .5 is invalid JSON - numbers must have leading digit (0.5 is valid)
    //     let tokens = tokenize(".5");
    //     // Should NOT be interpreted as 0.5
    //     assert!(!tokens.contains(&Token::Number(0.5)));
    // }
}
