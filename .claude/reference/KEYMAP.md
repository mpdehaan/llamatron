# Key Map

Written by `make -f Makefile.dev keymap` from a walk of llamatron (`llamatron-helper generate-keymap`); never edit it by hand. For
every page and dialog the walk reaches, it says what each key does with the cursor at each kind of place, as the page names
the place. The keys that work everywhere are listed once:

- `Ctrl+S` SAVE
- `Ctrl+O` OPEN
- `Ctrl+X` EXPORT
- `Ctrl+T` SILENCE
- `Ctrl+Z` UNDO
- `Ctrl+Y` REDO
- `F1` HELP
- `F3` ABOUT
- `Ctrl+C` QUIT NOW


## AboutDialog

- **anywhere**: `ENTER/ESC` close


## ArrangePage

- **scene**: `ESC` back · `←↑↓→` move · `Space` play scene · `L` loop scene · `ENTER` scene settings · `W` scene view · `C` copy scene · `Bksp` delete scene · `I` insert scene · `X` cut scene · `D` details · `Tab` cell details · `Z` visualizer · `F` fracture
- **clip**: `ESC` back · `←↑↓→` move · `Space` play clip · `L` loop clip · `ENTER` edit clip · `J` jump to pattern · `X` cut clip · `C` copy clip · `Bksp` delete clip · `M` mute · `S` solo · `I` insert scene · `D` details · `Tab` cell details · `Z` visualizer · `F` fracture
- **corner**: `ESC` back · `←↑↓→` move · `Space` play song · `L` loop song · `ENTER` song settings · `D` details · `Z` visualizer · `F` fracture
- **track plus**: `ESC` back · `←↑↓→` move · `ENTER` add track · `I` insert scene · `D` details · `Z` visualizer · `F` fracture
- **track**: `ESC` back · `←↑↓→` move · `ENTER` track settings · `C` copy track · `I` insert track · `X` cut track · `Bksp` delete track · `M` mute · `S` solo · `D` details · `Tab` cell details · `Z` visualizer · `F` fracture
- **drum track plus**: `ESC` back · `←↑↓→` move · `ENTER` add track · `I` insert scene · `D` details · `Z` visualizer · `F` fracture
- **empty**: `ESC` back · `←↑↓→` move · `ENTER` add clip · `P` add pattern · `B` blank pattern · `M` mute · `S` solo · `I` insert scene · `D` details · `Z` visualizer · `F` fracture


## ChainEditor

- **row**: `ESC` back · `↑↓` move · `A` add · `ENTER` change · `C` copy · `Bksp` remove · `M` move · `N` rename chain · `/` search
- **plus**: `ESC` back · `ENTER` add · `↑↓` move · `A` add · `N` rename chain · `/` search
- **searching**: `ESC` CANCEL · `↑↓` move · `A-Z 0-9` search · `Bksp` erase · `Tab` complete · `ENTER` keep


## ChoiceDialog

- **anywhere**: `ESC` CANCEL · `↑↓` move · `ENTER` choose · `A-Z 0-9` search


## ChordDialog

- **anywhere**: `ESC` CANCEL · `←↑↓→` move · `Tab` next list · `ENTER` choose


## ChordsEditor

- **anywhere**: `ESC` back · `←↑↓→` move · `[` dec · `]` inc · `0-9` type · `I` insert step · `D` remove step · `H` pick progression


## ClipPage

- **Patterns**: `ESC` back · `↑↓` move · `ENTER` edit · `Bksp` remove · `Tab` to tabs · `N` rename · `A` add pattern · `M` move pattern · `J` jump to pattern · `L` listen
- **anywhere**: `ESC` back · `↑↓` move · `ENTER` add · `Tab` to tabs · `N` rename · `A` add pattern · `J` jump to pattern · `L` listen
- **Tabs**: `ESC` back · `↑↓` move · `←→` move · `PgUp/PgDn` next tab · `Tab` into tab · `N` rename · `A` add pattern · `J` jump to pattern · `L` listen
- **Settings: Name**: `ESC` back · `↑↓` move · `ENTER` rename · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `N` rename · `A` add pattern · `J` jump to pattern · `L` listen
- **Velocity: Velocity**: `ESC` back · `↑↓` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `A` add pattern · `J` jump to pattern · `L` listen
- **Settings: Pattern order**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `N` rename · `A` add pattern · `J` jump to pattern · `L` listen
- **Velocity: Velocity in start**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `A` add pattern · `J` jump to pattern · `L` listen
- **Shapes: Density start**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `A` add pattern · `J` jump to pattern · `L` listen
- **Settings: Step direction**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `N` rename · `A` add pattern · `J` jump to pattern · `L` listen
- **Settings: Scale**: `ESC` back · `↑↓` move · `←→` move · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `N` rename · `A` add pattern · `J` jump to pattern · `L` listen
- **Velocity: Velocity in end**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `A` add pattern · `J` jump to pattern · `L` listen
- **Velocity: Velocity out start**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `A` add pattern · `J` jump to pattern · `L` listen
- **Shapes: Density end**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `A` add pattern · `J` jump to pattern · `L` listen
- **Shapes: Articulate start**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `A` add pattern · `J` jump to pattern · `L` listen
- **Settings: Repeat**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `N` rename · `A` add pattern · `J` jump to pattern · `L` listen
- **Settings: Grab track**: `ESC` back · `↑↓` move · `←→` move · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `N` rename · `A` add pattern · `J` jump to pattern · `L` listen
- **Velocity: Velocity in over**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` clear · `PgUp/PgDn` next tab · `Tab` to tabs · `A` add pattern · `J` jump to pattern · `L` listen
- **Velocity: Velocity out end**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `A` add pattern · `J` jump to pattern · `L` listen
- **Shapes: Density over**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `A` add pattern · `J` jump to pattern · `L` listen
- **Shapes: Articulate end**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `A` add pattern · `J` jump to pattern · `L` listen
- **Settings: Loop**: `ESC` back · `↑↓` move · `←→` move · `Space/ENTER` toggle · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `N` rename · `A` add pattern · `J` jump to pattern · `L` listen
- **Listen**: `ESC` back · `↑↓` move · `←→` move · `ENTER` listen · `Tab` to tabs · `N` rename · `A` add pattern · `J` jump to pattern · `L` listen
- **Velocity: Velocity out over**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` clear · `PgUp/PgDn` next tab · `Tab` to tabs · `A` add pattern · `J` jump to pattern · `L` listen
- **Shapes: Density then**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `A` add pattern · `J` jump to pattern · `L` listen
- **Shapes: Articulate over**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `A` add pattern · `J` jump to pattern · `L` listen
- **Settings: Follow action**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `N` rename · `A` add pattern · `J` jump to pattern · `L` listen
- **Shapes: Articulate then**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `A` add pattern · `J` jump to pattern · `L` listen
- **Settings: Morph to**: `ESC` back · `↑↓` move · `←→` move · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `N` rename · `A` add pattern · `J` jump to pattern · `L` listen


## ConfirmDialog

- **anywhere**: `ESC` NO · `←→` move · `ENTER` answer


## DrawsPage

- **AD**: `ESC` back · `↑↓` move · `Space/ENTER` open · `PgUp/PgDn` next section
- **BD**: `ESC` back · `↑↓` move · `Space/ENTER` open · `PgUp/PgDn` next section
- **CD**: `ESC` back · `↑↓` move · `Space/ENTER` open · `PgUp/PgDn` next section
- **DD**: `ESC` back · `↑↓` move · `Space/ENTER` open · `PgUp/PgDn` next section
- **ED**: `ESC` back · `↑↓` move · `Space/ENTER` open · `PgUp/PgDn` next section
- **FD**: `ESC` back · `↑↓` move · `Space/ENTER` open · `PgUp/PgDn` next section
- **GD**: `ESC` back · `↑↓` move · `Space/ENTER` open · `PgUp/PgDn` next section
- **HD**: `ESC` back · `↑↓` move · `Space/ENTER` open · `PgUp/PgDn` next section


## ExportDialog

- **anywhere**: `ESC` CANCEL · `↑↓` move · `ENTER` choose · `A-Z 0-9` search


## FilePage

- **Tabs**: `ESC` back · `↑↓` move · `←→` move · `Tab` into tab
- **File: Title**: `ESC` back · `↑↓` move · `←→` move · `ENTER` edit · `Bksp` clear · `Tab` to tabs
- **File: Author**: `ESC` back · `↑↓` move · `←→` move · `ENTER` edit · `Bksp` clear · `Tab` to tabs
- **File: Follow action**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `Tab` to tabs
- **File: Description**: `ESC` back · `↑↓` move · `←→` move · `ENTER` edit · `Bksp` clear · `Tab` to tabs
- **File: Drum octave**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `Bksp` reset · `Tab` to tabs
- **File: Notes**: `ESC` back · `↑↓` move · `←→` move · `ENTER` edit · `Tab` to tabs
- **File: Octave**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `Bksp` reset · `Tab` to tabs
- **File: Protected**: `ESC` back · `↑↓` move · `←→` move · `Space/ENTER` toggle · `Bksp` reset · `Tab` to tabs
- **File: Step size**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `Tab` to tabs
- **File: Octave labels**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `Tab` to tabs
- **New**: `ESC` back · `↑↓` move · `←→` move · `ENTER` new · `Tab` to tabs
- **File: Visualizer**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Tab` to tabs
- **File: Hide Visualizers**: `ESC` back · `↑↓` move · `←→` move · `ENTER` choose · `Tab` to tabs
- **Open**: `ESC` back · `↑↓` move · `←→` move · `ENTER` OPEN · `Tab` to tabs
- **Save**: `ESC` back · `↑↓` move · `←→` move · `ENTER` SAVE · `Tab` to tabs
- **Save As**: `ESC` back · `↑↓` move · `←→` move · `ENTER` save as · `Tab` to tabs


## GeneratorEditor

- **arp Name**: `ESC` back · `↑↓` move · `ENTER` rename · `N` rename
- **arp Enabled**: `ESC` back · `↑↓` move · `Space/ENTER` toggle · `N` rename
- **arp Step**: `ESC` back · `↑↓` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `N` rename
- **arp Order**: `ESC` back · `↑↓` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `N` rename
- **arp Octave range**: `ESC` back · `↑↓` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `N` rename
- **arp Octave jump**: `ESC` back · `↑↓` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `N` rename
- **arp Offsets**: `ESC` back · `↑↓` move · `ENTER` edit · `Bksp` clear · `N` rename
- **arp Restart**: `ESC` back · `↑↓` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `N` rename
- **shapes Name**: `ESC` back · `↑↓` move · `ENTER` rename · `PgUp/PgDn` next section · `N` rename
- **shapes Enabled**: `ESC` back · `↑↓` move · `Space/ENTER` toggle · `PgUp/PgDn` next section · `N` rename
- **shapes Density**: `ESC` back · `↑↓` move · `Space/ENTER` open · `PgUp/PgDn` next section · `N` rename
- **shapes Swell**: `ESC` back · `↑↓` move · `Space/ENTER` open · `PgUp/PgDn` next section · `N` rename
- **shapes Articulate**: `ESC` back · `↑↓` move · `Space/ENTER` open · `PgUp/PgDn` next section · `N` rename
- **chords Name**: `ESC` back · `↑↓` move · `ENTER` rename · `N` rename
- **chords Enabled**: `ESC` back · `↑↓` move · `Space/ENTER` toggle · `N` rename
- **chords Mode**: `ESC` back · `↑↓` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `N` rename
- **chords Every**: `ESC` back · `↑↓` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `N` rename
- **chords Chords**: `ESC` back · `↑↓` move · `ENTER` edit · `N` rename
- **chords Voice leading**: `ESC` back · `↑↓` move · `Space/ENTER` toggle · `Bksp` reset · `N` rename
- **chords Lowest octave**: `ESC` back · `↑↓` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `N` rename
- **chords Highest octave**: `ESC` back · `↑↓` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `N` rename
- **chords Keep the root in the bass**: `ESC` back · `↑↓` move · `Space/ENTER` toggle · `Bksp` reset · `N` rename
- **chords Restart**: `ESC` back · `↑↓` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `N` rename


## GeneratorListPage

- **plus**: `ESC` back · `ENTER` add · `↑↓` move · `A` add · `/` search
- **searching**: `ESC` CANCEL · `↑↓` move · `A-Z 0-9` search · `Bksp` erase · `Tab` complete · `ENTER` keep


## GeneratorsPage

- **generator arp**: `ESC` back · `↑↓` move · `A` add · `ENTER` edit · `N` rename · `C` copy · `Bksp` delete · `M` move · `S` sort · `/` search
- **searching**: `ESC` CANCEL · `↑↓` move · `A-Z 0-9` search · `Bksp` erase · `Tab` complete · `ENTER` keep
- **generator shapes**: `ESC` back · `↑↓` move · `A` add · `ENTER` edit · `N` rename · `C` copy · `Bksp` delete · `M` move · `S` sort · `/` search
- **generator chain**: `ESC` back · `↑↓` move · `A` add · `ENTER` edit · `N` rename · `C` copy · `Bksp` delete · `M` move · `S` sort · `/` search
- **plus**: `ESC` back · `ENTER` add · `↑↓` move · `A` add · `/` search
- **generator chords**: `ESC` back · `↑↓` move · `A` add · `ENTER` edit · `N` rename · `C` copy · `Bksp` delete · `M` move · `S` sort · `/` search


## GridChoiceDialog

- **anywhere**: `ESC` CANCEL · `←↑↓→` move · `ENTER` choose


## GrooveEditor

- **anywhere**: `ESC` back · `←→` move · `[` dec · `]` inc · `0-9` type · `I` insert cell · `D` remove cell · `S` cell length · `Bksp` clear · `N` rename


## GroovesPage

- **row**: `ESC` back · `↑↓` move · `A` add · `ENTER` view · `C` copy · `/` search
- **searching**: `ESC` CANCEL · `↑↓` move · `A-Z 0-9` search · `Bksp` erase · `Tab` complete · `ENTER` keep
- **plus**: `ESC` back · `ENTER` add · `↑↓` move · `A` add · `/` search


## GroupedChoiceDialog

- **anywhere**: `ESC` CANCEL · `↑↓` move · `Space/ENTER` open · `PgUp/PgDn` next section · `A-Z 0-9` search


## GuitarBarEditor

- **anywhere**: `ESC` back · `←→` move · `[` dec · `]` inc · `Space/ENTER` accent · `I` insert cell · `D` remove cell · `S` cell length · `R` ready-made


## HelpDialog

- **anywhere**: `ENTER/ESC` close


## InstrumentEditor

- **Tabs**: `ESC` back · `↑↓` move · `←→` move · `PgUp/PgDn` next tab · `Tab` into tab · `P` preview · `K` keyswitch map · `L` listen · `I` track
- **Sides**: `ESC` back · `↑↓` move · `←→` move · `Tab` to tabs · `P` preview · `K` keyswitch map · `L` listen · `I` track
- **Instrument Settings: Engine**: `ESC` back · `↑↓` move · `[` dec · `]` inc · `ENTER` choose · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `L` listen · `I` track
- **Voice: GM sound**: `ESC` back · `↑↓` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` clear · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `L` listen · `I` track
- **Instrument Settings: Default velocity**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `L` listen · `I` track
- **Voice: Channel**: `ESC` back · `↑↓` move · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `L` listen · `I` track
- **FX: FX 1**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `R` reset · `L` listen · `I` track
- **Instrument Settings: Accent**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `L` listen · `I` track
- **Instrument Settings: Mixer No.**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `L` listen · `I` track
- **Preview pattern**: `ESC` back · `↑↓` move · `←→` move · `ENTER` preview · `Tab` to tabs · `P` preview · `K` keyswitch map · `L` listen · `I` track
- **FX: FX 2**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `R` reset · `L` listen · `I` track
- **Instrument Settings: Velocity**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `L` listen · `I` track
- **Instrument Settings: Pan**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `L` listen · `I` track
- **Keyswitch Map**: `ESC` back · `↑↓` move · `←→` move · `ENTER` keyswitch map · `Tab` to tabs · `P` preview · `K` keyswitch map · `L` listen · `I` track
- **Listen**: `ESC` back · `↑↓` move · `←→` move · `ENTER` listen · `Tab` to tabs · `P` preview · `K` keyswitch map · `L` listen · `I` track
- **Oscillators: Osc Type**: `ESC` back · `↑↓` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `L` listen · `I` track
- **Filter: Filter Type**: `ESC` back · `↑↓` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `R` reset · `L` listen · `I` track
- **Oscillators: Kick**: `ESC` back · `↑↓` move · `←→` move · `ENTER` rename · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `R` reset · `L` listen · `I` track
- **Amp: Amp Type**: `ESC` back · `↑↓` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `R` reset · `L` listen · `I` track
- **Oscillators: Kick 2**: `ESC` back · `↑↓` move · `←→` move · `ENTER` rename · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `R` reset · `L` listen · `I` track
- **Oscillators: Machine**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `R` reset · `L` listen · `I` track
- **Amp: Volume**: `ESC` back · `↑↓` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `R` reset · `L` listen · `I` track
- **Oscillators: Snare**: `ESC` back · `↑↓` move · `←→` move · `ENTER` rename · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `R` reset · `L` listen · `I` track
- **Oscillators: Model**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `R` reset · `L` listen · `I` track
- **Oscillators: Level**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `R` reset · `L` listen · `I` track
- **Amp: Amp Response**: `ESC` back · `↑↓` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `R` reset · `L` listen · `I` track
- **Modulators: LFO 1 type**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `R` reset · `L` listen · `I` track
- **Oscillators: Karplus**: `ESC` back · `↑↓` move · `←→` move · `ENTER` rename · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `R` reset · `L` listen · `I` track
- **Oscillators: Pitch**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `R` reset · `L` listen · `I` track
- **Oscillators: Pan**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `R` reset · `L` listen · `I` track
- **Amp: Amp Amount**: `ESC` back · `↑↓` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `R` reset · `L` listen · `I` track
- **Modulators: LFO 2 type**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `R` reset · `L` listen · `I` track
- **Modulators: LFO 1 shape**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `R` reset · `L` listen · `I` track
- **Mod Matrix: 2**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `R` reset · `L` listen · `I` track
- **Oscillators: Low tom**: `ESC` back · `↑↓` move · `←→` move · `ENTER` rename · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `R` reset · `L` listen · `I` track
- **Oscillators: Color**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `R` reset · `L` listen · `I` track
- **Oscillators: Decay**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `R` reset · `L` listen · `I` track
- **Oscillators: Choke**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `R` reset · `L` listen · `I` track
- **Modulators: LFO 2 shape**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `R` reset · `L` listen · `I` track
- **Modulators: LFO 3 type**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `R` reset · `L` listen · `I` track
- **Mod Matrix: 1**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `R` reset · `L` listen · `I` track
- **Modulators: LFO 1 sync**: `ESC` back · `↑↓` move · `←→` move · `Space/ENTER` toggle · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `R` reset · `L` listen · `I` track
- **Mod Matrix: 3**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `R` reset · `L` listen · `I` track
- **Oscillators: Mid tom**: `ESC` back · `↑↓` move · `←→` move · `ENTER` rename · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `R` reset · `L` listen · `I` track
- **Oscillators: Shape**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `R` reset · `L` listen · `I` track
- **Oscillators: Overlap**: `ESC` back · `↑↓` move · `←→` move · `Space/ENTER` toggle · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `R` reset · `L` listen · `I` track
- **Modulators: LFO 2 sync**: `ESC` back · `↑↓` move · `←→` move · `Space/ENTER` toggle · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `R` reset · `L` listen · `I` track
- **Modulators: LFO 3 shape**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `R` reset · `L` listen · `I` track
- **Modulators: LFO 4 type**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `R` reset · `L` listen · `I` track
- **Modulators: LFO 1 speed**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `R` reset · `L` listen · `I` track
- **Mod Matrix: 4**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `R` reset · `L` listen · `I` track
- **Oscillators: High tom**: `ESC` back · `↑↓` move · `←→` move · `ENTER` rename · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `R` reset · `L` listen · `I` track
- **Oscillators: Sweep**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `R` reset · `L` listen · `I` track
- **Oscillators: Note**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `R` reset · `L` listen · `I` track
- **Modulators: LFO 2 speed**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `R` reset · `L` listen · `I` track
- **Modulators: LFO 3 sync**: `ESC` back · `↑↓` move · `←→` move · `Space/ENTER` toggle · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `R` reset · `L` listen · `I` track
- **Modulators: LFO 4 shape**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `R` reset · `L` listen · `I` track
- **Modulators: LFO 1 rate**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `R` reset · `L` listen · `I` track
- **Mod Matrix: 5**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `R` reset · `L` listen · `I` track
- **Oscillators: Closed hat**: `ESC` back · `↑↓` move · `←→` move · `ENTER` rename · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `R` reset · `L` listen · `I` track
- **Modulators: LFO 2 rate**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `R` reset · `L` listen · `I` track
- **Modulators: LFO 3 speed**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `R` reset · `L` listen · `I` track
- **Modulators: LFO 4 sync**: `ESC` back · `↑↓` move · `←→` move · `Space/ENTER` toggle · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `R` reset · `L` listen · `I` track
- **Modulators: LFO 1 fade in**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `R` reset · `L` listen · `I` track
- **Mod Matrix: 6**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `R` reset · `L` listen · `I` track
- **Oscillators: Open hat**: `ESC` back · `↑↓` move · `←→` move · `ENTER` rename · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `R` reset · `L` listen · `I` track
- **Modulators: LFO 2 fade in**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `R` reset · `L` listen · `I` track
- **Modulators: LFO 3 rate**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `R` reset · `L` listen · `I` track
- **Modulators: LFO 4 speed**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `R` reset · `L` listen · `I` track
- **Modulators: LFO 1 restart**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `R` reset · `L` listen · `I` track
- **Oscillators: Rim**: `ESC` back · `↑↓` move · `←→` move · `ENTER` rename · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `R` reset · `L` listen · `I` track
- **Modulators: LFO 2 restart**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `R` reset · `L` listen · `I` track
- **Modulators: LFO 3 fade in**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `R` reset · `L` listen · `I` track
- **Modulators: LFO 4 rate**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `R` reset · `L` listen · `I` track
- **Modulators: LFO 1 on**: `ESC` back · `↑↓` move · `←→` move · `Space/ENTER` toggle · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `R` reset · `L` listen · `I` track
- **Oscillators: Clap**: `ESC` back · `↑↓` move · `←→` move · `ENTER` rename · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `R` reset · `L` listen · `I` track
- **Modulators: LFO 2 on**: `ESC` back · `↑↓` move · `←→` move · `Space/ENTER` toggle · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `R` reset · `L` listen · `I` track
- **Modulators: LFO 3 restart**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `R` reset · `L` listen · `I` track
- **Modulators: LFO 4 fade in**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `R` reset · `L` listen · `I` track
- **Oscillators: Cowbell**: `ESC` back · `↑↓` move · `←→` move · `ENTER` rename · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `R` reset · `L` listen · `I` track
- **Modulators: LFO 3 on**: `ESC` back · `↑↓` move · `←→` move · `Space/ENTER` toggle · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `R` reset · `L` listen · `I` track
- **Modulators: LFO 4 restart**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `R` reset · `L` listen · `I` track
- **Modulators: LFO 4 on**: `ESC` back · `↑↓` move · `←→` move · `Space/ENTER` toggle · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `P` preview · `K` keyswitch map · `R` reset · `L` listen · `I` track


## KeyswitchDialog

- **anywhere**: `ESC` CANCEL · `↑↓` move · `Space` toggle · `0-9` toggle · `ENTER` done


## KeyswitchMapDialog

- **anywhere**: `ESC` CANCEL · `↑↓` move · `→` note · `N` rename · `ENTER` note · `Bksp` clear


## MainPage

- **anywhere**: `F` File/Global · `S` Songs · `W` Wizard · `P` Patterns · `G` Generators · `Z` Scales · `V` Grooves · `M` Mixers · `D` Draws · `A` Arrange · `O` OPEN · `X` EXPORT · `L` LOAD MIDI · `Q` QUIT · `←↑↓→` move · `ENTER` open


## MessageDialog

- **anywhere**: `ENTER` close


## MixersPage

- **Tabs**: `ESC` back · `↑↓` move · `←→` move · `PgUp/PgDn` next tab · `Tab` into tab
- **Mixer 1: Volume**: `ESC` back · `↑↓` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Mixer 2: Volume**: `ESC` back · `↑↓` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Mixer 1: Mute**: `ESC` back · `↑↓` move · `Space/ENTER` toggle · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Mixer 2: Mute**: `ESC` back · `↑↓` move · `Space/ENTER` toggle · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Mixer 3: Volume**: `ESC` back · `↑↓` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Mixer 1: Character**: `ESC` back · `↑↓` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Mixer 2: Character**: `ESC` back · `↑↓` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Mixer 3: Mute**: `ESC` back · `↑↓` move · `Space/ENTER` toggle · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Mixer 4: Volume**: `ESC` back · `↑↓` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Mixer 1: Amp Amount**: `ESC` back · `↑↓` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Mixer 2: Amp Amount**: `ESC` back · `↑↓` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Mixer 3: Character**: `ESC` back · `↑↓` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Mixer 4: Mute**: `ESC` back · `↑↓` move · `Space/ENTER` toggle · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Master: Volume**: `ESC` back · `↑↓` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Mixer 1: Plays**: `ESC` back · `↑↓` move · `PgUp/PgDn` next tab · `Tab` to tabs
- **Mixer 2: Plays**: `ESC` back · `↑↓` move · `PgUp/PgDn` next tab · `Tab` to tabs
- **Mixer 3: Amp Amount**: `ESC` back · `↑↓` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Mixer 4: Character**: `ESC` back · `↑↓` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Master: Character**: `ESC` back · `↑↓` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Mixer 1: FX 1**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Mixer 2: FX 1**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Mixer 3: Plays**: `ESC` back · `↑↓` move · `PgUp/PgDn` next tab · `Tab` to tabs
- **Mixer 4: Amp Amount**: `ESC` back · `↑↓` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Master: Amp Amount**: `ESC` back · `↑↓` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Mixer 1: FX 2**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Mixer 2: FX 2**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Mixer 3: FX 1**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Mixer 4: Plays**: `ESC` back · `↑↓` move · `PgUp/PgDn` next tab · `Tab` to tabs
- **Master: FX 1**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Mixer 1: FX 3**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Mixer 2: FX 3**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Mixer 3: FX 2**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Mixer 4: FX 1**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Master: FX 2**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Mixer 1: FX 4**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Mixer 2: FX 4**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Mixer 3: FX 3**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Mixer 4: FX 2**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Master: FX 3**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Mixer 3: FX 4**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Mixer 4: FX 3**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Master: FX 4**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Mixer 4: FX 4**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs


## NewPatternDialog

- **anywhere**: `ESC` CANCEL · `↑↓` move · `[` dec · `]` inc · `Bksp` reset · `ENTER` OK


## NotesPage

- **anywhere**: `ESC` CANCEL · `←↑↓→` move · `ENTER` new line · `Bksp` erase · `Tab` Save or CANCEL


## OffsetsEditor

- **anywhere**: `ESC` back · `←→` move · `[` dec · `]` inc · `0-9` type · `Space/ENTER` silent · `I` insert step · `D` remove step


## OpenPage

- **row**: `ESC` back · `↑↓` move · `ENTER` open · `/` search
- **searching**: `ESC` CANCEL · `↑↓` move · `A-Z 0-9` search · `Bksp` erase · `Tab` complete · `ENTER` keep


## PatternEditor

- **anywhere**: `ESC` back · `←↑↓→` move · `Home/End` ends · `Tab` to editor · `S` size · `M` munge · `R` reconfigure · `O` load over · `L` listen · `N` rename · `Space/ENTER` note · `H` chord · `K` keyswitch · `[` shrink · `]` stretch · `X` split · `.` #/b · `Bksp` erase · `G` grab · `E` entry size


## PatternsPage

- **pattern**: `ESC` back · `↑↓` move · `ENTER` edit · `G` group · `A` add · `N` rename · `C` copy · `Bksp` delete · `M` move · `S` sort · `L` listen · `Tab` to tabs · `PgUp/PgDn` next tab · `/` search
- **tabs**: `ESC` back · `↑↓` move · `←→` move · `A` add · `N` rename · `C` copy · `Bksp` ungroup · `Tab` into tab · `PgUp/PgDn` next tab · `/` search
- **new group**: `ESC` back · `↑↓` move · `ENTER` new group · `Tab` to tabs · `PgUp/PgDn` next tab · `/` search
- **searching**: `ESC` CANCEL · `↑↓` move · `A-Z 0-9` search · `Bksp` erase · `Tab` complete · `ENTER` keep
- **plus**: `ESC` back · `↑↓` move · `ENTER` new pattern · `Tab` to tabs · `PgUp/PgDn` next tab · `/` search


## PickManyDialog

- **anywhere**: `ESC` CANCEL · `↑↓` move · `Space` toggle · `ENTER` done


## PromptDialog

- **anywhere**: `ESC` CANCEL · `←→` move · `ENTER` done · `Bksp` erase


## ScalePage

- **Name**: `ESC` back · `↑↓` move · `ENTER` rename · `N` rename
- **Root**: `ESC` back · `↑↓` move · `[` dec · `]` inc · `ENTER` choose · `N` rename
- **Kind**: `ESC` back · `↑↓` move · `[` dec · `]` inc · `ENTER` choose · `N` rename


## ScalesPage

- **row**: `ESC` back · `↑↓` move · `A` add · `ENTER` edit · `N` rename · `C` copy · `Bksp` delete · `M` move · `S` sort · `/` search
- **plus**: `ESC` back · `ENTER` add · `↑↓` move · `A` add · `/` search
- **searching**: `ESC` CANCEL · `↑↓` move · `A-Z 0-9` search · `Bksp` erase · `Tab` complete · `ENTER` keep


## ScenePage

- **Tabs**: `ESC` back · `↑↓` move · `←→` move · `PgUp/PgDn` next tab · `Tab` into tab · `N` rename
- **Settings: Name**: `ESC` back · `↑↓` move · `ENTER` rename · `PgUp/PgDn` next tab · `Tab` to tabs · `N` rename
- **Velocity: Velocity**: `ESC` back · `↑↓` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Settings: Section**: `ESC` back · `↑↓` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `N` rename
- **Velocity: Velocity in start**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Tempo Ramps: Tempo in start**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Settings: Repeat**: `ESC` back · `↑↓` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `N` rename
- **Velocity: Velocity in end**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Velocity: Velocity out start**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Tempo Ramps: Tempo in end**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Tempo Ramps: Tempo out start**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Shapes: Density start**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Settings: Launch together**: `ESC` back · `↑↓` move · `Space/ENTER` toggle · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `N` rename
- **Velocity: Velocity in over**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` clear · `PgUp/PgDn` next tab · `Tab` to tabs
- **Velocity: Velocity out end**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Tempo Ramps: Tempo in over**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` clear · `PgUp/PgDn` next tab · `Tab` to tabs
- **Tempo Ramps: Tempo out end**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Shapes: Density end**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Shapes: Articulate start**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Settings: Scale**: `ESC` back · `↑↓` move · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `N` rename
- **Velocity: Velocity out over**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` clear · `PgUp/PgDn` next tab · `Tab` to tabs
- **Tempo Ramps: Tempo out over**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` clear · `PgUp/PgDn` next tab · `Tab` to tabs
- **Shapes: Density over**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Shapes: Articulate end**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Settings: Groove**: `ESC` back · `↑↓` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `N` rename
- **Shapes: Articulate over**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Shapes: Density then**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Settings: Tempo**: `ESC` back · `↑↓` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `N` rename
- **Shapes: Articulate then**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs


## SongPage

- **Tabs**: `ESC` back · `↑↓` move · `←→` move · `Tab` into tab · `N` rename
- **Song: Name**: `ESC` back · `↑↓` move · `ENTER` rename · `Tab` to tabs · `N` rename
- **Song: Tempo**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `Tab` to tabs · `N` rename
- **Song: Time signature**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` edit · `Tab` to tabs · `N` rename
- **Song: Genre**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` clear · `Tab` to tabs · `N` rename
- **Song: Entry size**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `Tab` to tabs · `N` rename
- **Song: Subgenre**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` clear · `Tab` to tabs · `N` rename
- **Song: Scale**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` clear · `Tab` to tabs · `N` rename
- **Export**: `ESC` back · `↑↓` move · `←→` move · `ENTER` EXPORT · `Tab` to tabs · `N` rename
- **Song: Groove**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Tab` to tabs · `N` rename
- **Song: Visualizer**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Tab` to tabs · `N` rename
- **Song: Live response**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Tab` to tabs · `N` rename
- **Song: Default Preview Instrument**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` clear · `Tab` to tabs · `N` rename


## SongWizardPage

- **Tabs**: `ESC` back · `↑↓` move · `←→` move · `PgUp/PgDn` next tab · `Tab` into tab · `N` rename
- **Genre: Genre**: `ESC` to tabs · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `N` rename
- **Form: Song**: `ESC` to tabs · `↑↓` move · `←→` move · `ENTER` open · `PgUp/PgDn` next tab · `Tab` to tabs · `A` add
- **Genre: Subgenre**: `ESC` to tabs · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `N` rename
- **Genre: Tempo**: `ESC` to tabs · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `N` rename
- **Form: verse-1**: `ESC` to tabs · `↑↓` move · `←→` move · `ENTER` open · `PgUp/PgDn` next tab · `Tab` to tabs · `A` add · `C` copy · `Bksp` delete · `M` move
- **Form: intro**: `ESC` to tabs · `↑↓` move · `←→` move · `ENTER` open · `PgUp/PgDn` next tab · `Tab` to tabs · `A` add · `C` copy · `Bksp` delete · `M` move
- **Form: Arc**: `ESC` to list · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Band: Band**: `ESC` to tabs · `↑↓` move · `PgUp/PgDn` next tab · `Tab` to tabs
- **Genre: Scale**: `ESC` to tabs · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `N` rename
- **Genre: Name**: `ESC` to tabs · `↑↓` move · `←→` move · `ENTER` rename · `PgUp/PgDn` next tab · `Tab` to tabs · `N` rename
- **Form: pre-chorus-1**: `ESC` to tabs · `↑↓` move · `←→` move · `ENTER` open · `PgUp/PgDn` next tab · `Tab` to tabs · `A` add · `C` copy · `Bksp` delete · `M` move
- **Form: Kind**: `ESC` to list · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Band: organ**: `ESC` to tabs · `↑↓` move · `←→` move · `ENTER` open · `PgUp/PgDn` next tab · `Tab` to tabs
- **Band: guitar**: `ESC` to tabs · `↑↓` move · `←→` move · `ENTER` open · `PgUp/PgDn` next tab · `Tab` to tabs
- **Form: intro-1**: `ESC` to tabs · `↑↓` move · `←→` move · `ENTER` open · `PgUp/PgDn` next tab · `Tab` to tabs · `A` add · `C` copy · `Bksp` delete · `M` move
- **Form: Contrast**: `ESC` to list · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Composition: Chords**: `ESC` to tabs · `↑↓` move · `PgUp/PgDn` next tab · `Tab` to tabs
- **Genre: Key**: `ESC` to tabs · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `N` rename
- **Form: chorus-1**: `ESC` to tabs · `↑↓` move · `←→` move · `ENTER` open · `PgUp/PgDn` next tab · `Tab` to tabs · `A` add · `C` copy · `Bksp` delete · `M` move
- **Form: Bars**: `ESC` to list · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Band: lead**: `ESC` to tabs · `↑↓` move · `←→` move · `ENTER` open · `PgUp/PgDn` next tab · `Tab` to tabs
- **Band: Plays**: `ESC` to list · `↑↓` move · `←→` move · `Space/ENTER` toggle · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Composition: Chorus**: `ESC` to tabs · `↑↓` move · `Space/ENTER` open · `←→` move · `PgUp/PgDn` next tab · `Tab` to tabs
- **Composition: Main idea**: `ESC` to tabs · `↑↓` move · `←→` move · `ENTER` open · `PgUp/PgDn` next tab · `Tab` to tabs
- **Apply: Song**: `ESC` to tabs · `↑↓` move · `PgUp/PgDn` next tab · `Tab` to tabs
- **Form: verse-2**: `ESC` to tabs · `↑↓` move · `←→` move · `ENTER` open · `PgUp/PgDn` next tab · `Tab` to tabs · `A` add · `C` copy · `Bksp` delete · `M` move
- **Form: Chords**: `ESC` to list · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `PgUp/PgDn` next tab · `Tab` to tabs
- **Band: voices**: `ESC` to tabs · `↑↓` move · `←→` move · `ENTER` open · `PgUp/PgDn` next tab · `Tab` to tabs
- **Band: Type**: `ESC` to list · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Composition: Verse**: `ESC` to tabs · `↑↓` move · `Space/ENTER` open · `←→` move · `PgUp/PgDn` next tab · `Tab` to tabs
- **Composition: Writer**: `ESC` to list · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Composition: Shared with verse**: `ESC` to list · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Apply: Genre**: `ESC` to tabs · `↑↓` move · `PgUp/PgDn` next tab · `Tab` to tabs
- **Form: pre-chorus-2**: `ESC` to tabs · `↑↓` move · `←→` move · `ENTER` open · `PgUp/PgDn` next tab · `Tab` to tabs · `A` add · `C` copy · `Bksp` delete · `M` move
- **Form: Energy**: `ESC` to list · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Band: bass**: `ESC` to tabs · `↑↓` move · `←→` move · `ENTER` open · `PgUp/PgDn` next tab · `Tab` to tabs
- **Band: Sound**: `ESC` to list · `↑↓` move · `←→` move · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Composition: Pre-chorus**: `ESC` to tabs · `↑↓` move · `←→` move · `ENTER` open · `PgUp/PgDn` next tab · `Tab` to tabs
- **Composition: Edit Notes**: `ESC` to list · `↑↓` move · `←→` move · `ENTER` edit notes · `PgUp/PgDn` next tab · `Tab` to tabs
- **Composition: Line plan**: `ESC` to list · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Apply: Key**: `ESC` to tabs · `↑↓` move · `PgUp/PgDn` next tab · `Tab` to tabs
- **Form: chorus-2**: `ESC` to tabs · `↑↓` move · `←→` move · `ENTER` open · `PgUp/PgDn` next tab · `Tab` to tabs · `A` add · `C` copy · `Bksp` delete · `M` move
- **Form: Enters with**: `ESC` to list · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Band: drums**: `ESC` to tabs · `↑↓` move · `Space/ENTER` open · `←→` move · `PgUp/PgDn` next tab · `Tab` to tabs
- **Band: Activity**: `ESC` to list · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Composition: intro statement**: `ESC` to tabs · `↑↓` move · `PgUp/PgDn` next tab · `Tab` to tabs
- **Composition: Another Take**: `ESC` to list · `↑↓` move · `←→` move · `ENTER` another take · `PgUp/PgDn` next tab · `Tab` to tabs
- **Apply: Tempo**: `ESC` to tabs · `↑↓` move · `PgUp/PgDn` next tab · `Tab` to tabs
- **Form: solo**: `ESC` to tabs · `↑↓` move · `←→` move · `ENTER` open · `PgUp/PgDn` next tab · `Tab` to tabs · `A` add · `C` copy · `Bksp` delete · `M` move
- **Form: Fades**: `ESC` to list · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Band: Fills**: `ESC` to list · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Composition: ending statement**: `ESC` to tabs · `↑↓` move · `PgUp/PgDn` next tab · `Tab` to tabs
- **Band: Loudness**: `ESC` to list · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Listen**: `ESC` back · `↑↓` move · `←→` move · `ENTER` listen · `Tab` to tabs
- **Apply: Length**: `ESC` to tabs · `↑↓` move · `PgUp/PgDn` next tab · `Tab` to tabs
- **Form: chorus-3**: `ESC` to tabs · `↑↓` move · `←→` move · `ENTER` open · `PgUp/PgDn` next tab · `Tab` to tabs · `A` add · `C` copy · `Bksp` delete · `M` move
- **Form: Drums**: `ESC` to list · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Form: solo-1**: `ESC` to tabs · `↑↓` move · `←→` move · `ENTER` open · `PgUp/PgDn` next tab · `Tab` to tabs · `A` add · `C` copy · `Bksp` delete · `M` move
- **Band: Feel**: `ESC` to list · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Band: Looseness**: `ESC` to list · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Listen With Band**: `ESC` back · `↑↓` move · `←→` move · `ENTER` listen with band · `Tab` to tabs
- **Apply: Form**: `ESC` to tabs · `↑↓` move · `PgUp/PgDn` next tab · `Tab` to tabs
- **Form: chorus-4**: `ESC` to tabs · `↑↓` move · `←→` move · `ENTER` open · `PgUp/PgDn` next tab · `Tab` to tabs · `A` add · `C` copy · `Bksp` delete · `M` move
- **Form: Who plays**: `ESC` to list · `↑↓` move · `Space/ENTER` open · `←→` move · `PgUp/PgDn` next tab · `Tab` to tabs
- **Band: Swing**: `ESC` to list · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Band: Gives way**: `ESC` to list · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Apply: Band**: `ESC` to tabs · `↑↓` move · `PgUp/PgDn` next tab · `Tab` to tabs
- **Form: ending**: `ESC` to tabs · `↑↓` move · `←→` move · `ENTER` open · `PgUp/PgDn` next tab · `Tab` to tabs · `A` add · `C` copy · `Bksp` delete · `M` move
- **Band: Grid**: `ESC` to list · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Band: Accents**: `ESC` to list · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Apply:**: `ESC` to tabs · `↑↓` move · `PgUp/PgDn` next tab · `Tab` to tabs
- **Form: + (New)**: `ESC` to tabs · `↑↓` move · `ENTER` add · `PgUp/PgDn` next tab · `Tab` to tabs · `A` add
- **Form: ending-1**: `ESC` to tabs · `↑↓` move · `←→` move · `ENTER` open · `PgUp/PgDn` next tab · `Tab` to tabs · `A` add · `C` copy · `Bksp` delete · `M` move
- **Band: Notes**: `ESC` to list · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Form: Change**: `ESC` to list · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Form: ending-2**: `ESC` to tabs · `↑↓` move · `←→` move · `ENTER` open · `PgUp/PgDn` next tab · `Tab` to tabs · `A` add · `C` copy · `Bksp` delete · `M` move
- **Band: Range**: `ESC` to list · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs
- **Form: Second change**: `ESC` to list · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs


## SongsPage

- **current row**: `ESC` back · `↑↓` move · `A` add · `ENTER` settings · `N` rename · `C` copy · `Bksp` delete · `M` move · `S` sort · `/` search
- **plus**: `ESC` back · `ENTER` add · `↑↓` move · `A` add · `/` search
- **row**: `ESC` back · `↑↓` move · `A` add · `Space` make current · `ENTER` settings · `N` rename · `C` copy · `Bksp` delete · `M` move · `S` sort · `/` search
- **searching**: `ESC` CANCEL · `↑↓` move · `A-Z 0-9` search · `Bksp` erase · `Tab` complete · `ENTER` keep


## SoundDialog

- **anywhere**: `ESC` CANCEL · `↑↓` move · `Space/ENTER` open · `/` search


## StepRowEditor

- **anywhere**: `ESC` back · `←→` move · `Space/ENTER` toggle · `I` insert step · `D` remove step


## TrackEditor

- **Tabs**: `ESC` back · `↑↓` move · `←→` move · `PgUp/PgDn` next tab · `Tab` into tab · `N` rename · `I` instrument
- **Sides**: `ESC` back · `↑↓` move · `←→` move · `Tab` to tabs · `N` rename · `I` instrument
- **Track Settings: Name**: `ESC` back · `↑↓` move · `ENTER` rename · `PgUp/PgDn` next tab · `Tab` to tabs · `N` rename · `I` instrument
- **MIDI CCs: CC 1**: `ESC` back · `↑↓` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` clear · `PgUp/PgDn` next tab · `Tab` to tabs · `I` instrument
- **Track Settings: Kind**: `ESC` back · `↑↓` move · `←→` move · `PgUp/PgDn` next tab · `Tab` to tabs · `N` rename · `I` instrument
- **MIDI CCs: CC 2**: `ESC` back · `↑↓` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` clear · `PgUp/PgDn` next tab · `Tab` to tabs · `I` instrument
- **Chords: Voice leading**: `ESC` back · `↑↓` move · `Space/ENTER` toggle · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `I` instrument
- **Track Settings: Mute**: `ESC` back · `↑↓` move · `←→` move · `Space/ENTER` toggle · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `N` rename · `I` instrument
- **Track Settings: Transpose**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `N` rename · `I` instrument
- **MIDI CCs: CC 3**: `ESC` back · `↑↓` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` clear · `PgUp/PgDn` next tab · `Tab` to tabs · `I` instrument
- **Chords: Mode**: `ESC` back · `↑↓` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `I` instrument
- **Chords: Lowest octave**: `ESC` back · `↑↓` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `I` instrument
- **Arp: Step**: `ESC` back · `↑↓` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `I` instrument
- **Track Settings: Groove**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `N` rename · `I` instrument
- **Track Settings: Lowest octave**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `N` rename · `I` instrument
- **MIDI CCs: CC 4**: `ESC` back · `↑↓` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` clear · `PgUp/PgDn` next tab · `Tab` to tabs · `I` instrument
- **Chords: Enabled**: `ESC` back · `↑↓` move · `Space/ENTER` toggle · `PgUp/PgDn` next tab · `Tab` to tabs · `I` instrument
- **Arp: Enabled**: `ESC` back · `↑↓` move · `Space/ENTER` toggle · `PgUp/PgDn` next tab · `Tab` to tabs · `I` instrument
- **Chords: Highest octave**: `ESC` back · `↑↓` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `I` instrument
- **Arp: Order**: `ESC` back · `↑↓` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `I` instrument
- **Accompaniment: Chords from**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` clear · `PgUp/PgDn` next tab · `Tab` to tabs · `I` instrument
- **Track Settings: Highest octave**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `N` rename · `I` instrument
- **Accompaniment: Enabled**: `ESC` back · `↑↓` move · `Space/ENTER` toggle · `PgUp/PgDn` next tab · `Tab` to tabs · `I` instrument
- **Chords: Keep the root in the bass**: `ESC` back · `↑↓` move · `Space/ENTER` toggle · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `I` instrument
- **Arp: Octave range**: `ESC` back · `↑↓` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `I` instrument
- **Accompaniment: Shape chords**: `ESC` back · `↑↓` move · `←→` move · `Space/ENTER` toggle · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `I` instrument
- **Accompaniment: Mode**: `ESC` back · `↑↓` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `I` instrument
- **Accompaniment: Play strokes**: `ESC` back · `↑↓` move · `←→` move · `Space/ENTER` toggle · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `I` instrument
- **Musician: Instrument**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `I` instrument
- **Track Settings: Default velocity**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `N` rename · `I` instrument
- **Musician: Enabled**: `ESC` back · `↑↓` move · `Space/ENTER` toggle · `PgUp/PgDn` next tab · `Tab` to tabs · `I` instrument
- **Chords: Restart**: `ESC` back · `↑↓` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `I` instrument
- **Arp: Octave jump**: `ESC` back · `↑↓` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `I` instrument
- **Accompaniment: Tuning**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `I` instrument
- **Accompaniment: Bar**: `ESC` back · `↑↓` move · `←→` move · `ENTER` edit · `PgUp/PgDn` next tab · `Tab` to tabs · `I` instrument
- **Musician: Chords from**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` clear · `PgUp/PgDn` next tab · `Tab` to tabs · `I` instrument
- **Musician: Loudness**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `I` instrument
- **Timing: Restart**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `I` instrument
- **Track Settings: Accent**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `N` rename · `I` instrument
- **Timing: Enabled**: `ESC` back · `↑↓` move · `Space/ENTER` toggle · `PgUp/PgDn` next tab · `Tab` to tabs · `I` instrument
- **Arp: Offsets**: `ESC` back · `↑↓` move · `ENTER` edit · `Bksp` clear · `PgUp/PgDn` next tab · `Tab` to tabs · `I` instrument
- **Accompaniment: Position**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `I` instrument
- **Accompaniment: Let ring**: `ESC` back · `↑↓` move · `←→` move · `Space/ENTER` toggle · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `I` instrument
- **Musician: Tune from**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` clear · `PgUp/PgDn` next tab · `Tab` to tabs · `I` instrument
- **Musician: Looseness**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `I` instrument
- **Timing: Rush step**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `I` instrument
- **Phrasing: Line**: `ESC` back · `↑↓` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `I` instrument
- **Track Settings: Velocity**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `N` rename · `I` instrument
- **Phrasing: Enabled**: `ESC` back · `↑↓` move · `Space/ENTER` toggle · `PgUp/PgDn` next tab · `Tab` to tabs · `I` instrument
- **Arp: Restart**: `ESC` back · `↑↓` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `I` instrument
- **Accompaniment: Capo**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `I` instrument
- **Accompaniment: Spread**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `I` instrument
- **Musician: Activity**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `I` instrument
- **Musician: Accents**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `I` instrument
- **Timing: Rush amount**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `I` instrument
- **Timing: Drag step**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `I` instrument
- **Phrasing: Breath**: `ESC` back · `↑↓` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `I` instrument
- **More Generators: Generators**: `ESC` back · `↑↓` move · `ENTER` edit · `Bksp` clear · `PgUp/PgDn` next tab · `Tab` to tabs · `I` instrument
- **Accompaniment: Strings**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `I` instrument
- **Accompaniment: Fade**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `I` instrument
- **Musician: Notes**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `PgUp/PgDn` next tab · `Tab` to tabs · `I` instrument
- **Timing: Rush steps**: `ESC` back · `↑↓` move · `←→` move · `ENTER` edit · `PgUp/PgDn` next tab · `Tab` to tabs · `I` instrument
- **Timing: Drag amount**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `I` instrument
- **Timing: Shorten step**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `I` instrument
- **Phrasing: Rise and fall**: `ESC` back · `↑↓` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `I` instrument
- **Accompaniment: Single notes**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `I` instrument
- **Accompaniment: Loose timing**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `I` instrument
- **Musician: Range**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `I` instrument
- **Timing: Drag steps**: `ESC` back · `↑↓` move · `←→` move · `ENTER` edit · `PgUp/PgDn` next tab · `Tab` to tabs · `I` instrument
- **Timing: Shorten amount**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `I` instrument
- **Timing: Glide step**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `I` instrument
- **Phrasing: Notes**: `ESC` back · `↑↓` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `I` instrument
- **Accompaniment: Color**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `I` instrument
- **Accompaniment: Upstroke strings**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` edit · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `I` instrument
- **Timing: Shorten steps**: `ESC` back · `↑↓` move · `←→` move · `ENTER` edit · `PgUp/PgDn` next tab · `Tab` to tabs · `I` instrument
- **Timing: Glide amount**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `I` instrument
- **Accompaniment: Approach**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `I` instrument
- **Timing: Glide steps**: `ESC` back · `↑↓` move · `←→` move · `ENTER` edit · `PgUp/PgDn` next tab · `Tab` to tabs · `I` instrument
- **Accompaniment: Restart**: `ESC` back · `↑↓` move · `←→` move · `[` dec · `]` inc · `ENTER` choose · `Bksp` reset · `PgUp/PgDn` next tab · `Tab` to tabs · `I` instrument
