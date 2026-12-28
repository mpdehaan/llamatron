#!/bin/sh
# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later

# What it does: remove the builds in src/target/ that a newer build of the same thing replaced, keeping the newest of
# each, however old: a dependency built once and never changed stays.
#
# The Mac app's builds, in src/target/app/, are pruned too.
#
# Cargo keeps each compiled unit in a folder of its own, <profile>/build/<package>/<hash>/, and never removes one: a
# change to a crate's dependencies makes a new unit beside the old. A unit's fingerprint records what it is (its
# compiler, features, target, profile and source) and what it was built from (its dependencies, each by its unit's
# hash). A crate is built more than once at a time, against other builds of its dependencies, where two commands turn
# on different features across the crates they build (the check's, a record's, the landing's), so what a unit was
# built from is part of what it is: of two units alike in every field, the older is stale. A unit built from a unit
# found stale, or from one no longer there, is stale too, repeating until no more are found, so that the old builds of
# a crate take those of every crate built from them with them. A build script's run is never removed: two current runs can match in every field, and
# each is a few kilobytes. Incremental caches, kept per crate in <profile>/incremental/<crate>-<hash>/, are kept as many
# for each crate as it has units, the newest.
#
#     sh development/scripts/prune_builds.sh [--dry-run]
#
# It needs jq, which sh setup.sh installs.

set -eu
# Run from the top folder, the one above this script's folder's, wherever it is started from.
cd "$(dirname "$0")/../.."

TARGET='src/target'
DRY_RUN='no'
if [ "${1:-}" = '--dry-run' ]; then
    DRY_RUN='yes'
fi
if ! command -v jq >/dev/null 2>&1; then
    echo 'prune: needs jq; run sh setup.sh, which installs it' >&2
    exit 1
fi
TAB="$(printf '\t')"
mkdir -p scratch
work=$(mktemp -d scratch/prune.XXXXXX)
trap 'rm -rf "$work"' EXIT

# Every file under a folder with its modification time and size, a line each: time, size, path. macOS's stat and
# Linux's GNU stat ask for these differently; the Mac's form is the one tested here, the other is what GNU systems take.
if stat -f %m . >/dev/null 2>&1; then
    STAT_FORMAT='-f'
    STAT_FIELDS="%m$TAB%z$TAB%N"
else
    STAT_FORMAT='-c'
    STAT_FIELDS="%Y$TAB%s$TAB%n"
fi
files_of() {
    find "$1" -type f -exec stat "$STAT_FORMAT" "$STAT_FIELDS" {} +
}

# Each folder of a given depth below a top folder: its newest file's time and its files' bytes, from files_of.
# A folder with no files has no line, and so is never removed.
folder_times() {
    files_of "$1" | awk -F "$TAB" -v top="$1/" -v depth="$2" '{
        rest = substr($3, length(top) + 1)
        count = split(rest, parts, "/")
        if (count <= depth) next
        folder = top parts[1]
        for (i = 2; i <= depth; i++) folder = folder "/" parts[i]
        if ($1 > newest[folder]) newest[folder] = $1
        bytes[folder] += $2
    } END { for (folder in newest) print folder "\t" newest[folder] "\t" bytes[folder] }'
}

removed=0
freed=0
for profile in "$TARGET"/*/ "$TARGET"/app/*/; do
    profile=${profile%/}
    [ -d "$profile/build" ] || continue
    folder_times "$profile/build" 2 > "$work/units"
    # Each fingerprint: its file, what it records of the unit, its dependencies, and their units' hashes.
    find "$profile/build" -path '*/fingerprint/*.json' -print0 \
        | xargs -0 jq -r 'input_filename as $file
            | [$file, ([.rustc, .features, .target, .profile, .path] | tojson), (.deps | tojson),
                ([.deps[] | .[3] | tostring] | join(" "))] | @tsv' \
        > "$work/fingerprints" 2>/dev/null || true
    # Each fingerprint's own hash, a line each in the same order, as its dependents name it: the file beside it without
    # .json holds the number's 16 hexadecimal digits lowest byte first, and printf reads it whole, which awk cannot.
    awk -F "$TAB" '{
        file = $1; sub(/\.json$/, "", file)
        hex = ""; getline hex < file; close(file)
        if (length(hex) != 16) hex = "0000000000000000"
        number = ""; for (i = 15; i >= 1; i -= 2) number = number substr(hex, i, 2)
        print "0x" number
    }' "$work/fingerprints" | xargs printf '%u\n' > "$work/hashes"
    # What each unit is, on one line beside its newest time, its bytes, its folder, its names, its hashes and its
    # dependencies' hashes; a unit holding a build script's run is left out, and so kept.
    awk -F "$TAB" -v units="$work/units" -v hashes="$work/hashes" '
        BEGIN { while ((getline line < units) > 0) { split(line, field, "\t"); newest[field[1]] = field[2]; bytes[field[1]] = field[3] } }
        {
            getline hash < hashes
            count = split($1, parts, "/")
            name = parts[count]; sub(/\.json$/, "", name)
            unit = parts[1]; for (i = 2; i <= count - 2; i++) unit = unit "/" parts[i]
            if (name ~ /^run-build-script/) { skipped[unit] = 1; next }
            identity[unit] = identity[unit] name " " $2 " " $3 ";"
            own[unit] = own[unit] hash " "
            built_from[unit] = built_from[unit] $4 " "
            gsub(/-/, "_", name)
            names[unit] = names[unit] name " "
        }
        END {
            for (unit in identity) if (!(unit in skipped) && (unit in newest))
                print identity[unit] "\t" newest[unit] "\t" bytes[unit] "\t" unit "\t" names[unit] "\t" own[unit] "\t" built_from[unit]
        }
    ' "$work/fingerprints" | sort -t "$TAB" -k1,1 -k2,2nr > "$work/identities"
    # The newest unit of each identity is kept, every older one is stale, and so is every unit built from a stale unit or
    # from one no longer there, until no more are found; each kept unit's names are counted for the caches.
    awk -F "$TAB" -v stale="$work/stale" -v kept="$work/kept" -v hashes="$work/hashes" '
        BEGIN { while ((getline hash < hashes) > 0) present[hash] = 1 }
        {
            units++; line[units] = $0; count = split($7, deps, " ")
            for (i = 1; i <= count; i++) { from[units, i] = deps[i]; if (!(deps[i] in present)) is_stale[units] = 1 }
            dep_count[units] = count
            if ($1 == last) is_stale[units] = 1
            last = $1
        }
        END {
            do {
                found = 0
                for (unit = 1; unit <= units; unit++) if (is_stale[unit]) {
                    split(line[unit], field, "\t"); count = split(field[6], own, " ")
                    for (i = 1; i <= count; i++) stale_hash[own[i]] = 1
                }
                for (unit = 1; unit <= units; unit++) if (!is_stale[unit])
                    for (i = 1; i <= dep_count[unit]; i++) if (from[unit, i] in stale_hash) { is_stale[unit] = 1; found = 1; break }
            } while (found)
            for (unit = 1; unit <= units; unit++) {
                split(line[unit], field, "\t")
                if (is_stale[unit]) { print field[3] "\t" field[4] > stale; continue }
                count = split(field[5], names, " "); for (i = 1; i <= count; i++) print names[i] > kept
            }
        }
    ' "$work/identities"
    touch "$work/stale" "$work/kept"
    # Each crate keeps as many incremental caches as it has kept units, at least one, the newest; a unit counts for
    # every crate its name ends with, which keeps more caches and never fewer.
    if [ -d "$profile/incremental" ]; then
        folder_times "$profile/incremental" 1 | awk -F "$TAB" '{
            name = $1; sub(/.*\//, "", name); sub(/-[^-]*$/, "", name)
            print name "\t" $2 "\t" $3 "\t" $1
        }' | sort -t "$TAB" -k1,1 -k2,2nr | awk -F "$TAB" -v kept="$work/kept" '
            BEGIN { while ((getline name < kept) > 0) names[++count] = name }
            $1 != crate {
                crate = $1; seen = 0; units = 0
                for (i = 1; i <= count; i++) if (substr(names[i], length(names[i]) - length(crate)) == "_" crate) units++
                if (units < 1) units = 1
            }
            { seen++; if (seen > units) print $3 "\t" $4 }
        ' >> "$work/stale"
    fi
    while IFS="$TAB" read -r bytes path; do
        [ -n "$path" ] || continue
        freed=$((freed + bytes))
        removed=$((removed + 1))
        if [ "$DRY_RUN" = 'yes' ]; then
            echo "would remove ${path#"$TARGET"/}"
        else
            rm -rf "$path"
        fi
    done < "$work/stale"
    rm -f "$work/stale" "$work/kept"
done
verb='freed'
if [ "$DRY_RUN" = 'yes' ]; then
    verb='would free'
fi
echo "prune: $removed replaced builds, $verb $(awk -v bytes="$freed" 'BEGIN { printf "%.1f", bytes / 1e9 }') GB"
