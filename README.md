# Rust Learn

Some exercises and experiments while working through [The Rust Programming Language](https://doc.rust-lang.org/stable/book/). Some examples are intentionally small or unfinished. Commented code often shows an earlier version of an exercise.

## Run an example

Install [Rust and Cargo](https://rustup.rs/), then run these commands from the repository root:

```sh
# Search a poem for lines containing “nobody”
cargo run --manifest-path minigrep/Cargo.toml -- nobody minigrep/poem.txt

# Run the tests for the workspace example
cargo test --manifest-path add/Cargo.toml
```

Most directories are independent Cargo packages. `add/` is a workspace, and `hello_world/` uses `rustc` directly. There is no root Cargo workspace.

## Sources and licenses

Exercises include examples copied or adapted from [The Rust Programming Language](https://github.com/rust-lang/book) by Steve Klabnik and Carol Nichols, with contributions from the Rust community.

The book's examples are available under [MIT](notices/rust-book/LICENSE-MIT) or [Apache-2.0](notices/rust-book/LICENSE-APACHE), at your option. See the [upstream notice](notices/rust-book/COPYRIGHT). These notices apply to material from the book; they do not grant a separate license for original work.

`minigrep/poem.txt` contains Emily Dickinson’s “I’m Nobody! Who are you?” as used in the book’s command-line project.
