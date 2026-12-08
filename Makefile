# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later

# What it does: one place for the commands a developer runs day to day. Each target is short, and a task made of
# other tasks lists them as its prerequisites, which make runs in order; the scripts in development/scripts/ hold how a
# single task is done. `make` alone lists the targets.

CARGO := PATH="$(HOME)/.cargo/bin:$$PATH" cargo
MANIFEST := --manifest-path src/Cargo.toml
COMPARER := src/target/release/llamatron-compare
# Every comparison with the frozen and committed answers, in the order the push runs them.
STEPS := load layout migrate save edits pattern_edits render timeline player midi live import wav screens
# The sets whose walk between them reaches every kind of page, for the key map.
WALKED := examples/learning/15_complex_gifts_chain.yml,examples/learning/06_chord_progression_generator.yml,examples/learning/21_guitarify.yml,examples/by_genre/electronic/minimal_techno.yml,src/tests/data/pages/kits.yml

.PHONY: help setup check-tools build run test test-release check audit-chains melodic-motion answer-change compare compare-all compare-tool shots site docs \
	serve-docs keymap diagrams diagram-commit sweep loc clean on-main bump bump-now push-main publish push

help:  ## list the targets
	@grep -E '^[a-z-]+:.*## ' Makefile | sed 's/:.*## /\t/'

setup:  ## install make, the tools' environment and the check's tools, then build (sh setup.sh)
	sh setup.sh

check-tools:  ## offer to install the commit check's own tools, each on a yes
	sh development/scripts/install_check_tools.sh

build:  ## build the release of llamatron
	sh build.sh

run: build  ## open the tracker, on SET= where given
	./llamatron.sh $(SET)

test:  ## every crate's tests, in the quick build
	$(CARGO) test $(MANIFEST) --workspace

test-release:  ## every crate's tests, in the release build the push holds
	$(CARGO) test $(MANIFEST) --workspace --release --quiet

check:  ## the commit check: lints, tests and the comparisons of the exports
	development/scripts/check_before_commit.sh

audit-chains:  ## list the program's iterator chains by what each asks, to find the functions they want (S6)
	$(CARGO) run $(MANIFEST) --release --quiet -p llamatron-checks --bin audit-chains

compare: compare-tool  ## one comparison with the frozen answers, STEP= such as render
	.venv/bin/python development/scripts/compare_llamatron.py $(STEP)

answer-change:  ## how an answer differs from the last commit's, line by line, STEP= and SET= such as examples/learning/08_tie.yml
	sh development/scripts/show_answer_change.sh $(STEP) $(SET)

compare-%: compare-tool
	.venv/bin/python development/scripts/compare_llamatron.py $* > /dev/null

compare-all: $(addprefix compare-,$(STEPS))  ## every comparison, as the push runs them

compare-tool:  ## build the comparer the screenshots and the key map are taken with
	$(CARGO) build $(MANIFEST) --release --quiet -p llamatron-compare

chains:  ## print the Markov chains of one or more scores as JSON, SCORE= such as output/corpus/joplin/kern/entertainer.krn
	$(CARGO) run $(MANIFEST) --release --quiet -p llamatron-chains -- $(SCORE)

melodic-motion:  ## print how the corpus's melodies step, leap, turn back and end, by composer, period and in all
	$(CARGO) run $(MANIFEST) --release --quiet -p llamatron-chains -- --motion output/corpus

wizard-preview:  ## write songs the song wizard makes to output/previews/song_wizard_design/, SEEDS= such as 5 6 7
	$(CARGO) run $(MANIFEST) --release --quiet -p llamatron-wizard-preview -- $(SEEDS)

chorus-trial:  ## write the chorus trial, one song whose scenes are each a chorus by one way of writing it, to output/previews/song_wizard_design/, SUBGENRE= such as funk
	$(CARGO) run $(MANIFEST) --release --quiet -p llamatron-wizard-preview -- choruses $(SUBGENRE)

analyze:  ## measure songs section by section: SET= a set, every wizard subgenre's songs when none; PARTS=1 adds each section's parts
	development/scripts/analyze_songs.sh $(if $(PARTS),--parts) $(SET)

shots: compare-tool  ## retake the screenshots, print what changed in each, and commit those that changed
	development/scripts/retake_screenshots.sh

site:  ## build the documentation website into output/web_docs/
	development/scripts/build_docs.sh

docs: shots site  ## the screenshots, then the website

serve-docs:  ## open the built website in the browser
	user_scripts/launch_docs.sh

keymap: compare-tool  ## rewrite .claude/reference/KEYMAP.md from a walk of llamatron
	$(COMPARER) keymap "$(WALKED)" .claude/reference/KEYMAP.md

diagrams:  ## rewrite the architecture diagram from the code
	.venv/bin/python development/scripts/make_diagrams.py

diagram-commit: diagrams  ## rewrite the architecture diagram, committing it where the code changed it
	git diff --quiet -- development/developer_docs/ARCHITECTURE.md || git commit -q -m 'The architecture diagram follows the code.' -- development/developer_docs/ARCHITECTURE.md

sweep: compare-tool  ## the crash sweep: every key every page offers, on sets holding every kind of page
	$(COMPARER) explore "$(WALKED)"

loc:  ## list the lines of Rust in each crate, counted by tokei (offered for install where missing)
	sh development/scripts/lines_of_code.sh

clean:  ## remove the tools' caches and the examples' exports
	development/scripts/clean.sh

on-main:
	@test "$$(git rev-parse --abbrev-ref HEAD)" = main || { echo 'not pushed: only main is pushed and published' >&2; exit 1; }

bump:  ## raise the version where the program's Rust changed since the last push, committing it
	.venv/bin/python development/scripts/bump_version.py --before-push
	git diff --quiet -- src/tracker/src/version.rs || git commit -q -m 'The version is raised for the push.' -- src/tracker/src/version.rs

bump-now:  ## raise the version's build number by hand, with today's date and the time now
	.venv/bin/python development/scripts/bump_version.py

push-main:
	git push origin main

publish:  ## publish the built website to the gh-pages branch, once main is pushed
	development/scripts/publish_docs.sh

push: on-main bump diagram-commit test-release compare-all sweep docs push-main publish  ## check everything, push main, publish the website
