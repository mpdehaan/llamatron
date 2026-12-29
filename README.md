# Llamatron

Llamatron is a unique digital audio workstation (DAW) for composing, playing, and performing
both electronic and popular music.

Most-significantly, llamatron is a highly music-theory aware platform. It is scale aware, and stores 
notes relative to their scale natively, and natively understands chord types.  Like many newer modern DAWs, llamatron is grid based, 
but uses clips that can contain multiple patterns with different directions and repeats, and each pattern can be reused between clips. 

Llamatron contains arpeggiators, but also understands how to apply automatic voice leading and playing styles
for multiple instruments, many playing style behaviors of which are dovetailed into our built-in physically modelled guitar implementation, rather than
building a separate system that must translate all of this through MIDI in two parts.

Additional timing and phrasing controls provide other ways of boosting realism in genres that seek it.  When looking at one pattern, it is easy to overlay
the chords from another and the notes from a third, and scene views provide orchestration-like overviews to see how a whole composition is coming
together.

The entire system is deeply integrated with itself, and designed around those needs, rather than trying to replicate workflows of existing 
popular systems - no convention is considered sacrosanct.

Llamatron has many built-in synthesizers and effects, works with external MIDI
devices and can capture audio from audio interfaces.  It can export MIDI and
WAVs, either as complete files or in stem formats.

The built-in synthesizers are high quality and are often based on academic 
research, circuit diagrams in the public domain, and de novo physical modelling implementations - but also 
in many places derive from prior open source project implementations listed in the
credits.  The built-in synthesis platform is modular, 
with widely replaceable components, amplifiers, envelopes, LFOs and filters. 
All of these are carefully hand curated.  External VST3 synths and effects are also
supported (though currently lack automation).  Built-in engines are forever evolving but much
is already present. If you have no plugins installed on your system,
you do not need them - nothing else is needed to create and mix complete tracks.

The entire system is designed for both intentional composition and live performance.
All patterns and synthesizer configurations can be live edited.

Llamatron can also record video demos of any song for easy sharing on YouTube.

## Installing

Llamatron runs on a Mac or on Linux, and is built from its source:

```
git clone https://github.com/mpdehaan/llamatron.git
cd llamatron
sh setup.sh
./llamatron.sh
```

Some features are not supported on Linux - VST3 plugins, external MIDI, recording from audio
interfaces, video recording, and the CoreMIDI timing improvements in particular. 

See [Installing](docs/INSTALLING.md) for more detailed instructions.
GitHub releases will allow for direct binary downloads (for Mac) soon.

## More Info

**The user guide:
[mpdehaan.github.io/llamatron](https://mpdehaan.github.io/llamatron/)**

## License

llamatron is licensed under the GNU General Public License, version 3 or 
later. See [LICENSE](LICENSE) for details.

## Development / Contribution / Roadmap / Ideas / Conversation

Claude is involved in nearly everything in this version, though many of these
ideas go back decades.

This is a personal project, and it's going to be opinionated at times. I am
not interested in collaborative development, code preferences, tech
preferences, or criticism, but I greatly enjoy ideas and conversation, and for feature
ideas maybe I can ask Claude to implement them in a way others can share.
Please do not use GitHub for conversation, bugs, or requests. Email is welcome.

More ideas around generation, arps and so on are in the pipe.

## Developer Documentation

See [Developer Guide](development/developer_docs/DEVELOPER_GUIDE.md) and 
[Testing](development/developer_docs/TESTING.md). 

## Credits

llamatron is Copyright (C) 2026 Michael DeHaan, released under the GNU General
Public License, version 3 or later. It has benefited from research and 
other open source projects, each listed with its link and license in
[Credits](docs/CREDITS.md).

## Author

Michael DeHaan <michael @ michaeldehaan.net> 
home.laserllama.net
laserllama.substack.com


