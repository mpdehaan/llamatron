# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later
"""Remove the builds in src/target/ that a newer build of the same thing replaced, keeping the newest of each, however
old: a dependency built once and never changed stays.

Cargo keeps each compiled unit in a folder of its own, `<profile>/build/<package>/<hash>/`, and never removes one: a
change to a crate's dependencies makes a new unit beside the old. A unit's fingerprint records what it is (its kind,
compiler, features, target, profile and source) and what it was built from (its dependencies); two units that are the
same thing differ only in what they were built from, and the older is stale. That holds for llamatron's own crates,
where a change to a dependency replaces the unit; an outside dependency can be built twice at once, once for the
program and once for build scripts and macros, each from its own copies, so for those what a unit was built from is
part of what it is, and a copy goes only when the pinned versions change. Incremental caches, kept per crate in
`<profile>/incremental/<crate>-<hash>/`, are kept as many for each crate as it has units, the newest.

    .venv/bin/python development/scripts/prune_builds.py [--dry-run]
"""
import json
import pathlib
import shutil
import sys

TARGET = pathlib.Path(__file__).resolve().parent.parent.parent / "src" / "target"
DRY_RUN = "--dry-run"
# The fields of a unit's fingerprint that say what it is; its dependencies, the rest, say what it was built from.
IDENTITY = ("rustc", "features", "target", "profile", "path")
# A build script's run has no target, profile or source of its own, and two current runs can match in every field, so
# no run is removed; each is a few kilobytes.
BUILD_SCRIPT_RUN = "run-build-script"
DEPENDENCIES = "deps"
# What every package of llamatron's own workspace is named with.
OWN_CRATES = "llamatron"
BUILD = "build"
INCREMENTAL = "incremental"
FINGERPRINT = "fingerprint"
JSON = "*.json"
CRATE_JOIN = "-"
WORD_JOIN = "_"
# What the report says it removed, or would remove on a dry run, and the bytes it counts a gigabyte in.
REMOVED = "freed"
WOULD_REMOVE = "would free"
BYTES_A_GIGABYTE = 1e9


def identity(unit, own):
    """What a unit is, from its fingerprints, its dependencies counted for an outside crate's; None for a build
    script's run and a unit without a fingerprint, which are never removed."""
    fingerprints = sorted((unit / FINGERPRINT).glob(JSON))
    if not fingerprints:
        return None
    described = []
    for fingerprint in fingerprints:
        try:
            recorded = json.loads(fingerprint.read_text())
        except (OSError, ValueError):
            return None
        if fingerprint.stem.startswith(BUILD_SCRIPT_RUN):
            return None
        fields = IDENTITY if own else IDENTITY + (DEPENDENCIES,)
        described.append((fingerprint.stem,) + tuple(str(recorded.get(field)) for field in fields))
    return tuple(described)


def newest(path):
    """When a folder was last written, by its newest file."""
    times = [entry.stat().st_mtime for entry in path.rglob("*") if entry.is_file()]
    return max(times, default=path.stat().st_mtime)


def size(path):
    return sum(entry.stat().st_size for entry in path.rglob("*") if entry.is_file())


def stale_units(build):
    """The units of a profile's build folder that a newer unit of the same identity replaced, and the names of the
    units kept, each its kind and its crate's name with words joined by underscores."""
    stale, kept = [], []
    for package in sorted(path for path in build.iterdir() if path.is_dir()):
        by_identity = {}
        own = package.name.startswith(OWN_CRATES)
        for unit in (path for path in package.iterdir() if path.is_dir()):
            found = identity(unit, own)
            if found is not None:
                by_identity.setdefault(found, []).append(unit)
        for found, units in by_identity.items():
            units.sort(key=newest, reverse=True)
            stale.extend(units[1:])
            kept.extend(kind_and_name.replace(CRATE_JOIN, WORD_JOIN) for kind_and_name, *_ in found)
    return stale, kept


def stale_caches(incremental, kept):
    """The incremental caches beyond each crate's count of kept units, the oldest first to go. A unit counts for every
    crate its name ends with, which keeps more caches and never fewer."""
    by_crate = {}
    for cache in (path for path in incremental.iterdir() if path.is_dir()):
        by_crate.setdefault(cache.name.rsplit(CRATE_JOIN, 1)[0], []).append(cache)
    stale = []
    for crate, caches in by_crate.items():
        caches.sort(key=newest, reverse=True)
        units = sum(1 for name in kept if name.endswith(WORD_JOIN + crate))
        stale.extend(caches[max(units, 1):])
    return stale


def main():
    dry_run = DRY_RUN in sys.argv
    removed, freed = 0, 0
    for profile in sorted(path for path in TARGET.iterdir() if (path / BUILD).is_dir()) if TARGET.is_dir() else []:
        stale, kept = stale_units(profile / BUILD)
        if (profile / INCREMENTAL).is_dir():
            stale += stale_caches(profile / INCREMENTAL, kept)
        for path in stale:
            freed += size(path)
            removed += 1
            if dry_run:
                print("would remove", path.relative_to(TARGET))
            else:
                shutil.rmtree(path)
    verb = WOULD_REMOVE if dry_run else REMOVED
    print(f"prune: {removed} replaced builds, {verb} {freed / BYTES_A_GIGABYTE:.1f} GB")


if __name__ == "__main__":
    main()
