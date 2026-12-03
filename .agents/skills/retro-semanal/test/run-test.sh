#!/bin/sh
# Checks cifras.sql against fixture.sql, through run.sh as the retro calls it.
# The expected numbers are worked out by hand from the fixture:
# - T-2 costs 5 + 1.25 (itself) + 0.75 (its review T-3) + 2 (its plan T-1) = 9;
#   T-5 costs 4; median of merged PRs (4, 9) = 6.5.
# - Cycle: T-2 from its plan's creation (B) to merge (B + 3.5 h) = 3.5 h;
#   T-5 from creation to merge = 2 h; median = 2.75 h.
# - Acceptance: T-2 and T-5 merged out of T-2, T-4 and T-5 = 66.7 %.
# - Intervention: T-2 has a thread reply on its plan and a later message (the
#   ask "14"); T-5 has only its filing ask, which does not count = 50 %.
# - T-4 was started twice: once on one model, then on a stronger one.
# - An empty period gives empty numbers, never 0.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT INT TERM
sqlite3 "$scratch/fixture.db" < "$here/fixture.sql"

out=$("$here/../run.sh" T 1796320000000 1796406400000 "$scratch/fixture.db")
empty=$("$here/../run.sh" T 1790000000000 1790086400000 "$scratch/fixture.db")

fail=0
expect() { # name, actual, expected
  if [ "$2" = "$3" ]; then echo "ok   $1"; else
    echo "FAIL $1"; echo "  expected: $3"; echo "  actual:   $2"; fail=1; fi
}
line() { printf '%s\n' "$1" | grep "^$2|" | sort; }

expect "summary" "$(line "$out" summary)" \
  "summary|6.5|2|2.75|2|66.7|3|50.0|2"
expect "pr rows" "$(line "$out" pr)" \
"pr|T-2|Build|1|merged|9.0|0|3.5|0.5|1.0|1.0|2
pr|T-4|Dropped|0|dropped|3.0|1||0.0|1.0||1
pr|T-5|Clean|1|merged|4.0|0|2.0|0.5|0.5|1.0|0"
expect "interventions" "$(line "$out" intervention | cut -d'|' -f2-5)" \
"T-2|T-1|1796321800000|steered
T-2|T-2|1796327200000|ask
T-4|T-4|1796340000000|interrupted"
expect "tasks" "$(line "$out" task | cut -d'|' -f2,4-8)" \
"T-1|answered|0|1|0|0
T-2|merged|0|1|1|0
T-3|answered|0|0|0|0
T-4|dropped|1|1|0|2
T-5|merged|0|0|0|0"
expect "empty period" "$(line "$empty" summary)" "summary||0||0||0||0"
exit $fail
