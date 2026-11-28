# Building llamatron

llamatron is written in Rust, a language that compiles to fast native
code, so that many instruments can play at once with steady timing. It is
built from its source on your computer by one script. No knowledge of Rust is
needed: the script checks what building needs, offers to install whatever is
missing, and installs nothing unless you say yes.

```
sh build.sh
```

`sh setup.sh` runs the same script at the end of setting up, so on a fresh
copy of llamatron it is usually built already. After a `git pull`, run `sh
build.sh` again to build the new code.

## What Building Needs

The script looks for each of these in turn and stops at the first that is
missing, saying what to do.

| What | Why | How the script helps |
| --- | --- | --- |
| Apple's command line tools (Mac) | The compiler and linker every program on a Mac is built with. | Offers to start Apple's installer, `xcode-select --install`. |
| The ALSA headers and pkg-config (Linux) | The sound library llamatron plays through on Linux. | Names the packages, such as `libasound2-dev` and `pkg-config`, since installing them needs your system's package manager and your password. |
| Rust | The language llamatron is written in, with its build tool, cargo. | Offers to install it with rustup, the Rust project's own installer. |

For working on llamatron rather than using it, the commit check also runs
cargo-deny, which checks that every dependency's license is compatible with
GPLv3, and cargo-machete, which finds unused dependencies. `sh
internal_tools/install_check_tools.sh`, which `setup.sh` runs last, offers to
install each, asking first.

rustup installs Rust into two folders in your home folder, `~/.cargo` and
`~/.rustup`. It needs no password and touches nothing else, and `rustup self
uninstall` removes it again.

On an Apple Silicon Mac, the script checks that Rust builds Apple Silicon
programs. A Rust installed for Intel Macs builds a program that runs slowly
under Rosetta; the script says how to switch it:

```
rustup set default-host aarch64-apple-darwin
rustup toolchain install stable
```

## What Building Makes

The script builds the code in `src/` into `src/target/release/llamatron`,
which `./llamatron.sh` runs. The first build downloads llamatron's libraries
and takes a few minutes; running the script again rebuilds only what changed,
in seconds. The `src/target/` folder holds everything the build makes and is
never committed.

## Logs

llamatron's sound engine writes what it did when it started and stopped, and
any problem it met, to small files in `~/.llamatron/`, keeping the newest few.
They never hold the music. If the sound stops or will not start, the newest
file there says why.

## Problems

| What happens | What to do |
| --- | --- |
| The script says Rust builds Intel programs. | Run the two `rustup` commands above, then the script again. |
| `linker 'cc' not found` | Apple's command line tools (Mac) or your system's compiler are missing: run the script again and say yes, or install `build-essential` on Linux. |
| `alsa` not found on Linux | Install your system's ALSA development package and `pkg-config`. |
| `./llamatron.sh` says llamatron is not built. | Run `sh build.sh`. |

[Backend](BACKEND.md) explains how llamatron's sound engine works inside, for
anyone changing it.
