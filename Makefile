# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later

# What it does: one place for the commands a developer runs day to day, each a short wrapper of a script in the top
# folder, user_scripts/ or internal_tools/. `make` alone lists them.

.PHONY: help setup check-tools build run test check compare docs serve-docs screenshots keymap diagrams clean push

help:  ## list the targets
	@grep -E '^[a-z-]+:.*## ' Makefile | sed 's/:.*## /\t/'

setup:  ## install the tools' environment, then build (sh setup.sh)
	sh setup.sh

check-tools:  ## offer to install the commit check's own tools, each on a yes
	sh internal_tools/install_check_tools.sh

build:  ## build the release of llamatron
	sh build.sh

run:  ## open the tracker, on SET= where given
	./llamatron.sh $(SET)

test:  ## every crate's tests, in the quick build
	cargo test --manifest-path src/Cargo.toml --workspace

check:  ## the commit check: lints, tests, comparisons and the crash sweep
	internal_tools/check_before_commit.sh

compare:  ## one comparison with the frozen answers, STEP= such as render
	.venv/bin/python internal_tools/compare_llamatron.py $(STEP)

docs:  ## retake the screenshots and build the website into output/web_docs/
	internal_tools/rebuild_docs.sh

serve-docs:  ## open the built website in the browser
	user_scripts/launch_docs.sh

screenshots:  ## retake the documents' screenshots
	internal_tools/screenshots.sh

keymap:  ## rewrite the key map from a walk of llamatron
	internal_tools/key_map.sh

diagrams:  ## rewrite the architecture diagram from the code
	.venv/bin/python internal_tools/make_diagrams.py

clean:  ## remove the tools' caches and the examples' exports
	internal_tools/clean.sh

push:  ## check everything, raise the version, push, and publish the website
	internal_tools/push_all.sh
