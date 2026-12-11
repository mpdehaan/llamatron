# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later

# What it does: the commands a person who plays llamatron runs: setting up, building and opening it, recording a set as
# a video, and the documentation website. `make` alone lists them. The development commands are in Makefile.dev, run as
# `make -f Makefile.dev`.

CARGO := PATH="$(HOME)/.cargo/bin:$$PATH" cargo
MANIFEST := --manifest-path src/Cargo.toml

.PHONY: help setup build clean run record site docs serve-docs install-fluidsynth install-blackhole demos-midi \
	demos-wav demos-live fetch-corpus
.PHONY: newux-build
.PHONY: build-app run-app

help:  ## list the targets
	@grep -E '^[a-z-]+:.*## ' Makefile | sed 's/:.*## /\t/'

setup:  ## install make, the tools' environment and the check's tools, then build (sh setup.sh)
	sh setup.sh

build:  ## build the release of llamatron
	sh build.sh

clean:  ## remove what the builds and the tools make and can make again, leaving output/
	$(MAKE) -f Makefile.dev clean-files

run: build  ## open the tracker, on SET= where given
	./llamatron.sh $(SET)

newux-build:  ## build llamatron's window and open it on its sample pages
	sh development/scripts/build_window.sh
	src/target/release/llamatron-window

build-app:  ## build llamatron's window as a Mac app, scratch/llamatron.app, apart from make newux-build's program
	sh development/scripts/build_window.sh --app

run-app:  ## open the Mac app make build-app built, on a sample named in OPTIONS= (--sample NAME, --list-samples)
	open -W -n --stdout "$$(tty)" --stderr "$$(tty)" scratch/llamatron.app --args $(OPTIONS)

install-fluidsynth:  ## install FluidSynth and a General MIDI SoundFont, each on a yes
	sh user_scripts/install_fluidsynth.sh

install-blackhole:  ## install BlackHole, the audio device the recorder takes the sound from, on a yes
	sh user_scripts/install_blackhole.sh

demos-midi:  ## export every demo, or the sets in OPTIONS=, as General MIDI into output/previews/
	sh user_scripts/demos_to_midi.sh $(OPTIONS)

demos-wav:  ## export every demo, or the files in OPTIONS=, as WAV through FluidSynth
	sh user_scripts/demos_to_wavs.sh $(OPTIONS)

demos-live:  ## export every demo as a Live set beside it
	sh user_scripts/demos_to_live_sets.sh

fetch-corpus:  ## download the public domain tune collections, asking for each, or those in OPTIONS=
	sh user_scripts/fetch_corpus.sh $(OPTIONS)

record:  ## record a video of a set playing, SET= such as examples/learning/08_tie.yml, OPTIONS= as docs/RECORDING.md says
	sh user_scripts/record.sh $(SET) $(OPTIONS)

site:  ## build the documentation website into output/web_docs/
	development/scripts/build_docs.sh

docs:  ## the screenshots, then the website
	$(MAKE) -f Makefile.dev shots
	$(MAKE) site

serve-docs:  ## open the built website in the browser, with the options in OPTIONS=
	user_scripts/launch_docs.sh $(OPTIONS)
