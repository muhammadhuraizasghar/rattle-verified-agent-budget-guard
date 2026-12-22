# Contributing

Issues and pull requests are welcome for personal/non-commercial
use under the project license.

- Run `cargo test` and `cargo run -- check` before opening a PR.
- New behaviour needs a contract clause first: state the
  `requires`/`ensures` in `rattle/src/lib.rt`, restate it in the
  Rust module header, then implement and test it.
- Never weaken a contract to make a test or proof pass; if a
  clause is wrong, say so in the PR description.
- Keep the crate dependency-free unless there is a strong reason.
