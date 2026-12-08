# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later
"""Refuse a shell command that breaks .claude/rules/COMMUNICATION.md's B4 or B8, before Claude Code runs it.

Claude Code runs this before every shell command Claude issues (`.claude/settings.json`, a PreToolUse hook), handing it
the command as JSON on standard input. For B8 it refuses `cargo test` and `cargo clippy` while the built program is
older than the code. Run with `--stop`, as the Stop hook does, it refuses to let Claude's turn end while the program is
older than the code, and lets it end if Claude has already been refused once.

For B4 it refuses:

- a build, the check, a format, a fix or a commit chained with another command by `&&`, `||` or `;`, where only a
  leading `cd`, and an `echo` of the result or a read of what it wrote, may stand beside it;
- a write into the repository by a redirect (`>`, `>>`, a heredoc into a file) or by `tee`;
- an edit in place by `sed -i` or `perl -i` of a file in the repository;
- an inline script (`python -c`, `perl -e`) that writes files.

A saved script, such as one in `/tmp/claude/llamatron/scripts/`, run by its path, is what B4 allows for a mechanical
change, and passes. Anything else passes too, the command running as usual.
"""

import json
import os
import pathlib
import re
import shlex
import sys

TOP = pathlib.Path(__file__).resolve().parent.parent.parent
RULE = "B4 (.claude/rules/COMMUNICATION.md)"
BUILD_RULE = "B8 (.claude/rules/COMMUNICATION.md)"
OLDER = "the built program is older than the code: run sh build.sh first"
# What checks the code, and so runs only once the program is built from it.
VERIFIES = re.compile(r"\bcargo (test|clippy)\b")
CODE_FOLDERS = (TOP / "src", TOP / "development" / "checks", TOP / "development" / "compare")
CODE_FILES = (".rs", ".toml")
BUILD_OUTPUT = "target"
# The time that the last whole build started, which build.sh leaves.
BUILT_AT = TOP / "src" / "target" / "release" / "built_at"
STOP = "--stop"
BLOCK = "block"
STOP_DECISION = "decision"
STOP_REASON = "reason"
REFUSED_ALREADY = "stop_hook_active"
# The commands a build, the check, a format, a fix and a commit are, which run in a call of their own.
ALONE = (
    re.compile(r"\bsh build\.sh\b"),
    re.compile(r"\bcheck_before_commit\.sh\b"),
    re.compile(r"\bcommit\.sh\b"),
    re.compile(r"\bcargo (build|fmt|fix|clippy)\b"),
    re.compile(r"\bmake (-f Makefile\.dev )?(build|check|push)\b"),
    re.compile(r"\bgit commit\b"),
)
# What may stand beside one of them: moving to the folder it runs in, and saying how it ended or reading what it wrote.
BESIDE = (re.compile(r"^cd\s"), re.compile(r"^(echo|grep|head|tail|cat|wc)\s"))
CHAINS = re.compile(r"&&|\|\||;")
# A redirect into a file, and its target; the descriptors and the null device are no files.
REDIRECT = re.compile(r"(?<![0-9&])>>?\s*([^\s;&|<>]+)")
NOT_FILES = ("&1", "&2", "/dev/null", "/dev/stdout", "/dev/stderr")
HEREDOC = "<<"
# Text in single quotes, or in double quotes with its escapes, and what stands in its place once blanked.
QUOTED = re.compile(r"'[^']*'|\"(?:[^\"\\]|\\.)*\"")
BLANKED = "''"
TEE = re.compile(r"\btee\s+(?:-a\s+)?([^\s;&|]+)")
IN_PLACE = re.compile(r"\b(sed|perl)\b[^;&|]*\s-[a-z]*i")
INLINE = re.compile(r"\b(python3?|\.venv/bin/python|perl)\b[^;&|]*\s-[ce]\s")
# The keys of what Claude Code hands the hook and of its answer, and the answer that refuses.
TOOL_INPUT = "tool_input"
COMMAND = "command"
FOLDER = "cwd"
OUTPUT = "hookSpecificOutput"
EVENT = "hookEventName"
EVENT_NAME = "PreToolUse"
DECISION = "permissionDecision"
REASON = "permissionDecisionReason"
DENY = "deny"
# A single quote, which a command whose quotes pair can be split as the shell splits it.
QUOTE = "'"
QUOTES_A_PAIR = 2
# What an inline script writes files with.
WRITES = re.compile(r"write_text|write_bytes|\.write\(|open\([^)]*['\"][wa]|os\.remove|shutil\.|unlink\(|print\s*\{")


def first_line(command):
    """The command without a heredoc's body, which is text handed to it, never commands."""
    return command.split("\n", 1)[0] if HEREDOC in command else command


def inside_repository(target, folder):
    """Whether a path, from the folder the command runs in, lies inside the repository."""
    path = pathlib.Path(os.path.expanduser(target))
    if not path.is_absolute():
        path = pathlib.Path(folder) / path
    return TOP in path.resolve().parents or path.resolve() == TOP


def chained(line):
    """Why a build, the check, a format, a fix or a commit is chained with another command; None where it is not."""
    parts = [part.strip() for part in CHAINS.split(line) if part.strip()]
    others = [part for part in parts if not any(beside.match(part) for beside in BESIDE)]
    alone = [part for part in others if any(command.search(part) for command in ALONE)]
    if alone and len(others) > 1:
        return f"'{alone[0]}' is chained with another command: run it in a call of its own"
    return None


def unquoted(line):
    """The command with what its quotes hold blanked, since a > or a tee inside quotes is text, such as a pattern to
    search for, and never a redirect."""
    return QUOTED.sub(BLANKED, line)


def written(line, folder):
    """Why the command writes into the repository by a redirect, tee or an edit in place; None where it does not."""
    bare = unquoted(line)
    targets = [target for target in REDIRECT.findall(bare) if target not in NOT_FILES]
    targets += TEE.findall(bare)
    for target in targets:
        if inside_repository(target, folder):
            return f"it writes {target} in the repository from the shell: edit it with the editing tool"
    if IN_PLACE.search(line):
        paired = line.count(QUOTE) % QUOTES_A_PAIR == 0
        words = shlex.split(line, posix=True) if paired else line.split()
        files = [word for word in words if names_a_file(word, folder)]
        if any(inside_repository(word, folder) for word in files):
            return "it edits a file of the repository in place: edit it with the editing tool"
    return None


def names_a_file(word, folder):
    """Whether a word of a command names a file that is there, as an edit in place edits only such files: never an
    option, an editor's expression such as s/old/new/, or the command's own name."""
    if not word or word.startswith("-"):
        return False
    path = pathlib.Path(os.path.expanduser(word))
    if not path.is_absolute():
        path = pathlib.Path(folder) / path
    return path.is_file()


def inline_writes(command):
    """Why an inline script writes files; None where there is none or it only reads."""
    if INLINE.search(command) and WRITES.search(command):
        return "an inline script writes files: save the script in /tmp/claude/llamatron/scripts/ and run it by its path"
    return None


def refusal(command, folder):
    """Why B4 refuses a command, or None where it passes."""
    line = first_line(command)
    return chained(line) or written(line, folder) or inline_writes(command)


def code_files(folders):
    """Every file of code in the folders, without what a build makes."""
    for folder in folders:
        for parent, names, files in os.walk(folder):
            names[:] = [name for name in names if name != BUILD_OUTPUT]
            for name in files:
                if name.endswith(CODE_FILES):
                    yield pathlib.Path(parent) / name


def is_older(built_at, folders):
    """Whether a file of code in the folders changed after the last whole build started, or there was no build."""
    if not built_at.exists():
        return True
    built = built_at.stat().st_mtime
    return any(path.stat().st_mtime > built for path in code_files(folders))


def verifies_an_old_build(command):
    """Whether the command checks code that the program has not been built from."""
    return bool(VERIFIES.search(unquoted(first_line(command)))) and is_older(BUILT_AT, CODE_FOLDERS)


def refuse_to_stop(asked):
    """Refuse to let the turn end while the program is older than the code, once."""
    if asked.get(REFUSED_ALREADY) or not is_older(BUILT_AT, CODE_FOLDERS):
        return
    print(json.dumps({STOP_DECISION: BLOCK, STOP_REASON: f"refused by {BUILD_RULE}: {OLDER}"}))


def main():
    asked = json.load(sys.stdin)
    if STOP in sys.argv:
        refuse_to_stop(asked)
        return
    command = asked.get(TOOL_INPUT, {}).get(COMMAND, "")
    folder = asked.get(FOLDER) or os.getcwd()
    why = refusal(command, folder)
    rule = RULE
    if why is None and verifies_an_old_build(command):
        why = OLDER
        rule = BUILD_RULE
    if why is None:
        return
    answer = {
        OUTPUT: {
            EVENT: EVENT_NAME,
            DECISION: DENY,
            REASON: f"refused by {rule}: {why}",
        }
    }
    print(json.dumps(answer))


if __name__ == "__main__":
    main()
