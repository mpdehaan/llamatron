# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later

# What it does: the commands a person who plays llamatron runs: setting up, building and opening it, recording a set as
# a video, and the documentation website. `make` alone lists them. The development commands are in Makefile.dev, run as
# `make -f Makefile.dev`, which lists them.
#
# A target's name is words joined by dashes. One that makes a file starts with build-, but `make build` itself, which
# builds the program, and one that runs tests starts with test-.
#
# What a target needs built is its prerequisite. Cargo alone decides what Rust to compile, so each target of a Rust
# program runs cargo every time, and cargo compiles nothing where nothing changed.

CARGO := PATH="$(HOME)/.cargo/bin:$$PATH" cargo
MANIFEST := --manifest-path src/Cargo.toml
RELEASE := src/target/release
# The packages of the release, always named together, so that cargo compiles the crates they share once, with one set of
# features, whichever of their programs is built. development/scripts/check_repository.sh checks that none of them has
# the code of the tests in it.
RELEASE_PACKAGES := -p llamatron-ux-tauri -p llamatron-plugin-host -p llamatron-helper -p llamatron-checks

# Prints the targets of the makefiles named after it, each under its group, a line that starts with "##@".
LIST_TARGETS := awk -F ':.*\#\# ' '/^\#\#@ / { print "\n" substr($$0, 5) } /^[a-z_-]+:.*\#\# / { printf "  %-32s %s\n", $$1, $$2 }'

.PHONY: help setup check-build-tools build clean run record build-site serve-docs install-fluidsynth install-blackhole \
	demos-midi demos-wav demos-live fetch-corpus build-app run-app build-plugin-programs

help:  ## list the commands for playing llamatron
	@$(LIST_TARGETS) Makefile
	@echo
	@echo 'The targets for working on llamatron itself: make -f Makefile.dev'

##@ Setting up, building and opening

setup:  ## install what llamatron needs, asking nothing, then build it (sh setup.sh)
	sh setup.sh

# Whether what building needs is installed; sh setup.sh installs it.
check-build-tools:
	@sh development/scripts/check_build_tools.sh

# The page of the window. Its packages are installed again where its lock file changed. The program's page and the page
# with the tests' door (Makefile.dev) are built from the same files into folders of their own.
PAGE := src/ux/tauri/web
PAGE_PACKAGES := $(PAGE)/node_modules/.package-lock.json
$(PAGE_PACKAGES): $(PAGE)/package-lock.json
	npm --prefix $(PAGE) ci --no-audit --no-fund --loglevel=error
	touch $@

PAGE_SOURCES := $(shell find $(PAGE)/src $(PAGE)/styles $(PAGE)/fonts $(PAGE)/art -type f) $(PAGE)/index.html \
	$(PAGE)/vite.config.ts $(PAGE)/tsconfig.json $(PAGE)/package.json src/ux/tauri/tauri.conf.json $(PAGE_PACKAGES)
APP_PAGE := $(PAGE)/dist_app/index.html
$(APP_PAGE): $(PAGE_SOURCES)
	npm --prefix $(PAGE) run --silent check
	npm --prefix $(PAGE) run --silent build
	touch $@

# The time that the last whole build started is left in built_at, which llamatron-helper check-stale-build compares with
# the code.
build: check-build-tools $(APP_PAGE)  ## build llamatron and its development tool, compiling only what changed
	mkdir -p $(RELEASE)
	touch $(RELEASE)/build_started
	$(CARGO) build $(MANIFEST) --release $(RELEASE_PACKAGES)
	sh development/scripts/build_intel_plugin_host.sh release
	mv $(RELEASE)/build_started $(RELEASE)/built_at
	@echo 'llamatron is built: ./llamatron.sh opens it.'

run: build  ## open llamatron, on SET= where given
	./llamatron.sh $(SET)

# The programs that run each plugin in a process of its own, which the app has beside its own program.
build-plugin-programs:
	$(CARGO) build $(MANIFEST) --release --quiet $(RELEASE_PACKAGES) --bin llamatron-plugin-host
	sh development/scripts/build_intel_plugin_host.sh release

build-app: check-build-tools $(APP_PAGE) build-plugin-programs  ## build llamatron's window as a Mac app, scratch/llamatron.app, apart from make build's program
	sh development/scripts/build_app.sh

run-app:  ## open the Mac app make build-app built, on a sample named in OPTIONS= (--sample NAME, --list-samples)
	open -W -n --stdout "$$(tty)" --stderr "$$(tty)" scratch/llamatron.app --args $(OPTIONS)

install-fluidsynth:  ## install FluidSynth and a General MIDI SoundFont, each on a yes
	sh user_scripts/install_fluidsynth.sh

clean:  ## remove what the builds and the tools make and can make again, the scratch folder and its worktrees, leaving output/
	$(MAKE) -f Makefile.dev clean-files

##@ Exporting and recording sets

demos-midi:  ## export every demo, or the sets in OPTIONS=, as General MIDI into output/previews/
	sh user_scripts/demos_to_midi.sh $(OPTIONS)

demos-wav:  ## export every demo, or the files in OPTIONS=, as WAV through FluidSynth
	sh user_scripts/demos_to_wavs.sh $(OPTIONS)

demos-live:  ## export every demo as a Live set beside it
	sh user_scripts/demos_to_live_sets.sh

fetch-corpus:  ## download the public domain tune collections, asking for each, or those in OPTIONS=
	sh user_scripts/fetch_corpus.sh $(OPTIONS)

install-blackhole:  ## install BlackHole, the audio device the recorder takes the sound from, on a yes
	sh user_scripts/install_blackhole.sh

record:  ## record a video of a set playing, SET= such as examples/learning/08_tie.yml, OPTIONS= as docs/RECORDING.md says
	sh user_scripts/record.sh $(SET) $(OPTIONS)

##@ Documentation

build-site:  ## build the documentation website into output/web_docs/, with new pictures of the window
	$(MAKE) -f Makefile.dev build-screenshots
	sh development/scripts/build_docs.sh

# The website is built again before it is opened where a document changed since; the pictures in docs/screenshots/ are
# made by its own build.
SITE_PAGE := output/web_docs/index.html
$(SITE_PAGE): $(shell find docs development/developer_docs -path docs/screenshots -prune -o -print)
	$(MAKE) build-site

serve-docs: $(SITE_PAGE)  ## open the website in the browser, with the options in OPTIONS=
	sh user_scripts/launch_docs.sh $(OPTIONS)
