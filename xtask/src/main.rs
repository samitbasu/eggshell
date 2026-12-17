//! Project automation: `cargo xtask --help`.

mod bundle;
mod cli;
mod clock;
mod docs;
mod examples;
#[cfg(test)]
mod exhaustive;
mod loc;
mod process;
mod prose;
mod shadcn_import;
mod snapshots;
mod steps;
mod summary;
#[cfg(test)]
mod testing;
mod units;
mod web;

use std::process::ExitCode;

use clap::Parser;

fn main() -> ExitCode {
    if let Err(error) = process::ensure_this_worktrees() {
        eprintln!("error: {error:#}");
        return ExitCode::FAILURE;
    }
    let cli = cli::Cli::parse();
    let result = process::install_signal_handler().and_then(|()| cli.command.run());
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error:#}");
            ExitCode::FAILURE
        }
    }
}
