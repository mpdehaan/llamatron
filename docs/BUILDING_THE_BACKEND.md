# Building llamatron

One command builds llamatron. No knowledge of Rust, the language it is written
in, is needed:

```
make build
```

`sh setup.sh` also builds it, so a fresh copy is usually ready to run. Run
`make build` after every `git pull`.

## What Building Needs

The script stops at the first thing that is missing and says what to do. It
installs nothing without a yes.

| What | Where | How the script helps |
| --- | --- | --- |
| Apple's command line tools | Mac | Offers to start Apple's installer, `xcode-select --install`. Where the tools are out of date or incomplete, says how to replace them. |
| The ALSA headers and pkg-config | Linux | Names the packages to install, such as `libasound2-dev` and `pkg-config`. |
| Rust | Mac and Linux | Offers to install it with rustup, the Rust project's own installer. |
| Rust's support for Intel Macs | Mac with Apple Silicon | Offers to install it with rustup. It runs the plugins built for Intel. |
| Node.js, and the packages of the application's screen | Mac and Linux | Says to run `sh setup.sh`, which installs both. |

rustup puts Rust in `~/.cargo` and `~/.rustup`, and needs no password. To
remove it, run `rustup self uninstall`.

The first build downloads libraries and takes a few minutes. Later builds take
seconds.

## Apple Silicon

A Rust installed for Intel Macs builds a program that runs slowly on Apple
Silicon. The script checks for this. To switch:

```
rustup set default-host aarch64-apple-darwin
rustup toolchain install stable
```

## Problems

| What happens | What to do |
| --- | --- |
| The script says Rust builds Intel programs. | Run the two `rustup` commands above, then `make build`. |
| `linker 'cc' not found` | Run `make build` again on a Mac and say yes to Apple's command line tools. On Linux, install `build-essential`. |
| `alsa` not found on Linux | Install the system's ALSA development package and `pkg-config`. |
| `./llamatron.sh` says llamatron is not built. | Run `make build`. |

## Developer Tools

`make -f Makefile.dev check` needs three more tools, cargo-deny,
cargo-machete and cargo-nextest. `make -f Makefile.dev check-tools` offers to
install them.
