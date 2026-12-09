# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later

# What it does: the commands a person who plays llamatron runs: setting up, building and opening it, recording a set as
# a video, and the documentation website. `make` alone lists them. The development commands are in Makefile.dev, run as
# `make -f Makefile.dev`.

CARGO := PATH="$(HOME)/.cargo/bin:$$PATH" cargo
MANIFEST := --manifest-path src/Cargo.toml

.PHONY: help setup build clean run record site docs serve-docs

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

record:  ## record a video of a set playing, SET= such as examples/learning/08_tie.yml, OPTIONS= as docs/RECORDING.md says
	sh user_scripts/record.sh $(SET) $(OPTIONS)

site:  ## build the documentation website into output/web_docs/
	development/scripts/build_docs.sh

docs:  ## the screenshots, then the website
	$(MAKE) -f Makefile.dev shots
	$(MAKE) site

serve-docs:  ## open the built website in the browser
	user_scripts/launch_docs.sh
