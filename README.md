# Llamatron

Llamatron is the sixth iteration of Michael DeHaan's project to enable faster
complex compositions and random music through science, now with live
performance and synthesis.

On the surface Llamatron is a "tracker", though it has many advanced features
not found in ordinary trackers. It is heavily inspired by Ableton Live, the
Elektron Monomachine, and the Sequentix Cirklon.

Llamatron is best understood by browsing the examples on the website and
watching the videos on YouTube to hear what the demos produce; it does not
fit cleanly into normal music categories. A song can be finished entirely in
llamatron, played on its built-in synths or through MIDI and recorded or
exported as audio, or taken to Ableton Live or another DAW to be finished
there; Live is not required.

Llamatron plays its songs in real time, and keeps playing while they are
edited: each change is heard at the next bar, the next pass of a clip or at
once. It sends realtime MIDI to hardware and software synthesizers, plays its
own built-in synths, and plays samples through FluidSynth, all at once if a
song wants.

Llamatron also imports MIDI, exports MIDI in several variations, exports WAV
audio, and exports Ableton Live sets rendered from its music-theory oriented
object structures.

More impressively, it contains an extremely powerful built-in synth (not a
VST) with a semi-modular architecture and various percussion engines, slightly
favoring classic synths, classic effects, and a weird mix of digital
glitch/IDM/noise type instruments, all described in the web documentation.

Llamatron can also record visualized demos of any song, with any synthesizer
setup or FluidSynth, with minimal configuration, so llamatron songs can be
engaging on YouTube, which may suit modern audiences better than SoundCloud.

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

Have ideas for llamatron? I enjoy conversation!

This is a personal project, and it's going to be opinionated at times. I am
not interested in collaborative development, code preferences, tech
preferences, or criticism, but I'm always interested in ideas and
conversation. For feature ideas, maybe I can ask Claude to implement them in a
way others can share. Please do not use GitHub for conversation, bugs, or
requests. If you have a cool idea we can see what makes sense, though I want
to keep things relatively focused.

More ideas around generation, arps and so on are in the pipe, and this will
continue to evolve.

## Developer Documentation

How the code is put together and how to change it is in the
[Developer Guide](developer_docs/DEVELOPER_GUIDE.md), and how it is checked
in [Testing](developer_docs/TESTING.md).

## Credits

In addition to llamatron, Copyright (C) 2026 Michael DeHaan, released under
the GNU General Public License, version 3 or later, this code has benefited
from research and work from other open source projects, each listed with its
link and license in [Credits](docs/CREDITS.md).

## Author

Michael DeHaan <michael @ michaeldehaan.net> home.laserllama.net
laserllama.substack.com
