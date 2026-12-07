use clap::{ArgMatches, Command};

use specman::{load_manifest, update};

use crate::commands::{CommandResult, install::InstallReport};
use crate::context::CliSession;
use crate::error::CliError;

pub fn command() -> Command {
    Command::new("update")
        .about("Re-resolve all git-referenced dependencies and regenerate specman.lock")
}

pub fn run(session: &CliSession, _matches: &ArgMatches) -> Result<CommandResult, CliError> {
    let manifest_path = session.workspace_paths.root().join("specman.json");
    let project = load_manifest(&manifest_path).map_err(CliError::from)?;
    let result = update(&project, &session.workspace_paths).map_err(CliError::from)?;

    let report = InstallReport {
        requested: result.entries.len(),
        entries: result.entries,
        materialized: result
            .materialized
            .iter()
            .map(|path| path.display().to_string())
            .collect(),
    };

    Ok(CommandResult::Install { report })
}
