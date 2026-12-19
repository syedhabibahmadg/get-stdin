# get-stdin-port

Dependency-free Rust port of [get-stdin 10.0.0](https://github.com/sindresorhus/get-stdin/tree/067e56147c81b4b9fe01f84d516807cbe8a0d920).

Call `get_stdin(false)` for text or `get_stdin_bytes(false)` for raw bytes.
Pass true to allow reading from a terminal. Reads are synchronous and consume
input through EOF. For custom input, use `read_text` or `read_bytes` with an
implementor of Rust's `Read` trait and supply its terminal status.

Run `cargo test --locked --offline`. The original MIT license is in [LICENSE](LICENSE).
