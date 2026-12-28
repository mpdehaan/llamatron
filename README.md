# Llamatron

Llamatron is a music production environment that is essentially a hybrid between
traditional DAW and Tracker platforms.

It is highly music theory aware, and contains numerous built-in synthesizers
and can drive external synthesizers through realtime MIDI.  On a Mac it also plays
VST3 plugins, both instruments and effects.  It supports rendering
to WAV and export of Ableton-compatible Live sets.  Songs can be created in llamatron
or can be imported from MIDI.

The entire system is designed for both intentional composition and live performance.
All patterns and synthesizer configurations can be live edited.

Llamatron's built-in synth (not a VST) is semi-modular, though approaches modular systems
with interchangable components.  It has various percussion engines, slightly 
favoring classic synths, classic effects, and a weird mix of
digital glitch/IDM/noise type instruments, all described in the web
documentation.

Llamatron can also record video demos of any song for easy sharing on YouTube.

## Installing

Llamatron runs on a Mac or on Linux, and is built from its source:

```
git clone https://github.com/mpdehaan/llamatron.git
cd llamatron
sh setup.sh
./llamatron.sh
```

`sh setup.sh` installs what llamatron needs, asking nothing, and builds it. Run
it once. After a `git pull`, run `make build`. `make` alone lists every command
for playing llamatron. [Installing](docs/INSTALLING.md) says more, and how to add
FluidSynth, which most of the demos play through.

## More Info

**The user guide:
[mpdehaan.github.io/llamatron](https://mpdehaan.github.io/llamatron/)**

## License

llamatron is licensed under the GNU General Public License, version 3 or any
later version. See [LICENSE](LICENSE) for details.

## Development / Contribution / Roadmap / Ideas / Conversation

Claude is involved in nearly everything in this version, though most of these
ideas go back decades.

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
in [Testing](development/developer_docs/TESTING.md). `make -f Makefile.dev`
lists every command for working on it.

## Credits

llamatron is Copyright (C) 2026 Michael DeHaan, released under the GNU General
Public License, version 3 or later. It has benefited from research and work
from other open source projects, each listed with its link and license in
[Credits](docs/CREDITS.md).

## Author

Michael DeHaan <michael @ michaeldehaan.net> home.laserllama.net
laserllama.substack.com
