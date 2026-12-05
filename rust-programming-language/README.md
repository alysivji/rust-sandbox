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

# build executible -- also updates deps
cargo build

# compile it for release with optimizations
cargo build --release

# build + run (watch for file changes and re-executes)
cargo run

# checks if code can compile
cargo check

# build docs and open in browser
cargo doc --open
```

- `Cargo.toml` is the main configuration language
- **crates** -- packges of code

### 2. Programming a Guessing Game

- standard library -- https://doc.rust-lang.org/std/index.html
  - prelude (import statement) -- https://doc.rust-lang.org/std/prelude/index.html
- `::` -- associated function
- `&` -- indicates a reference
  - a way of letting multiple parts of your code access one piece of data without n eeding to copy that data into memory multiple times
  - references are immutable by default
- `Result` is an enumeration that is used to encode error-handling information
  - if `Result` is an `Err` value, `expect` method will cause the program to crash and display the message
    - if `Result` is an `Ok` value, `expect` will will return the value `Ok` is holding
- `{}` in `println!` is string templating
- Rust package registry: https://crates.io/
- `Cargo.lock` ensures we have reproducible builds
- `match` does pattern matching
- `parse` converts strings to another type, it will convert it to the type defined when the variable is declared
- switch from an `except` to a `match` to handle the error
- `_` is a catch-all value

## 3. Common Programming Concepts

### Variables and Mutability

- variables are immutable, but you can make them mutable
  - `let mut x = 5` to make a variable mutable
  - `let` can only be used in a function
  - you can declare a variable and then assign things to it
- constants are values that are bound to a name and not allowed to change
  - can be decalred in any scope, including global scope
  - naming convention is to use all uppercase with underscores between words
  - `const THREE_HOURS_IN_SECONDS: u32 = 60 * 60 * 3`
  - valid for the entire time a program runs, within the scope in which they were declared
- shadowing -- declaring a new variable with the same name as a previous variable
  - first variable is "shadowed" by the second
  - have to use `let` to reassign the variable and have the variable be immutable after the transformation is completed
  - we're create a new variable, not mutating an existing variable
  - shadowed variable can be a different type

### Data Types

- every value in Rust is of a certain `data type`
- Rust is a `statically typed` language, which means that it needs to know the types of all variables at compile time

#### Scaler Types

- represents a single value
- 4 primary sclar types
  - integers -- number without a factional component
    - can be signed or unsigned
    - `integer overflow` occurs when you try to use a value greater than the length of bits allow
    - Rust doesn't include checks for integer overflows in `release` mode, it performs two's complement wrapping
      - to explicitly handle the possibility of overflow, you can:
        - wrap using `wrapping_*` methods
        - return `None` with the `checked_*` methods
        - return value and boolean indicating overflow with `overflowing_*` methods
        - saturate at min / max using `saturating_*` methods
  - floating point numbers -- nubmers with decimal points
    - two types: `f32` and `f64`
    - default type is f64 as it is the same speed as f32 with more precision
    - represented according to the IEEE-754 standard
  - Booleans -- two possible values `true` and `false`
    - `bool` type
    - one byte in size
  - characters -- primitive alphabetic type
    - `char` type

#### Compound Types

- group multiple values into one type: tuples and arrays
- tuples -- number of values of different types into a single type
  - have a fixed length
  - `let tup: (i32, f64, u8) = (500, 6.4, 1);`
  - can destructure a tuple into parts
  - `x.0` gets the 0th element of the tuple `x`
  - `unit` -- tuple without any values, i.e. `()`
- array -- every element has the same type
  - arrays in Rust are of fied length
  - `let a: [i32; 5] = [1, 2, 3, 4, 5];`
  - allocates data on the stack
  - the `vector` collection type grows and shrinks
  - `let a = [3; 5];` == `let a = [3, 3, 3, 3, 3]`
  - `a[0]` gets the 0th element of the array `a`
  - invalid array element access compiles fine, but results in a runtime error, i.e. panic
    - this is HUGE, we can't have invalid memory access

### Functions

- `fn` declares new functions
- `snake_case` is the conventional stype for functions and variable names
- can define functions before or after, jus tneed to be in a scope the caller can see
- `parameters` -- special values that are part of the function's signature
  - must always declare the type of each parmaeter
- `statements` -- instructions that perform some action and do not return a value
  - `let x = (let y = 6);`
    - assignment does not return a value
- `expressiosn` -- evaluate to a resulant value
  `{ }` curly-brace block is an expression
  - `x + 1`
  - do not include ending semicolons
  - if you add a semicolon to the end of an expression, you turn it into a statement
- functions can return values -- need to declare a type
  - `fn five() -> i32`
  - return value of the fucntion is the value of the final expression in the function's body
  - return early using the `return` keyword

### Comments

- `//` single line comment
- `/* */` multi-line comment

### Control Flow

- `if` expression allows you to branch your code depending on conditions
  - `if number < 5 { } else { }`
  - condition must be boolean
  - `if` is an expression, you can put it on the right side of a `let` statement
- loops
  - `loop`
  - `while`
  - `for` -- for each loop!
    - `for number in (1..4)`
  - use `break` keyword to tell the program to stop executing the loop
    - you can return values from the break and assign them to a variable
  - `continue` is also a thing
  - loop label -- use this to define what you want to break if there are multiple loops

## 4. Understanding Ownership

- ownership is a set of rules that govern how a Rust program manages memory
- stack and heap are parts of memory available to code to use at runtime
  - stack is LIFO stack
    - data stored on the stack must have a known, fixed size
    - faster than the heap
    - when your code calls a function, values passed into the function and the function's local vars are pushed onto the stack, when the function is over the values are popped off
  - heap is not as organized
    - when you put data on the heap, you request a certain amount of space
    - memory allocator finds an empty spot in the heap and mark it as being in use, and returns a pointer
    - you can store pointers to the heap on the stack, as they are a fixed size
    - accessing data in the heap is generally slower since we have to follow a pointer

### Ownership Rules

- each value in Rust has an owner
- there can only be one owner at a time
- when the owner goes out of scope, the value will be dropped
  - scope is the range within a program for which an item is valid

### Memory and Ownership

- memory is returned once the variable that owns it goes out of scope
  - when it goes out of scope, Rust calls a function called `drop`
  - double clearing memory can cause issues so in rust if you assign a variable to another variable (variable is `move`-ed), the first variable might not be valid if its on the heap (as it has the pointer the block in memory)
- can "deep copy" a variable on the heap with `.clone`
- implement the `Copy` trait to allow your custom type to copy properly, but you can't implement it if you implement the `Drop` trait
  - if you copy, the ownership isn't transferred
- passing a value to a function has similar mechanics to assign value to a variable
  - when you pass a variable, you pass ownership and it's no longer valid in the place you move into the function
- assigning a value to another variable moves it
- when a variable that includes data on the heap goes out of scope, the value will be cleaned up by `drop` unless ownership of the data has been mvoed to another variable
- anything we pass into a fucntion, we'll need to pass it back in order to use it again, but this is where `references` are useful

### References and Borrowing

- reference is like a pointer in that we can use an address to follow it to where the data is stored
  - does NOT change ownership
- unlike a pointer, reference is guaranteed to point to a valid value for the life of that refernece
- `&` is how you use a reference
- `*` deferencing operator
- `borrowing` -- creating a reference
- references by default are immutable
  - functions are not able to change the value of something they are borrowing
- can have mutable referencee: `some_string: &mut String`
  - can't have multiple mutable references to the same data, as it might cause a data race

#### Data Race Conditions

- two or more pointers access the same data at the same time
- at least one of the poitners is being used to write to the data
- there's no mechniasm being used to synchronize access to the data

Rust won't compile programs with data race conditiosn

#### Rules of References

- at any given time, you can have either one mutable reference or any number of immutable references
- references must always be valid

### Slice Type

- slices lets you reference a contiguous sequence of elements in a collection
- slice is a kind of reference so it has NO ownership
- `string slice` is a refernece to a contiguous sequnce of elements of a String

## 5. Using Structs to Sturcture Related Data

https://doc.rust-lang.org/book/ch05-00-structs.html
