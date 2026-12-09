#!/bin/sh
# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later

# What it does: download the public domain music corpus (scores and traditional tunes) into output/corpus/, asking before each collection

# The corpus llamatron's song wizard was measured from, and which the song wizard is to import songs from, kept on this
# computer only in output/corpus/, which git ignores. Public domain music only, in files that carry no restricting
# license of their own; nothing downloaded is committed or passed on. Only the files a collection needs are kept: the
# score collections a file at a time with a pause between, a dataset's files one at a time, a database as one file. A
# file already here is not downloaded again, a collection past its size allowed is refused, and no file may land
# outside its folder.
#
#     sh user_scripts/fetch_corpus.sh                  # asks category by category, with each source's size and terms
#     sh user_scripts/fetch_corpus.sh joplin thesession     # only the named sources, by their folders
#     sh user_scripts/fetch_corpus.sh --all            # every source, without asking
#
# docs/CREDITS.md lists each collection, its link, its terms and its folder. It needs curl and jq, which sh setup.sh
# offers to install.
set -eu
# Run from the top folder, one above this script's, wherever it is started from.
cd "$(dirname "$0")/.."

ROOT='output/corpus'
# A generic name for the requests, carrying nothing about the person running it.
AGENT='llamatron-corpus-fetch'
PAUSE_SECONDS=0.2
TIMEOUT_SECONDS=60
MEGABYTE=1000000
COLLECTION_TERMS="public-domain music; the encodings their editors', for study"

# Each score collection on GitHub: its folder, its repository, its branch and the most it may come to in megabytes.
COLLECTIONS='joplin craigsapp/joplin main 1
chopin-mazurkas craigsapp/chopin-mazurkas main 1
haydn-piano-sonatas craigsapp/haydn-piano-sonatas master 1
mozart-piano-sonatas craigsapp/mozart-piano-sonatas main 2
beethoven-string-quartets craigsapp/beethoven-string-quartets main 4
beethoven-piano-sonatas craigsapp/beethoven-piano-sonatas main 3
bach-art-of-fugue craigsapp/art-of-the-fugue main 1
vivaldi-op6 craigsapp/vivaldi-op6 main 1'
# The two sources that are not score collections on GitHub.
ANTHOLOGY_SERVER='https://dataverse.lib.virginia.edu'
ANTHOLOGY_DOI='doi:10.18130/V3/C4RD06'
ANTHOLOGY_MEGABYTES=30
ANTHOLOGY_TERMS='CC0, waived by David Berger and Chuck Israels'
SESSION_URL='https://raw.githubusercontent.com/adactio/TheSession-data/main/json/tunes.json'
SESSION_MEGABYTES=30
SESSION_TERMS='published openly by the Session for reuse'
EVERY_NAME="$(echo "$COLLECTIONS" | cut -d' ' -f1 | tr '\n' ' ')song-anthology thesession"

for tool in curl jq; do
    if ! command -v "$tool" >/dev/null 2>&1; then
        echo "the corpus download needs $tool: run sh setup.sh, which offers to install it" >&2
        exit 1
    fi
done

# Download an address to a file, refusing more than the bytes allowed.
download() {
    curl -fsSL -A "$AGENT" --max-time "$TIMEOUT_SECONDS" --max-filesize "$3" -o "$2" "$1"
}

# Download an address and print it, for the listings read with jq.
listing() {
    curl -fsSL -A "$AGENT" --max-time "$TIMEOUT_SECONDS" "$1"
}

# Whether a path inside a source's folder stays inside it: no absolute path, no climbing out, no backslash.
is_safe() {
    case "$1" in
        /*|*\\*|..|../*|*/../*|*/..) return 1 ;;
    esac
    return 0
}

# Refuse a source whose files would come to more than its bytes allowed.
refuse_past() {
    if [ "$1" -gt "$2" ]; then
        echo "refused: the collections would come to $1 bytes, past the $2 allowed" >&2
        exit 1
    fi
}

# A source's details, by its folder: the most it may come to in megabytes, and its terms.
megabytes_of() {
    case "$1" in
        song-anthology) echo "$ANTHOLOGY_MEGABYTES" ;;
        thesession) echo "$SESSION_MEGABYTES" ;;
        *) echo "$COLLECTIONS" | awk -v name="$1" '$1 == name { print $4 }' ;;
    esac
}
terms_of() {
    case "$1" in
        song-anthology) echo "$ANTHOLOGY_TERMS" ;;
        thesession) echo "$SESSION_TERMS" ;;
        *) echo "$COLLECTION_TERMS" ;;
    esac
}

# A score collection's .krn files, a file at a time with a pause between, skipping any already here.
fetch_collection() {
    name=$1 repository=$2 branch=$3 megabytes=$4
    folder="$ROOT/$name"
    mkdir -p "$folder"
    scores=$(listing "https://api.github.com/repos/$repository/git/trees/$branch?recursive=1" \
        | jq -r '.tree[] | select(.type == "blob" and (.path | endswith(".krn"))) | "\(.size // 0)\t\(.path)"')
    refuse_past "$(echo "$scores" | awk -F '\t' '{ total += $1 } END { print total + 0 }')" $((megabytes * MEGABYTE))
    count=0
    while IFS="$(printf '\t')" read -r _ path; do
        [ -n "$path" ] && is_safe "$path" || continue
        count=$((count + 1))
        [ -e "$folder/$path" ] && continue
        mkdir -p "$(dirname "$folder/$path")"
        download "https://raw.githubusercontent.com/$repository/$branch/$path" "$folder/$path" $((megabytes * MEGABYTE))
        sleep "$PAUSE_SECONDS"
    done <<EOF
$scores
EOF
    echo "$name: $count scores in $folder"
}

# The Song Anthology's .xml files from its Dataverse record, one at a time with a pause between, skipping any here.
fetch_anthology() {
    folder="$ROOT/song-anthology"
    allowed=$((ANTHOLOGY_MEGABYTES * MEGABYTE))
    mkdir -p "$folder"
    files=$(listing "$ANTHOLOGY_SERVER/api/datasets/:persistentId/?persistentId=$ANTHOLOGY_DOI" \
        | jq -r '.data.latestVersion.files[].dataFile
            | select((.filename | ascii_downcase | endswith(".xml")) and (.filename | startswith(".") | not))
            | "\(.id)\t\(.filesize)\t\(.filename)"')
    refuse_past "$(echo "$files" | awk -F '\t' '{ total += $2 } END { print total + 0 }')" "$allowed"
    count=0
    while IFS="$(printf '\t')" read -r id _ filename; do
        [ -n "$filename" ] || continue
        count=$((count + 1))
        target="$folder/$(basename "$filename")"
        [ -e "$target" ] && continue
        download "$ANTHOLOGY_SERVER/api/access/datafile/$id" "$target" "$allowed"
        sleep "$PAUSE_SECONDS"
    done <<EOF
$files
EOF
    echo "song-anthology: $count files in $folder ($ANTHOLOGY_TERMS)"
}

# The Session's tunes, one file saved under its own name.
fetch_session() {
    folder="$ROOT/thesession"
    mkdir -p "$folder"
    target="$folder/$(basename "$SESSION_URL")"
    [ -e "$target" ] || download "$SESSION_URL" "$target" $((SESSION_MEGABYTES * MEGABYTE))
    echo "thesession: 1 files in $folder ($SESSION_TERMS)"
}

# Ask about one category, its sources, sizes and terms shown, and print its sources on a yes; no answer is a no.
ask_category() {
    title=$1 about=$2
    shift 2
    total=0
    for name in "$@"; do total=$((total + $(megabytes_of "$name"))); done
    echo "$title (up to $total MB)" >&2
    echo "  $about" >&2
    for name in "$@"; do
        have='not here yet'
        if [ -d "$ROOT/$name" ] && [ -n "$(ls -A "$ROOT/$name")" ]; then have='already here'; fi
        echo "  - $name: up to $(megabytes_of "$name") MB; $(terms_of "$name"); $have" >&2
    done
    printf '  Fetch these? [y/N] ' >&2
    answer=''
    [ -t 0 ] && { read -r answer || answer=''; }
    case "$answer" in
        y|Y|yes|YES) echo "$@" ;;
    esac
}

if [ "${1:-}" = '--all' ]; then
    wanted=$EVERY_NAME
elif [ "$#" -gt 0 ]; then
    unknown=''
    for name in "$@"; do
        case " $EVERY_NAME " in *" $name "*) ;; *) unknown="$unknown $name" ;; esac
    done
    if [ -n "$unknown" ]; then
        echo "no source called ($(echo $unknown | sed 's/ /, /g')); the sources: $(echo $EVERY_NAME | sed 's/ /, /g')" >&2
        exit 1
    fi
    wanted="$*"
else
    echo 'The corpus, downloaded into output/corpus/ (which git ignores) for analysis on this computer only.'
    echo 'Each category is asked about.'
    echo
    wanted="$(ask_category 'Public-domain scores' \
        'engraved or encoded scores of music out of copyright: rags, mazurkas, sonatas, old songs' \
        joplin chopin-mazurkas haydn-piano-sonatas mozart-piano-sonatas song-anthology)"
    wanted="$wanted $(ask_category 'Public-domain chamber and keyboard scores' \
        'string quartets, sonatas, fugues and concertos, so that the classical corpus is not all piano' \
        beethoven-string-quartets beethoven-piano-sonatas bach-art-of-fugue vivaldi-op6)"
    wanted="$wanted $(ask_category 'Folk tunes' 'single-line traditional tunes, many transcribed by players' thesession)"
fi

if [ -z "$(echo "$wanted" | tr -d ' ')" ]; then
    echo 'nothing chosen, nothing fetched'
    exit 0
fi
echo "$COLLECTIONS" | while read -r name repository branch megabytes; do
    case " $wanted " in *" $name "*) fetch_collection "$name" "$repository" "$branch" "$megabytes" ;; esac
done
case " $wanted " in *' song-anthology '*) fetch_anthology ;; esac
case " $wanted " in *' thesession '*) fetch_session ;; esac
echo 'downloaded into output/corpus/'
