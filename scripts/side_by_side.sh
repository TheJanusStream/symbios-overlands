#!/usr/bin/env bash
# side_by_side.sh cargo test ...: the test programs that cargo runs one after another, run at the same time.
#
# cargo builds them and starts each through this script, its runner, in the folder and with the environment it always
# gives them. Here each is only noted down; when cargo is done, all of them run. A crate's tests still share one process,
# as under a bare `cargo test`, and that is what the gate wants of them (CLAUDE.md, rule 2).
#
# What they say comes out one program after another, in cargo's order. All of them run to their end, also when one fails.
set -u

if [ -n "${SIDE_BY_SIDE:-}" ]; then
    # As cargo's runner: "$@" is the program and its arguments.
    note=$SIDE_BY_SIDE/$(printf '%03d' "$(find "$SIDE_BY_SIDE" -mindepth 1 -maxdepth 1 | wc -l)")
    mkdir "$note" || exit 1
    pwd > "$note/folder" || exit 1
    printf '%s\0' "$@" > "$note/command" || exit 1
    env -u SIDE_BY_SIDE -u "$SIDE_BY_SIDE_RUNNER" -u SIDE_BY_SIDE_RUNNER -0 > "$note/environment" || exit 1
    exit 0
fi

self=$(cd "$(dirname "$0")" && pwd)/$(basename "$0")
notes=$(mktemp -d) || exit 2
trap 'rm -rf "$notes"' EXIT
host=$(rustc -vV | sed -n 's/^host: //p')
runner=CARGO_TARGET_$(printf '%s' "$host" | tr 'a-z.-' 'A-Z__')_RUNNER
env SIDE_BY_SIDE="$notes" SIDE_BY_SIDE_RUNNER="$runner" "$runner=$self" "$@" || exit

run() {
    local command environment
    mapfile -d '' -t command < "$1/command"
    mapfile -d '' -t environment < "$1/environment"
    cd "$(cat "$1/folder")" && exec env -i "${environment[@]}" "${command[@]}"
}
programs=() pids=()
for note in "$notes"/*/; do
    [ -d "$note" ] || continue
    run "$note" > "$note/said" 2>&1 &
    pids+=("$!") programs+=("$note")
done
if [ "${#programs[@]}" = 0 ]; then
    echo "side_by_side: cargo handed over no test program" >&2
    exit 1
fi
failed=0
for i in "${!programs[@]}"; do
    wait "${pids[$i]}"
    code=$?
    echo "side_by_side: $(tr '\0' ' ' < "${programs[$i]}/command")"
    cat "${programs[$i]}/said"
    if [ "$code" != 0 ]; then
        echo "side_by_side: FAILED with $code"
        failed=$((failed + 1))
    fi
done
echo "side_by_side: ${#programs[@]} programs, $failed failed"
[ "$failed" = 0 ]
