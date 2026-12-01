# Description
2d platform fighter built with express permission of my friend ActionBucket for his likeness

# AI Disclosure

Using the 0rwx framework this repository is build using read only access where there is some AI usage to fix harder to resolve compiler/borrow checker logic but is not used to build out actual code beyond that. See the following website and YouTube video from No Boilerplate that explains this Disclosure in more full details.

[https://0rwx.com/](https://0rwx.com/)

[https://www.youtube.com/watch?v=E6-1u_savRs](https://www.youtube.com/watch?v=E6-1u_savRs)

# Building
## Prerequisites
To install rust on linux or unix based systems use the command below. For other system types please see [rust-lang.org](https://rust-lang.org/tools/install/](https://rust-lang.org/tools/install/) for more information.

If on Linux or Unix type system
```shell
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

## Project Building
```shell
cd gameSrc
cargo build
```

