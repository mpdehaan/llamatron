# llamatron: a music program
# Copyright (C) 2026  Michael DeHaan
# SPDX-License-Identifier: GPL-3.0-or-later
"""No crate of the program uses a development tool's crate, so that nothing of a tool is built into llamatron.

The program is built from the crates directly under src/; the development tools are the crates under
src/development/. A program crate's manifest that named a tool's crate would compile the tool into
src/target/release/llamatron, so this test reads every program crate's manifest and fails where one does.
"""

from pathlib import Path
import re
import unittest

ROOT = Path(__file__).resolve().parents[2]
WORKSPACE = ROOT / 'src'
TOOLS = WORKSPACE / 'development'
MANIFEST = 'Cargo.toml'
ENCODING = 'utf-8'
PACKAGE_NAME = re.compile(r'^name\s*=\s*"([^"]+)"', re.MULTILINE)


def manifests_under(folder):
    """Return the manifest of each crate standing directly in a folder."""
    return sorted(folder.glob('*/' + MANIFEST))


def package_name(manifest):
    """Return the name a crate's manifest gives its package."""
    return PACKAGE_NAME.search(manifest.read_text(encoding=ENCODING)).group(1)


class ToolsStayOutOfTheProgram(unittest.TestCase):

    def test_no_program_crate_names_a_tool_crate(self):
        tools = [package_name(manifest) for manifest in manifests_under(TOOLS)]
        self.assertTrue(tools, 'no development tool found under src/development/')
        named = []
        for manifest in manifests_under(WORKSPACE):
            text = manifest.read_text(encoding=ENCODING)
            named.extend((manifest.parent.name, tool) for tool in tools if tool in text)
        self.assertEqual(named, [])


if __name__ == '__main__':
    unittest.main()
