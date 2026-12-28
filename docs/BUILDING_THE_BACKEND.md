# Building llamatron

One command builds llamatron. No knowledge of Rust, the language it is written
in, is needed:

```
make build
```

The first time, run `sh setup.sh` in its place: it installs what building
needs, asking nothing, and then builds. Run `make build` after every
`git pull`.

## What Building Needs

`make build` stops at the first thing that is missing and says what to do.

| What | Where | What to do where it is missing |
| --- | --- | --- |
| Apple's command line tools | Mac | Say yes when `make build` offers to start Apple's installer, `xcode-select --install`. Where the tools are out of date or incomplete, it says how to replace them. |
| `make` | Mac and Linux | On a Mac it comes with Apple's command line tools. On Linux, `sh setup.sh` installs it with [Homebrew](https://brew.sh), or names your system's command, such as `sudo apt install make`. |
| The ALSA headers and pkg-config | Linux | Install the packages that `make build` names, such as `libasound2-dev` and `pkg-config`. |
| Rust | Mac and Linux | Run `sh setup.sh`, which installs it with rustup, the Rust project's own installer. |
| Rust's support for Intel Macs | Mac with Apple Silicon | Run `sh setup.sh`, which installs it with rustup. It runs the plugins built for Intel. |
| Node.js | Mac and Linux | Run `sh setup.sh`, which installs it with Homebrew. |

`make build` installs the packages of the application's screen itself, and
again where they changed.

rustup puts Rust in `~/.cargo` and `~/.rustup`, and needs no password. To
remove it, run `rustup self uninstall`.

The first build downloads libraries and takes a few minutes. Later builds take
seconds.

## Apple Silicon

A Rust installed for Intel Macs builds a program that runs slowly on Apple
Silicon. `make build` checks for this. To switch:

```
rustup set default-host aarch64-apple-darwin
rustup toolchain install stable
```

## Problems

| What happens | What to do |
| --- | --- |
| The build says Rust builds Intel programs. | Run the two `rustup` commands above, then `make build`. |
| The build says something isn't installed. | Run `sh setup.sh`. |
| `linker 'cc' not found` | Run `make build` again on a Mac and say yes to Apple's command line tools. On Linux, install `build-essential`. |
| `alsa` not found on Linux | Install the system's ALSA development package and `pkg-config`. |
| `./llamatron.sh` says llamatron is not built. | Run `make build`. |

## Developer Tools

`make -f Makefile.dev check` needs three more tools, cargo-deny,
cargo-machete and cargo-nextest, and the parts of Rust named clippy, rustfmt
and rust-analyzer. `sh setup.sh` installs them. To be asked before each, run
`make -f Makefile.dev install-check-tools`. `make -f Makefile.dev` lists every
command for working on llamatron.
