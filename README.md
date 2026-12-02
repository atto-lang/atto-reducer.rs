# Reduce line fixtures against a failure marker

Minimize a line-oriented fixture while preserving a declared substring predicate. Remove chunks, then shrink the window until removing any one remaining line would lose the marker.

## Input

Pass a nonempty literal marker and pipe the source fixture to stdin. The initial input must contain the marker.

## Run

```sh
cargo run --locked -- FAIL < examples/input.txt
```

Expected stdout:

```text
FAIL check 17
```

Run the tests with `cargo test --locked`.

## Current scope

The predicate is a literal substring on a UTF-8 fixture. Integration with compiler or test subprocesses is future work.

This project covers the scope proposed under `atto-minimize.rs`.

## Input limits

Standard input is limited to 1 MiB.

Reduction stops with an error if testing candidate removals exceeds the 64 MiB work budget.
