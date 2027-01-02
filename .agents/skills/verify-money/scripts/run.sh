#!/bin/sh
set -eu

KANI=0.69.0
CHECKS_AT_ONCE=4
LIMIT_PER_CHECK=300s

here=$(cd "$(dirname "$0")" && pwd -P)
cd "$here/../../../.."

if ! cargo install --list | grep -q "^kani-verifier v$KANI:" ||
    ! [ -x "${KANI_HOME:-$HOME/.kani}/kani-$KANI/bin/kani-driver" ]; then
    echo "Kani $KANI is not installed. Ask the user before you install it: see SKILL.md, Install." >&2
    exit 2
fi

out=target/verify-money
mkdir -p "$out"
kani() {
    cargo kani -p money --output-format terse -Z unstable-options --harness-timeout "$LIMIT_PER_CHECK" "$@"
}

build_explain() {
    cargo build --quiet --locked -p money --lib --target-dir target || return 1
    set -- target/debug/deps target/debug/build/*/*/out
    for folder in "$@"; do set -- "$@" -L "dependency=$folder"; shift; done
    rustc --edition 2024 --out-dir "$out" "$@" --extern money=target/debug/libmoney.rlib "$here/explain.rs"
}

started=$(date +%s)
status=0
kani -j "$CHECKS_AT_ONCE" > "$out/log.txt" 2>&1 || status=$?
summary=$(grep '^Complete - ' "$out/log.txt" || true)

if [ "$status" -eq 0 ]; then
    case $summary in
        "Complete - "[1-9]*" 0 failures, "*) ;;
        *) echo "FAILED: Kani checked nothing. Log: $out/log.txt" >&2; exit 1 ;;
    esac
    echo "PASSED in $(($(date +%s) - started)) seconds. $summary"
    echo "SKILL.md says which amounts and parts this covers, and which it does not."
    exit 0
fi

failed=$(sed -n 's/^Verification failed for - proofs:://p' "$out/log.txt")
if [ -z "$failed" ]; then
    tail -40 "$out/log.txt" >&2
    echo "FAILED: Kani did not finish. Log: $out/log.txt" >&2
    exit 1
fi
undecided=$(awk '{ thread = $2 }
    /Checking harness proofs::/ { sub(/.*proofs::/, ""); sub(/\.\.\..*/, ""); name[thread] = $0 }
    /timed out/ { print name[thread] }' "$out/log.txt")

explained=no
for check in $failed; do
    if printf '%s\n' "$undecided" | grep -qx "$check"; then
        echo "NOT DECIDED: $check took more than $LIMIT_PER_CHECK. This proves nothing, good or bad."
        continue
    fi
    echo "FAILED: $check"
    [ "$explained" = no ] || continue
    kani --exact --harness "proofs::$check" -Z concrete-playback --concrete-playback=print \
        > "$out/example.txt" 2>&1 || true
    values=$(awk '/let concrete_vals/ { on = 1; next } /^ *\];/ { if (on) exit } on && $1 == "//" { print $2 }' "$out/example.txt")
    if [ -z "$values" ]; then
        reason=$(sed -n 's/^Failed Checks: //p' "$out/example.txt" | sort -u)
        case $reason in
            *"unwinding assertion"*) echo "    No amount to show: the split gives more parts than were asked for, or unwind() in proofs.rs is too low." ;;
            "") echo "    NOT DECIDED: Kani stopped without a result. This proves nothing, good or bad." ;;
            *) echo "    No amount to show. Kani says: $reason" ;;
        esac
        continue
    fi
    explained=yes
    if build_explain; then
        printf '%s\n' "$values" | xargs "$out/explain" "$check" | sed 's/^/    /'
    else
        echo "    explain.rs did not build. The values that break it are: $(echo "$values" | xargs)"
    fi
done
echo "$summary Log: $out/log.txt"
exit 1
