#!/bin/sh
# Prints the weekly retro's numbers, one header line and '|'-separated rows
# per result, for one project and period.
# Usage: run.sh PROJECT SINCE_MS UNTIL_MS [RECORD_DB]
# RECORD_DB defaults to Infinitary's record on macOS. It is never opened for
# writing: sqlite3 takes a consistent backup copy (safe while the app writes),
# the query runs on the copy, and the copy is deleted on exit.
set -eu

project=${1:?project key, e.g. ADUO}
since=${2:?period start, Unix milliseconds}
until=${3:?period end, Unix milliseconds}
record=${4:-"$HOME/Library/Application Support/infinitary/firstmate.db"}
here=$(cd "$(dirname "$0")" && pwd)

case $project in *[!A-Za-z0-9_-]*) echo "bad project key: $project" >&2; exit 2;; esac
case $since$until in *[!0-9]*) echo "since and until are Unix milliseconds" >&2; exit 2;; esac
[ -f "$record" ] || { echo "no Infinitary record at $record" >&2; exit 1; }

scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT INT TERM
sqlite3 "file:$record?mode=ro" ".backup '$scratch/record.db'"

sqlite3 -header -list \
  -cmd ".parameter set :project '$project'" \
  -cmd ".parameter set :since $since" \
  -cmd ".parameter set :until $until" \
  "$scratch/record.db" < "$here/cifras.sql"
