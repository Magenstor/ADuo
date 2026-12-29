#!/bin/sh
set -eu

LIMIT_SECONDS=180

hide_element_paths() { sed 's/,"path":\[[^]]*\]//g'; }

name=${1:?a short name for the evidence folder, e.g. save-expense}
case $name in *[!A-Za-z0-9_-]*) echo "use only letters, digits, - and _ in the name" >&2; exit 2 ;; esac
here=$(cd "$(dirname "$0")" && pwd -P)
cd "$here/../../../.."

cargo build --quiet --locked -p app --features driver --target-dir target

mkdir -p target/verify-aduo
out=$(mktemp -d "$PWD/target/verify-aduo/$name-$(date +%H%M%S)-XXXX")
scratch=$(cd "$(mktemp -d)" && pwd -P)
trap 'rm -rf "$scratch"' EXIT
mkdir "$scratch/home" "$scratch/tmp" "$scratch/bin"
cp target/debug/app "$scratch/bin/app"
grep -Ev '^[[:space:]]*(#|$)' > "$out/commands.txt" || { echo "no commands on standard input" >&2; exit 2; }

# The driver records by piping frames to a program called ffmpeg.
if grep -q '^[[:space:]]*record' "$out/commands.txt"; then
    swiftc -O -o "$scratch/bin/ffmpeg" "$here/ffmpeg.swift"
fi

# macOS serves the real preferences and clipboard through cfprefsd and pasteboard, whatever HOME says.
# A development build reads its icons from the sources of the libraries, so those stay readable.
real_home=$(cd ~ && pwd -P)
libraries=$(cd "${CARGO_HOME:-$HOME/.cargo}/registry/src" && pwd -P)
sandbox="(version 1)(allow default)
(deny file-read-data file-write* (subpath \"$real_home\"))
(deny mach-lookup (global-name-prefix \"com.apple.cfprefsd.\") (global-name-prefix \"com.apple.pasteboard.\"))
(allow file-read-data (subpath \"$libraries\"))
(allow file-read-data file-write* (subpath \"$out\"))"

status=0
(cd "$out" && exec env -i HOME="$scratch/home" CFFIXED_USER_HOME="$scratch/home" \
    TMPDIR="$scratch/tmp" PATH="$scratch/bin:/usr/bin:/bin" GPUI_KIT_DRIVER=stdin \
    perl -e 'alarm shift; exec @ARGV or die "cannot start the app: $!\n"' "$LIMIT_SECONDS" \
    sandbox-exec -p "$sandbox" "$scratch/bin/app" \
    < commands.txt > replies.txt 2> log.txt) || status=$?

paste -d '\n' "$out/commands.txt" "$out/replies.txt" |
    hide_element_paths | sed 's/^{/  {/' | tee "$out/transcript.txt"
echo "--- app log"
cat "$out/log.txt"
echo "--- evidence: $out"

sent=$(($(wc -l < "$out/commands.txt")))
answered=$(($(wc -l < "$out/replies.txt")))
if [ "$status" -eq 142 ]; then echo "FAILED: killed after $LIMIT_SECONDS seconds" >&2; exit 1; fi
if [ "$status" -ne 0 ]; then echo "FAILED: a command failed or the app crashed (exit $status)" >&2; exit 1; fi
if [ "$sent" -ne "$answered" ]; then echo "FAILED: $answered replies to $sent commands" >&2; exit 1; fi
if grep -q 'panicked at' "$out/log.txt"; then echo "FAILED: the app panicked, see the log" >&2; exit 1; fi
echo "Every command ran and the app has closed. Now compare the replies with what you expected."
