//! Shell completions and man page output.

use std::io::{self, Write as _};

use anyhow::Result;
use clap::CommandFactory;
use clap_complete::{Shell, generate};

use crate::Cli;

/// Writes bytes to standard output, treating a closed pipe as success.
fn write_stdout(bytes: &[u8]) -> Result<()> {
    let mut stdout = io::stdout().lock();
    match stdout.write_all(bytes) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::BrokenPipe => Ok(()),
        Err(error) => Err(error.into()),
    }
}

/// Writes shell completions for `shell` to standard output.
pub(crate) fn completions(shell: Shell) -> Result<()> {
    let mut command = Cli::command();
    let name = command.get_name().to_owned();
    let mut output = Vec::new();
    generate(shell, &mut command, name, &mut output);
    write_stdout(&output)
}

/// Writes the roff manual page to standard output.
pub(crate) fn man() -> Result<()> {
    let mut output = Vec::new();
    clap_mangen::Man::new(Cli::command()).render(&mut output)?;
    write_stdout(&output)
}
