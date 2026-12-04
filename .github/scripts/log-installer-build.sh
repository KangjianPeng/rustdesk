#!/usr/bin/env bash
set -euo pipefail

retry_maven=false
if [[ ${1:-} == --retry-maven-429 ]]; then
    retry_maven=true
    shift
fi

log=$(mktemp)
trap 'rm -f "$log" "$log.clean"' EXIT
maven_429='https://repo\.maven\.apache\.org/maven2/.*Received status code 429'

for attempt in 1 2 3; do
    if "$@" 2>&1 | tee "$log"; then
        exit 0
    else
        status=$?
    fi

    sed -E $'s/\x1b\\[[0-9;]*[A-Za-z]//g' "$log" > "$log.clean"
    if [[ $retry_maven == true && $attempt -lt 3 ]] && grep -Eq "$maven_429" "$log.clean"; then
        delay=$((attempt * 30))
        echo "Maven Central returned HTTP 429; retrying in ${delay}s (attempt $((attempt + 1))/3)."
        sleep "$delay"
    else
        break
    fi
done

# Keep the missing symbols and their callers together in Apple linker errors.
diagnostics=$(awk '
        /^[[:space:]]*(ld: )?Undefined symbols for architecture / {
            block = $0
            remaining = 11
            next
        }
        /^[[:space:]]*(ld|clang):/ { remaining = 0 }
        remaining > 0 {
            block = block "\n" substr($0, 1, 400)
            remaining--
        }
        END { print block }
    ' "$log.clean")
if [[ -z "$diagnostics" ]]; then
    # Preserve the source span and candidates following a rustc error such as E0034.
    diagnostics=$(awk '
        !remaining && /(^|[[:space:]])error\[E[0-9]+\]:/ { remaining = 20 }
        remaining && /(^|[[:space:]])INFO +(warning:|Compiled \[)/ { exit }
        remaining { print substr($0, 1, 400); if (--remaining == 0) exit }
    ' "$log.clean")
fi
if [[ -z "$diagnostics" && $retry_maven == true ]]; then
    diagnostics=$(MAVEN_429="$maven_429" awk '$0 ~ ENVIRON["MAVEN_429"] { print substr($0, 1, 400); if (++matches == 3) exit }' "$log.clean")
fi
if [[ -z "$diagnostics" ]]; then
    # Dioxus does not emit Actions annotations for Cargo or Gradle errors.
    diagnostics=$(awk '
        /(^|[[:space:]])INFO +Compiled \[/ { next }
        tolower($0) ~ /error|failed|undefined symbol|fatal|could not/ { print substr($0, 1, 400) }
    ' "$log.clean" | tail -n 12)
fi
diagnostics=${diagnostics:-Installer command failed with exit code $status. See the job log.}
diagnostics=${diagnostics//%/%25}
diagnostics=${diagnostics//$'\r'/%0D}
diagnostics=${diagnostics//$'\n'/%0A}
printf '::error title=Installer build failed::%s\n' "$diagnostics"
exit "$status"
