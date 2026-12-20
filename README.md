# LeetCode

Solving and implementing solutions for LeetCode problems, in Rust.

Each problem is one module under `src/`, named by its LeetCode id (`p0001_two_sum.rs`). A module
holds the problem text, a `Solution` with LeetCode's method signature, and tests built from the
problem's examples. The earlier Java solutions are in the git history.

| Command | What it does |
|---|---|
| `cargo test` | Run every problem's tests |
| `cargo test p0001` | Run one problem's tests |
| `cargo clippy --all-targets -- -D warnings` | Lint |
| `cargo fmt` | Format |
