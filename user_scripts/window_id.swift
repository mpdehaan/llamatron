// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// Prints the id of the first window on screen that the program named on the command line owns, the id screencapture
// records; prints nothing where it has none yet. record.sh runs it with swift, which every Mac with Xcode's command
// line tools has.

import CoreGraphics

let owner = CommandLine.arguments.dropFirst().first ?? ""
let options = CGWindowListOption(arrayLiteral: .optionOnScreenOnly, .excludeDesktopElements)
let windows = CGWindowListCopyWindowInfo(options, kCGNullWindowID) as? [[String: Any]] ?? []
// Layer 0 holds a program's ordinary windows; its menu bar and its other panels stand on higher layers.
let found = windows.first { window in
    window[kCGWindowOwnerName as String] as? String == owner
        && window[kCGWindowLayer as String] as? Int == 0
}
if let id = found?[kCGWindowNumber as String] as? Int {
    print(id)
}
