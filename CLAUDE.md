# CLAUDE.md

## What this is

A personal collection of LeetCode solutions in Rust: one Cargo library crate, no dependencies.
The earlier Java solutions live in the git history.

## Layout

- `src/pNNNN_<slug>.rs`: one module per problem, numbered by LeetCode id and zero padded to four
  digits (`p0001_two_sum.rs`). Each module has:
  - the problem statement as a `//!` doc comment inside a `text` code block (so rustdoc does not
    run it as a doctest),
  - `pub struct Solution;` with an `impl` using LeetCode's Rust signature,
  - a `#[cfg(test)]` module whose tests come from the problem's examples.
- `src/list.rs`: LeetCode's `ListNode` plus `from_vec` and `to_vec` test helpers.
- `src/lib.rs`: declares every module, in id order.

## Gate

`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`. CI runs the same.

## Adding a problem

Add `src/pNNNN_<slug>.rs` in the shape above, declare it in `src/lib.rs` in id order, and include
every example from the problem text as an assertion.
