#!/usr/bin/env bash
set -euo pipefail

# Check new files before they are staged, too.
git ls-files --cached --others --exclude-standard -z -- '*.rs' '*.sh' '*.ts' '*.js' '*.css' |
    (
        status=0
        while IFS= read -r -d '' path; do
            [[ -f $path ]] || continue
            lines=$(awk 'END { print NR }' "$path")
            if (( lines > 800 )); then
                echo "$path has $lines lines (limit 800)" >&2
                status=1
            fi
        done
        exit "$status"
    )
