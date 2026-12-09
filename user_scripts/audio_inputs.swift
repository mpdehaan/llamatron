// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// Lists the audio input devices, a line each: the id screencapture records from, a tab, then the device's name.
// record.sh runs it with swift, which every Mac with Xcode's command line tools has.

import AVFoundation

let session = AVCaptureDevice.DiscoverySession(
    deviceTypes: [.microphone, .external], mediaType: .audio, position: .unspecified)
for device in session.devices {
    print(device.uniqueID + "\t" + device.localizedName)
}
