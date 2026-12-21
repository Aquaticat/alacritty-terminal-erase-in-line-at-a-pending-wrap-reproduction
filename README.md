# alacritty_terminal erase-in-line at a pending wrap reproduction

This repository reproduces, for a report to the
[alacritty/alacritty](https://github.com/alacritty/alacritty) issue tracker,
how `alacritty_terminal` 0.26.0 handles erase-in-line (`CSI K`,
default parameter 0) after a row as wide as the terminal.

DEC STD 070 D.6.1 says ERASE IN LINE resets the Last Column Flag,
so the next printable character starts at the cursor's column instead of
wrapping to the next row.
With DECAWM set, printing into the last column leaves the wrap pending;
a following `CSI K` should clear it.

In `alacritty_terminal` 0.26.0, `clear_line` returns early for a right erase
while `input_needs_wrap` is set
(`alacritty_terminal/src/term/mod.rs:1642-1646` at commit
`94e7c8874e526b1e67b349d9ba30ddf81669119e`),
so both the last cell and the pending wrap stay.
After `123456789012345678901234`, `CSI K`, and `X`,
row 0 stays `123456789012345678901234` and `X` wraps to row 1.

The crate is pinned to `=0.26.0` in `Cargo.toml` and `Cargo.lock`,
its crates.io checksum is verified in the workflow,
and the Rust toolchain is pinned to `1.100.1`.

## Expected result

- The control step, a short row followed by `CSI K` and `X`, passes.
- The asserting step,
  `Assert erase-in-line at a pending wrap lets X replace the last cell`,
  fails with row 0 still holding the old last cell and `X` on row 1,
  so a red run reproduces the problem.

The reproduction was prepared with agent assistance.
