# Llamatron

Llamatron is the sixth iteration of Michael DeHaan's project to enable faster
complex compositions and random music through science, now with live
performance and synthesis.

On the surface Llamatron is a "tracker", with many features ordinary trackers
lack. It is heavily inspired by Ableton Live, the Elektron Monomachine, and
the Sequentix Cirklon.

Llamatron does not fit cleanly into normal music categories; it is best
understood by browsing the examples on the website and watching the demos on
YouTube. A song can be finished entirely in llamatron, played on its built-in
synths or through MIDI and recorded or exported as audio, or taken to Ableton
Live or another DAW; Live is not required.

Llamatron plays its songs in real time and keeps playing while they are
edited, each change heard at the next bar, the next pass of a clip or at once.
It sends realtime MIDI to hardware and software synthesizers, plays its own
built-in synths, and plays samples through FluidSynth, all at once if a song
wants.

Llamatron imports MIDI, exports MIDI in several variations, exports WAV audio,
and exports Ableton Live sets rendered from its music-theory oriented object
structures.

Its built-in synth (not a VST) is semi-modular, with various percussion
engines, slightly favoring classic synths, classic effects, and a weird mix of
digital glitch/IDM/noise type instruments, all described in the web
documentation.

Llamatron can also record visualized demos of any song, with any synthesizer
setup or FluidSynth, with minimal configuration, for sharing on YouTube.

## More Info

**The user guide:
[mpdehaan.github.io/llamatron](https://mpdehaan.github.io/llamatron/)**

![The main screen of the tracker](docs/screenshots/main.svg)

Watch the visualizers play a song on YouTube:

[![llamatron's visualizers, on
YouTube](https://img.youtube.com/vi/yt9NffJ1HF4/hqdefault.jpg)](https://www.youtube.com/watch?v=yt9NffJ1HF4)

[![The Density demo, edm_density.yml, on
YouTube](https://img.youtube.com/vi/68vSj5sSW3c/hqdefault.jpg)](https://www.youtube.com/watch?v=68vSj5sSW3c)

## License

llamatron is licensed under the GNU General Public License, version 3 or any
later version. See [LICENSE](LICENSE) for details.

## Development / Contribution / Roadmap / Ideas / Conversation

Against my better judgment Claude is involved in nearly everything in this
version, and it's been doing a fantastic job. Most of these ideas go back a
long time.

This is a personal project, and it's going to be opinionated at times. I am
not interested in collaborative development, code preferences, tech
preferences, or criticism, but I enjoy ideas and conversation, and for feature
ideas maybe I can ask Claude to implement them in a way others can share.
Please do not use GitHub for conversation, bugs, or requests. I want to keep
things relatively focused.

More ideas around generation, arps and so on are in the pipe.

## Developer Documentation

How the code is put together and how to change it is in the
[Developer Guide](development/developer_docs/DEVELOPER_GUIDE.md), and how it is checked
in [Testing](development/developer_docs/TESTING.md).

## Credits

llamatron is Copyright (C) 2026 Michael DeHaan, released under the GNU General
Public License, version 3 or later. It has benefited from research and work
from other open source projects, each listed with its link and license in
[Credits](docs/CREDITS.md).

## Author

Michael DeHaan <michael @ michaeldehaan.net> home.laserllama.net
laserllama.substack.com
