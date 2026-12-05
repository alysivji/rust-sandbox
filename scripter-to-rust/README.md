# Scripter to Rust

## Useful Links

- [Github](https://github.com/bbelderbos/rust-cohort-nov-2026)
- https://scriptertorust.com/
- [Cargo Book](https://doc.rust-lang.org/cargo/commands/)
- Documentation
  - [Crate documentation](https://docs.rs/)
  - [Standard library](https://doc.rust-lang.org/std/)

## Useful Commands

```bash
# initial library
cargo new rust-json-parser --lib

# build
cargo build

# clean compiler (removes target/)
cargo clean

# Run tests
cargo test

# Run example program
cargo run

# Check code without building
cargo check

# Format code
cargo fmt

# Run clippy linter
cargo clippy
```

## Notes

### Week 1

- Rust projects can have 2 kinds of crates:
  - library crate (`src/lib.ts`) -- reusable code that other crates can import
  - binary crate (`/src/main.ts`) -- exeuctible with a `fn main()`

### Importing Code with `use`

[notes](https://doc.rust-lang.org/reference/items.html)

- bring external code into scope: `use <crate>::<module>::<item>;`
  - [crate](https://doc.rust-lang.org/book/ch07-01-packages-and-crates.html) -- package of Rust code
  - [module](https://doc.rust-lang.org/book/ch07-02-defining-modules-to-control-scope-and-privacy.html) -- namespace within a create that organizes related code
  - [item](https://doc.rust-lang.org/reference/items.html) -- specific type, fucntion, or trait you want ot use

```rust
// Import a single item from the standard library
use std::collections::HashMap;

// Import multiple items from the same module
use std::io::{Read, Write};

// Import everything from a module (use sparingly)
use std::collections::*;

// Rename an import to avoid conflicts or for clarity
use std::io::Result as IoResult;
```

### Variables and Mutability

[notes](https://doc.rust-lang.org/std/)

- variables are **immutable by default**
- explicitly mark initialization with `mut` to make it mutable

### Vec

[notes](https://doc.rust-lang.org/std/)

```rust
// Create an empty vector
let mut tokens: Vec<Token> = Vec::new();

// Add elements with .push()
tokens.push(Token::LeftBrace);
tokens.push(Token::RightBrace);

// Access elements by index
let first = tokens[0];       // Panics if out of bounds
let maybe = tokens.get(0);   // Returns Option, safe access

// Check size
let count = tokens.len();    // 2
let empty = tokens.is_empty(); // false

// Iterate over elements
for token in &tokens {
    println!("{:?}", token);
}
```

### String Types: `String` vs `&str`

[notes](https://github.com/bbelderbos/rust-cohort-nov-2026/blob/main/week1/07-core-rust-concepts-in-practice.md#concept-string-types-string-vs-str)

- `&str` -- string slice that borrows data
  - used for function parameters to accept any string type
  - point to string data stored elsewhere (like string literals)
- String is an owned, heap-allocated string you can modify
  - used when you need to build/modify strings
  - allocated on the heap and owns its data
- raw string literals: `r#"..."#;`
  - if the sring literal has a `#`, do: `r##"...#"##;`

### Iterator

[notes](https://github.com/bbelderbos/rust-cohort-nov-2026/blob/main/week1/07-core-rust-concepts-in-practice.md#concept-iterators-a-quick-preview)

- iterator is a cursor that moves thru the element one at a time
- `.next()` gives you the next character until the iterator is exhausted
- useful things to know
  - `.chars()` gives you an iterator over characters in a string
  - `.peekable()` lets you look ahead without consuming - essential for parsing
  - `chars.peek()` looks at the next character
  - `chars.next()` consumes it and moves forward
  - `while let Some(&ch) = chars.peek()` loops until there are no characters left

### Pattern Matching

[notes](https://github.com/bbelderbos/rust-cohort-nov-2026/blob/main/week1/07-core-rust-concepts-in-practice.md#concept-pattern-matching-power)

- `match` is like Python's `if/elif` where the compiler ensures we handle every possible case
- `|` -- use it to have multiple alternatives
- `_` -- catch-all that is not explicitly handled

### Option Types and `Some`/`None`

[notes](https://github.com/bbelderbos/rust-cohort-nov-2026/blob/main/week1/07-core-rust-concepts-in-practice.md#concept-option-type-and-somenone)

- Rust just doesn't hae a `null` or `None`
- uses the `Option` type to represent values that might or might not exist
- `Option` has 2 variants
  - `Some(value)` -- contains a value
  - `None` -- no value present

### Character Methods

[notes](https://github.com/bbelderbos/rust-cohort-nov-2026/blob/main/week1/07-core-rust-concepts-in-practice.md#concept-character-methods)

- `ch.is_whitespace()` -- check for spaces, tabs, newlines
- `ch.is_alphabetic()` -- checks for letters (a-z, A-Z, and Unicode letters)
- `ch.is_numeric()` -- check for digits (0-9)

### Derive Attributes

[notes](https://github.com/bbelderbos/rust-cohort-nov-2026/blob/main/week1/07-core-rust-concepts-in-practice.md#concept-derive-attributes)

- `#[derive(Debug, Clone, PartialEq)]`
- generates code to do work
- `Debug` -- enables printing with `{:?}`
- `Clone` -- allows creating copies
- `PartialEq` -- enables `==` comparison

### Tests

- tests are placed inline at the bottom of the implementation code that they test
- `#[cfg(test)]` -- Rust attribute that is included when the test configuration is active
- `use super::*;` -- brings in the various symbols in this file into scope for tests
- `#[test]` -- annotates the function as a test method
- `assert!()` and `assert_eq!()` are macros

## Weekly Checklist

### Week 1 Checklis

#### Development Environment Setup

- [x] Install Rust toolchain (`rustup`, `cargo`)
- [x] Configure IDE/editor with Rust support (rust-analyzer recommended)
- [ ] Create your GitHub repository and invite your coach
- [ ] You'll be invited to Jim's Rust Never Sleeps Slack community, feel free to introduce yourself there

#### Technical Milestones

- [ ] Complete Cargo project setup
- [ ] Implement `Token` enum with all JSON types
- [ ] Build `tokenize` function with pattern matching
- [ ] Pass all provided tests using TDD approach
- [ ] Understand ownership and borrowing in context

#### Collaboration & Process

- [ ] Attend Week 1 group call
- [ ] Complete individual mindmap exercise
  - [ ] Rust ownership model
  - [ ] JSON tokenization process
- [ ] Set up Git workflow (branching, commits, PR process)
- [ ] Create and maintain a wins file
- [ ] Engage with supplementary AI pair programming tools
