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

## CLI contract

Standalone source invocation: `cargo run --locked -- MARKER < INPUT`. Minimizes line fixtures against a literal marker; compiler/test predicate execution is not supported by this documented scope. Input and work budgets remain as documented above. No qualified launcher route is established.

### Specification and qualification

Follow candidate v1 [command inventory](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/commands-v1.md), [dispatch](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/dispatch-v1.md), [Rust layout](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/repository-layout-v1.md), [distribution](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/cli-manifest-v1.md) and [conformance](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/conformance-v1.md). The [recovered command reference PR](https://github.com/atto-lang/atto-cli-spec.md/pull/6) is a separate draft inventory. Source invocation above is README evidence, not a complete parser audit or executed qualification. Component-specific arguments belong to the Rust component; document all options, defaults, input/output and exit contracts before release. A descriptor or a help response alone is not managed release admission; direct and launcher-mediated real operations require executed positive and negative fixtures. Unsupported/not-executed are not passes.
