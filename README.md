# Rust Programming Language, The

[Book](https://rust-book.cs.brown.edu/title-page.html)

## 1. Getting Started

- `rustup` version manager

```rust
// first code that runs in every executable Rust program
fn main() {

}
```

- `println!` calls a Rust macro
  - `!` -- calling a macro
  - Rust macros are a way to write code that generates code to extend Rust syntax

### Cargo

- Cargo is Rust's build system and package managera
- expects source files to live in `src`

```bash
# creating a new project
cargo new hello_cargo

# initialize cargo in an existing project
cargo init

# build executible
cargo build
# compile it for release with optimizations
cargo build --release

# build + run (watch for file changes and re-executes)
cargo run

# checks if code can compile
cargo check
```

- `Cargo.toml` is the main configuration language
- **crates** -- packges of code
