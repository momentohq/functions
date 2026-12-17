#!/usr/bin/env bash
# Each published crate carries its own copy of the WIT it binds, because a crates.io package
# can't reach files outside its directory. wit-next/ is the source of truth (a copy of mr2rs
# shared/functions/functions/wit-next). Fails if a copy drifted; --fix overwrites the copies.
set -euo pipefail
cd "$(dirname "$0")/.."
fix=false; [[ "${1:-}" == "--fix" ]] && fix=true
status=0
while IFS= read -r copy; do
    name=$(basename "$copy" .wit)
    source="wit-next/deps/$name/$name.wit"
    if [[ ! -f "$source" ]]; then echo "no wit-next source for $copy (expected $source)"; status=1
    elif ! cmp -s "$copy" "$source"; then
        if $fix; then cp "$source" "$copy"; echo "updated $copy"
        else echo "$copy differs from $source"; status=1; fi
    fi
done < <(git ls-files --cached --others --exclude-standard -- '*/wit/*.wit' | grep -v '^wit-next/' | sort -u)
exit $status
