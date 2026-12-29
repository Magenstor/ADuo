# List the commands
default:
    @just --list

# Prepare a fresh clone: run the checks before every push
setup:
    git config core.hooksPath .githooks

# Format everything
fmt:
    cargo fmt --all

# Lint and test one crate while editing
quick crate="money":
    cargo clippy --locked -p {{crate}} --all-targets -- -D warnings
    cargo nextest run --locked -p {{crate}} --no-tests=pass

# Everything a change must pass
check: text code

# Format and spelling
text:
    cargo fmt --all --check
    typos

# Lint, build and test everything
code: layers
    cargo clippy --locked --workspace --all-targets -- -D warnings
    cargo nextest run --locked --workspace --no-tests=pass
    cargo test --locked --workspace --doc

# Vulnerable, abandoned or badly licensed libraries
deny:
    cargo deny --locked check

# Rules the compiler cannot see: no gpui in rules or data, strict lints in every model
[private]
layers:
    #!/bin/sh
    set -eu
    fail() { echo "error: $1" >&2; exit 1; }
    for crate in money storage; do
        tree=$(cargo tree --locked -p "$crate" --edges normal,build --prefix none --format "{lib}")
        case $tree in *gpui*) fail "$crate depends on gpui" ;; esac
    done
    pure=$(find crates -name model.rs -o -name store.rs -o -path '*/model/*.rs' -o -path '*/store/*.rs')
    for file in $pure; do
        if grep -Hn gpui "$file"; then fail "$file uses gpui"; fi
    done
    for file in $(find crates -name model.rs -o -path '*/model/mod.rs'); do
        for lint in arithmetic_side_effects disallowed_types float_arithmetic indexing_slicing integer_division_remainder_used; do
            grep -q "clippy::$lint" "$file" || fail "$file does not deny clippy::$lint (copy the list from crates/money/src/lib.rs)"
        done
    done
