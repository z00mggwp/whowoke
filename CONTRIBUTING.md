# Contributing

`cargo test` and `cargo clippy --all-targets -- -D warnings` must pass.

- `src/cause.rs` decides what a number or text in an event means. A wrong or missing cause is fixed there.
- `src/report.rs` holds the sentences. A new language is one more value in `Lang`.
- `src/windows.rs` is the only file that talks to Windows. It only reads, and it should stay so.

If a cause is wrong on your computer, open an issue with the event as XML. Remove the name of the computer from it first.
