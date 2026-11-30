# OpenViacam Rust crates

This folder has the new software of OpenViacam (Part B of the plan). It is a
Cargo workspace. Step B1 has three crates. They hold logic only. They do not
use a camera, a window or the mouse.

| Crate | What it does |
|---|---|
| `openviacam-filter` | One Euro filter (for jitter) and a tremor dead zone. New code. |
| `openviacam-pointer` | Pointer feel: speed, acceleration, smoothness, easy stop, working area, wrap. A port of the C++ code. |
| `openviacam-dwell` | Dwell click state machine. A port of the C++ code. |

## Rules

- A port must give the same results as the C++ code in `src/` and `wxutil/`.
  The C++ program is the reference, also where it looks wrong. A comment that
  starts with `ODD:` marks each place where the C++ behaviour is strange and
  the port copies it. Do not "fix" an `ODD:` place without a decision in
  `docs/fork/DECISIONS.md`.
- Time is an input. No crate reads a clock.
- No crate makes a system call.
- Each file starts with the GPL-3.0-or-later header. A ported file also names
  the original file and its author.
- Use the latest stable Rust. The workspace uses edition 2024.

## Run the checks

Run these commands in this folder:

```
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

The same three commands run on GitHub in `.github/workflows/rust.yml`.

Each test of a port has a comment with the hand calculation from the C++
formulas. If you change a port, check that calculation first.
