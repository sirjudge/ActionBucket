# Description
2d platform fighter built with express permission of my friend ActionBucket for his likeness

# AI Disclosure

Using the 0rwx framework this repository is build using read only access where there is some AI usage to fix harder to resolve compiler/borrow checker logic but is not used to build out actual code beyond that. See the following website and YouTube video from No Boilerplate that explains this Disclosure in more full details.

[https://0rwx.com/](https://0rwx.com/)

[https://www.youtube.com/watch?v=E6-1u_savRs](https://www.youtube.com/watch?v=E6-1u_savRs)

# Building
## Prerequisites
### Install Rust Tool Chain
To install rust on linux or unix based systems use the command below. For other system types please see [rust-lang.org](https://rust-lang.org/tools/install/) for more information.
If on Linux or Unix type system. *Note: The following runs a script that I do not control so it it also recommended to read the script before execution but it is the official site.
```shell
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```
### Suggested Tools
- clippy, rust linter
[https://github.com/rust-lang/rust-clippy](https://github.com/rust-lang/)
```shell
rustup update
rustup component add clippy
```

Install 
## Project Building
```shell
# For normal build
cd gameSrc
cargo build

# Suggested clippy build
cargo clippy
```

# Running
```shell
cd gameSrc
cargo run
```
