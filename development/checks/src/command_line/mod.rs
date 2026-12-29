// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The command line of a development tool made of subcommands: the folder it works in, its usage, each subcommand's
//! help, and the refusal of a subcommand that is not there or of a program older than its code.

pub mod freshness;

use std::process::ExitCode;

use self::freshness::newer_code;

/// What a tool exits with when it is called wrongly.
pub const MISUSED: u8 = 2;
/// The option naming the folder a program works in, as git's and make's do.
const FOLDER_OPTION: &str = "-C";
/// The option every subcommand answers with its usage.
const HELP_OPTION: &str = "--help";

const USAGE: &str = "usage:";
const FOLDER_ARGUMENT: &str = "[-C FOLDER]";
const USAGE_ENDS: &str = "SUBCOMMAND [ARGUMENTS], or SUBCOMMAND --help for one; \
with -C, it works in FOLDER as if started there, as git -C does, the shell's folder where none is named";
const NO_SUBCOMMAND: &str = "no subcommand called";
const NO_FOLDER: &str = "names no folder";
const NOT_ENTERED: &str = "cannot work in";
const BUILT_BEFORE: &str = "built before the latest change, to";
const MSG_RUN: &str = "run";

/// What a subcommand runs with the arguments after its name.
pub trait Action: Copy {
    fn run(&self, arguments: &[String]) -> ExitCode;
}

/// A function of a tool's own that a subcommand runs.
pub type Function = fn(&[String]) -> ExitCode;

impl Action for Function {
    fn run(&self, arguments: &[String]) -> ExitCode {
        self(arguments)
    }
}

/// Whether a subcommand runs llamatron's code, and so needs the tool built from the code as it is now.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Build {
    Current,
    Any,
}

/// One subcommand of a tool: its name, its arguments as its help shows them, what it does, and what runs it.
pub struct Subcommand<A> {
    name: &'static str,
    arguments: &'static str,
    description: &'static str,
    action: A,
    build: Build,
}

impl<A: Action> Subcommand<A> {
    /// A subcommand that runs llamatron's code.
    pub const fn new(
        name: &'static str,
        arguments: &'static str,
        description: &'static str,
        action: A,
    ) -> Subcommand<A> {
        Subcommand {
            name,
            arguments,
            description,
            action,
            build: Build::Current,
        }
    }

    /// The same subcommand, run on any build of the tool.
    #[must_use]
    pub const fn on_any_build(self) -> Subcommand<A> {
        Subcommand {
            build: Build::Any,
            ..self
        }
    }

    pub fn name(&self) -> &'static str {
        self.name
    }

    pub fn action(&self) -> A {
        self.action
    }

    pub fn build(&self) -> Build {
        self.build
    }
}

/// A tool's command line: its program's name, the command that builds it again, and its subcommands in the order its
/// usage lists them.
pub struct CommandLine<A: 'static> {
    program: &'static str,
    built_by: &'static str,
    subcommands: &'static [Subcommand<A>],
}

impl<A: Action> CommandLine<A> {
    pub const fn new(
        program: &'static str,
        built_by: &'static str,
        subcommands: &'static [Subcommand<A>],
    ) -> CommandLine<A> {
        CommandLine {
            program,
            built_by,
            subcommands,
        }
    }

    /// Runs the subcommand that the program's own arguments name, or prints the usage.
    pub fn run(&self) -> ExitCode {
        let given: Vec<String> = std::env::args().skip(1).collect();
        match enter_named_folders(&given) {
            Ok(arguments) => self.run_named(arguments),
            Err(problem) => {
                eprintln!("{}: {problem}", self.program);
                ExitCode::from(MISUSED)
            }
        }
    }

    fn run_named(&self, arguments: &[String]) -> ExitCode {
        let Some(name) = arguments.first().filter(|name| *name != HELP_OPTION) else {
            self.print_usage();
            return ExitCode::SUCCESS;
        };
        let Some(subcommand) = self.subcommand(name) else {
            eprintln!("{}: {NO_SUBCOMMAND} ({name})", self.program);
            self.print_usage();
            return ExitCode::from(MISUSED);
        };
        let given = &arguments[1..];
        if given.iter().any(|argument| argument == HELP_OPTION) {
            println!("{}", self.help(subcommand));
            return ExitCode::SUCCESS;
        }
        if subcommand.build == Build::Current {
            if let Some(file) = newer_code() {
                eprintln!(
                    "{BUILT_BEFORE} {}: {MSG_RUN} {}",
                    file.display(),
                    self.built_by
                );
                return ExitCode::FAILURE;
            }
        }
        subcommand.action.run(given)
    }

    /// The subcommand of a name, or none.
    pub fn subcommand(&self, name: &str) -> Option<&'static Subcommand<A>> {
        self.subcommands
            .iter()
            .find(|subcommand| subcommand.name == name)
    }

    /// A subcommand's own usage, and what it does.
    pub fn help(&self, subcommand: &Subcommand<A>) -> String {
        let Subcommand {
            name,
            arguments,
            description,
            ..
        } = subcommand;
        format!(
            "{USAGE} {} {FOLDER_ARGUMENT} {name} {arguments}\n\n{description}",
            self.program
        )
    }

    /// The usage, and every subcommand with its arguments and what it does.
    fn print_usage(&self) {
        println!("{USAGE} {} {FOLDER_ARGUMENT} {USAGE_ENDS}\n", self.program);
        for subcommand in self.subcommands {
            println!("  {} {}", subcommand.name, subcommand.arguments);
            println!("      {}", subcommand.description);
        }
    }
}

/// The arguments after each folder `-C` names, the program's folder changed to each in turn, the next from the one
/// before, as git's `-C` does, so that every subcommand works there as if started there; the shell's folder where none
/// is named.
fn enter_named_folders(arguments: &[String]) -> Result<&[String], String> {
    match arguments {
        [option, folder, rest @ ..] if option == FOLDER_OPTION => {
            std::env::set_current_dir(folder)
                .map_err(|error| format!("{NOT_ENTERED} ({folder}): {error}"))?;
            enter_named_folders(rest)
        }
        [option] if option == FOLDER_OPTION => Err(format!("{FOLDER_OPTION} {NO_FOLDER}")),
        _ => Ok(arguments),
    }
}
