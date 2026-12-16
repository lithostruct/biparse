# Biparse Guide Book

This folder contains the guide book for Biparse.

This book is hosted at [https://lithostruct.github.io/biparse].

## Note on `mdbook-rustdoc-links` and Rust 1.100.0

Changes to the cargo build directory structure has caused `mdbook-rustdoc-links` to fail on crates with transitive dependencies of the same name but different versions. See [associated GitHub Issue](https://github.com/tonywu6/mdbookkit/issues/38) for further details.

The `book.toml` arbitrarily pins the Rust toolchain used to `1.99.0` until this issue is resolved. In the future, this will be changed to the latest stable toolchain.

## Quick Start

To compile this book yourself, the following dependencies are used:
- `mdbook`.
- `mdbook-rustdoc-links`, which generates `rustdoc`-style links. Omitting this may cause certain links to break.

You may install these via [`Cargo`](https://doc.rust-lang.org/cargo/getting-started/installation.html):
```bash
cargo install mdbook
cargo install mdbook-rustdoc-links
```
It is recommended that you use [`cargo-binstall`](https://crates.io/crates/cargo-binstall) to speed up installation times.

To build, serve and open the book:
```bash
mdbook serve --open
```