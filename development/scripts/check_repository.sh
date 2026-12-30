#!/bin/sh
# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later

# What it does: check what the repository's files promise, in a few seconds, as the commit check's first step:
#
# - every tracked Rust, Python and shell file starts with llamatron's license header, below a #! line where it has one;
#   every shell script starts with #!/bin/sh and is named with underscores; and no folder whose name starts with a dot
#   is tracked but .claude/ and GitHub's .github/.
# - no crate of the program names a development tool's crate, so that nothing of a tool is built into llamatron.
# - every path a document names in backticks exists, so that a rename carries its documents with it; every chapter in
#   docs/ is linked from a row of the guide's tables; and every user script says what it does and has its section in
#   docs/USER_SCRIPTS.md.
# - docs/CREDITS.md names the version of FluidSynth that the llamatron app contains, and links that version's source.
# - CLAUDE.md stays under 4,000 words.
# - the commands that build, test and lint are in the makefiles and development/test_plan.yml: no target of Makefile.dev
#   tests or lints by a command of its own, and no script of development/scripts/ builds, tests or lints, but the build
#   for Intel of the program that runs plugins, which the test plan's step and the release's build both run.
# - every script of development/scripts/ is run by a target of a makefile or by another script, so that no script is
#   known only to the person who wrote it; and no script but setup.sh runs a target.
# - the release's packages (RELEASE_PACKAGES in Makefile) are built with no code of the tests in them.
# - every folder or file of scratch/ that code names is in development/made_paths.tsv, by which make clean, a merge and
#   the hook know what each is.
#
# It prints each problem on a line and fails where it prints any.

set -eu
# Run from the top folder, the one above this script's folder's, wherever it is started from.
cd "$(dirname "$0")/../.."

mkdir -p scratch/run
problems=$(mktemp scratch/run/repository.XXXXXX)
trap 'rm -f "$problems"' EXIT

# The license header and the scripts' first line, every file read in one pass; a file deleted but not yet committed is
# gone, and has none to read.
git ls-files '*.rs' '*.py' '*.sh' | while read -r file; do [ ! -e "$file" ] || printf '%s\0' "$file"; done | xargs -0 awk '
    FNR == 1 {
        comment = (FILENAME ~ /\.rs$/) ? "//" : "#"
        wanted[1] = comment " llamatron: a music program"
        wanted[2] = comment " Copyright (C) 2026  Michael DeHaan"
        wanted[3] = comment " SPDX-License-Identifier: GPL-3.0-or-later"
        offset = 0
        if ($0 ~ /^#!/) offset = 1
        if (FILENAME ~ /\.sh$/ && $0 != "#!/bin/sh") print FILENAME ": a script must start with #!/bin/sh"
    }
    FNR > offset && FNR <= offset + 3 && $0 != wanted[FNR - offset] { print FILENAME ": the license header is missing or wrong"; nextfile }
' >> "$problems"
git ls-files '*.sh' | awk -F / '$NF ~ /-/ { print $0 ": a script must be named with underscores" }' >> "$problems"
# A file deleted from the working tree, which its commit takes out, is no longer tracked.
{ git ls-files; git ls-files --deleted; } | sort | uniq -u | awk -F / '{ for (i = 1; i < NF; i++) if ($i ~ /^\./ && $i != ".claude" && $i != ".github") { print $0 ": no folder starting with a dot but .claude/ and .github/ is tracked"; break } }' >> "$problems"

# No crate of the program names a development tool's crate.
tools=$(for manifest in development/*/Cargo.toml; do
    sed -n 's/^name[[:space:]]*=[[:space:]]*"\([^"]*\)".*/\1/p' "$manifest" | head -1
done)
for manifest in src/*/Cargo.toml; do
    for tool in $tools; do
        if grep -qF "$tool" "$manifest"; then
            echo "$manifest: names the development tool $tool" >> "$problems"
        fi
    done
done

# Every path a document names in backticks exists. The synthesis notes name other projects' files, the worktrees are
# whole copies of the repository, and the research folder is kept on one computer only.
{
    echo CLAUDE.md
    echo README.md
    find docs development/developer_docs -name '*.md'
    find .claude -name '*.md' ! -path '*/synthesis/*' ! -path '*/worktrees/*' ! -path '*/research/*' ! -path '*/plans/*'
} | while read -r document; do
    grep -oE '`(src|test|development|user_scripts|examples|docs)/[A-Za-z0-9_./-]+\.(py|rs|toml|yml|svg|sh|md|mid|als|ly)`' "$document" \
        | tr -d '`' | sort -u | while read -r path; do
            [ -f "$path" ] || echo "$document: names $path, which does not exist"
        done
done >> "$problems"
# Every folder a rule, note or developer document names in backticks is named from the top folder, not in a short form
# that is a folder somewhere below it (CLAUDE.md, "Hard limits: paths and source control"). A crate's tests/ folder and
# a tables/ folder are meant for every such folder, and are named alone. A folder deleted since the last commit, whose
# files git still lists, is none.
generic_folders='tests tables'
folders=$(git ls-files | sed -n 's#/[^/]*$##p' | sort -u | while read -r folder; do
    if [ -d "$folder" ]; then echo "$folder"; fi
done)
{
    echo CLAUDE.md
    find .claude -name '*.md' ! -path '*/synthesis/*' ! -path '*/worktrees/*' ! -path '*/research/*' ! -path '*/plans/*'
    find development/developer_docs -name '*.md'
} | while read -r document; do
    grep -oE '`[A-Za-z0-9_.-]+(/[A-Za-z0-9_.-]+)*/`' "$document" | tr -d '`' | sort -u | while read -r named; do
        trimmed=${named%/}
        [ -d "$trimmed" ] && continue
        case " $generic_folders " in *" $trimmed "*) continue ;; esac
        if printf '%s\n' "$folders" | grep -q "/$trimmed\$"; then
            echo "$document: names the folder $named in a short form: name it from the top folder"
        fi
    done
done >> "$problems"
# CLAUDE.md stays under 4,000 words, counted as wc counts them.
most_rule_words=3999
rule_words=$(wc -w < CLAUDE.md)
if [ "$rule_words" -gt "$most_rule_words" ]; then
    echo "CLAUDE.md: $rule_words words, more than $most_rule_words: it stays under 4,000" >> "$problems"
fi
if ! grep -qE '`(src|development)/[A-Za-z0-9_./-]+\.(rs|sh|md)`' CLAUDE.md; then
    echo 'CLAUDE.md: names no path, so the paths check would check nothing' >> "$problems"
fi

# The commands that build, test and lint are in the makefiles and the test plan.
grep -rnE '(cargo|\$\(CARGO\)) (clippy|nextest|test)|cargo (build)' Makefile.dev development/scripts \
    | grep -vE '^development/scripts/build_intel_plugin_host\.sh:' \
    | sed 's/$/: a command that builds, tests or lints belongs in development\/test_plan.yml/' >> "$problems" || true

# Every script of development/scripts/ is run by a target or by another script, a comment that names it left out, and
# no script but setup.sh runs a target.
for script in development/scripts/*.sh; do
    grep -hvE '^[[:space:]]*#' Makefile Makefile.dev ./*.sh $(ls development/scripts/*.sh | grep -vxF "$script") \
        | grep -qF "$script" || echo "$script: no target of a makefile runs it, nor another script" >> "$problems"
done
grep -nE '^[^#]*(^|[;&|(]|then|else|do|if|!)[[:space:]]*make[[:space:]]' ./*.sh development/scripts/*.sh user_scripts/*.sh \
    | grep -v '^\./setup\.sh:' \
    | sed 's/$/: a script runs no target of a makefile: the target that runs it has what it needs as a prerequisite/' >> "$problems" || true

# Every folder or file directly in scratch/ that code names is in the list of what is made; a name at the end of a
# sentence has a full stop after it.
made_paths='development/made_paths.tsv'
git grep --untracked -oE 'scratch/[A-Za-z0-9_.-]+' -- '*.rs' '*.sh' '*.ts' '*.json' '*.toml' '*.yml' 'Makefile*' \
    | sed 's/\.$//' | sort -u | while IFS=: read -r file named; do
        cut -f 2 "$made_paths" | grep -qxF "$named" || echo "$file: names $named, which $made_paths does not list"
done >> "$problems"

# No code of the tests is in the release: cargo gives every crate the features that all the packages named together ask
# for, so that one package that asks for the tests' code would build it into llamatron.
release_packages=$(sed -n 's/^RELEASE_PACKAGES := //p' Makefile)
# Each package is a word of its own.
# shellcheck disable=SC2086
if ! release_features=$(PATH="$HOME/.cargo/bin:$PATH" cargo tree --manifest-path src/Cargo.toml $release_packages --edges normal,build,features 2>&1); then
    echo "Makefile: the features of the release's packages cannot be read: $release_features" >> "$problems"
elif printf '%s\n' "$release_features" | grep -E 'llamatron-[a-z-]+ feature "(testing|end-to-end)"' | sed 's/^[^a-z]*//; s/ (\*)$//' | sort -u | grep '.' > "$problems.tests"; then
    sed 's/$/: code of the tests, which RELEASE_PACKAGES in Makefile builds into llamatron/' "$problems.tests" >> "$problems"
fi
rm -f "$problems.tests"

# Every chapter in docs/ is linked from a row of the guide's tables.
grep '^|' docs/GUIDE.md > "$problems.rows"
(cd docs && find . -name '*.md' ! -path ./GUIDE.md | sed 's#^\./##') | while read -r chapter; do
    grep -qF "]($chapter)" "$problems.rows" || echo "docs/GUIDE.md: no table row links $chapter"
done >> "$problems"
rm -f "$problems.rows"

# Every user script says what it does, runs from a target of the Makefile, and has that target's section in
# docs/USER_SCRIPTS.md, since the documents show the make command.
for script in user_scripts/*.sh; do
    name=$(basename "$script")
    grep -qF '# What it does:' "$script" || echo "$script: must say what it does (# What it does:)" >> "$problems"
    target=$(awk -v script="user_scripts/$name" '/^[a-z-]+:/ { sub(/:.*/, ""); current = $0 } index($0, script) { print current; exit }' Makefile)
    if [ -z "$target" ]; then
        echo "Makefile: no target runs $script" >> "$problems"
    else
        grep -qF "### \`make $target\`" docs/USER_SCRIPTS.md || echo "docs/USER_SCRIPTS.md: no section for make $target" >> "$problems"
    fi
done

# The credits name the version of FluidSynth that the app contains, and link its source.
app_parts='development/scripts/make_app_parts.sh'
fluidsynth_version=$(sed -n "s/^FLUIDSYNTH_VERSION='\(.*\)'\$/\1/p" "$app_parts")
fluidsynth_source="https://github.com/FluidSynth/fluidsynth/tree/v$fluidsynth_version"
if [ -z "$fluidsynth_version" ]; then
    echo "$app_parts: sets no FLUIDSYNTH_VERSION, so docs/CREDITS.md cannot be checked against it" >> "$problems"
elif ! grep -qF "version $fluidsynth_version ([source code]($fluidsynth_source))" docs/CREDITS.md; then
    echo "docs/CREDITS.md: must name FluidSynth's version $fluidsynth_version, which $app_parts builds, and link $fluidsynth_source" >> "$problems"
fi

if [ -s "$problems" ]; then
    cat "$problems"
    exit 1
fi
