# My Wins

> Keep track of your accomplishments in wins.md:
> - Technical breakthroughs
> - Concept understanding moments
> - Successful test implementations
> - Collaboration successes

## Week 1

- when I first implemented the lexer, I didn't use peekable and parsed each character at a time vs parsing tokens
  - it worked for strings, but was struggling for numbers
  - worked with ChatGPT to think thru the design and realized that it would be a lot easier to recognize the token type and parse the whole thing
- I remember hearing that lexers should use a state machine -- my initial implementation had a bunch of booleans to find out if we are parsing a string or number
  - when number didn't work, I moved to a recognize the token and dispatch the parsing to a separate function
  - feels like I don't need a state machine anymore -- might have to investigate if the state machine actually still does make sense
- Completed Advent of Code Day 1 and Day 2 part 1 using Rust
  - felt like I struggled a lot with the type system and borrowing -- read the first 4 chapters of the Rust Book and feel like I understand why I had to do things in a certain way
  - still need to read the Struct chapter so I can create abstractions I can use to solve puzzles in the way I expect -- i.e. hiding a lot of the implementation detail in an abstraction so the final code makes a lot more sense vs having to do a lot of imperative nonsense to get the answer
