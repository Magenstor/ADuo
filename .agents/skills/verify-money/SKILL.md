---
name: verify-money
description: Prove with Kani that ADuo's `crates/money` never loses a cent, for every amount inside a stated limit and not only for examples. Use it after you change `Money`, `split`, `checked_add`, `checked_sub`, `checked_neg` or `proofs.rs`, after you change the Rust version, and when you add new arithmetic to `crates/money`.
---

# Verify money

One command checks the real code of `crates/money`:

```sh
just prove-money
```

It took 45 seconds on an M1 Mac with another build running. `just check` and the CI do not run it, so you must.

Run it when `git diff origin/main -- crates/money rust-toolchain.toml` shows a change in the arithmetic, in `proofs.rs` or in the Rust version. A change that only touches how amounts are read or written does not need it.

## What it proves

| Promise | If it breaks | Amounts | Parts | Check in `proofs.rs` |
|---|---|---|---|---|
| The parts of a split add up to the amount | Money appears or disappears | From −1.000.000,00 € to 1.000.000,00 € | Each number from 1 to 12 | `split_in_01_adds_up` to `split_in_12_adds_up` |
| Two parts differ by one cent at most, the larger ones go first, and none is missing | One part pays for the others | All | 1 to 12 | `split_is_even` |
| The first part of a split does not overflow | The app crashes | All | All, up to 4.294.967.295 | `split_never_overflows` |
| Adding, subtracting and changing the sign give the exact result, or the `Overflow` error if it does not fit | A wrong balance without a warning | All | | `add_`, `sub_` and `neg_is_exact_or_overflows` |

"All" means every value of an `i64`. "Proves" means that Kani examined every case in the row at once, not a sample.

## What it does not prove

- A split of more than 1.000.000,00 €, or in more than 12 parts, adds up.
- In more than 12 parts, the parts are even, in order and complete, and the ones after the first do not crash. For both gaps, the property tests in `tests.rs` try random amounts in up to 500 parts.
- Reading and writing amounts (`FromStr` and `Display`). The property tests cover them.
- Anything outside `crates/money`: balances, debts, the database or the screens.
- The program that Rust 1.101.0 builds. Kani reads the same source, but it compiles it with its own Rust, 1.102 beta.

The limits exist because of time. Kani needs seconds for each number of parts, and the time grows with the amount. If the app needs a larger split, raise `MOST_CENTS` or add a line to `split_adds_up!` in `proofs.rs`. For more than 12 parts, raise `MOST_PARTS` and both `unwind(13)` too: they must be the most parts plus one.

## Read the result

The last lines say one of these:

- **`PASSED`**, exit code 0. Every promise in the table holds.
- **`FAILED: <check>`**, exit code 1. The indented lines give an amount that breaks the promise. The script takes that amount from Kani and runs the real code with it in plain Rust:
  - **`The real code is WRONG here`**: it is a bug. Add the amount as a test in `crates/money/src/tests.rs`, see it fail, and fix the code. Never relax the check to make it pass.
  - **`The real code is RIGHT here`**: the mistake is in `proofs.rs`, or `explain.rs` does not check that promise. Read both before you change either.
  - **`No amount to show`**: Kani found a failure without an example. The usual cause is a split that gives more parts than were asked for.
- **`NOT DECIDED`**, exit code 1. The time ran out or Kani stopped, which says nothing about the code. Run it again with the Mac idle. If it repeats, the change made the calculation harder to prove. Tell the user before you lower a limit.
- **`FAILED: Kani did not finish`**, exit code 1. Usually the code does not compile. The script prints the end of the log.

Tell the user about a failure with the amount, the parts and what the code gave. Do not make them read the log.

## Change the code or the checks

- **New arithmetic in `crates/money`** needs its own `#[kani::proof]` in `proofs.rs`. Compare the result with an exact one in `i128`. Take the amount first and the parts second, because `explain.rs` reads them in that order. Add the operation to `explain.rs`.
- **A new or changed check must be seen failing.** Break the code it protects by hand, run the command, undo it, and look at `git diff`. To see the main check fail, change `Self(base + leftover.signum())` to `Self(base)` in `split`: the leftover cents disappear.
- **Coverage.** The checks were last compared with `crates/money/src/lib.rs` at commit `5f33d1f` of `main`. The code of this skill added only `mod proofs` to that file. If `git diff 5f33d1f -- crates/money/src/lib.rs` shows a change in an operation of the table, read `proofs.rs` against it. Write a newer commit of `main` here only after you do that.

## Install

The command needs exactly Kani 0.69.0 and never installs it. **Ask the user first.** It downloads about 240 MB, takes about 1,7 GB of disk and does not touch the Rust of this repository:

```sh
cargo install --locked kani-verifier --version 0.69.0
cargo kani setup
```

It goes to `~/.kani`, to `~/.rustup/toolchains/beta-2026-12-22-aarch64-apple-darwin` and to `kani` and `cargo-kani` in `~/.cargo/bin`. To remove it:

```sh
cargo uninstall kani-verifier
rustup toolchain uninstall beta-2026-12-22
rm -r ~/.kani
```

To change the version, edit `KANI` in `scripts/run.sh` and this section, and see a check fail again before you trust it.
