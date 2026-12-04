use clap::{ArgMatches, Command};

use crate::commands::{CommandResult, install};
use crate::context::CliSession;
use crate::error::{CliError, ExitStatus};

pub fn command() -> Command {
    Command::new("update")
        .about("Re-resolve all git-referenced dependencies and regenerate specman.lock")
}

pub fn run(session: &CliSession, _matches: &ArgMatches) -> Result<CommandResult, CliError> {
    let lockfile = session.workspace_paths.root().join("specman.lock");
    let backup = session
        .workspace_paths
        .root()
        .join(".specman.lock.update-backup");

    if backup.exists() {
        return Err(CliError::new(
            format!("refusing to overwrite existing backup {}", backup.display()),
            ExitStatus::Io,
        ));
    }

    let had_lockfile = lockfile.exists();
    if had_lockfile {
        std::fs::rename(&lockfile, &backup).map_err(|err| {
            CliError::new(
                format!("failed to stage {} for update: {err}", lockfile.display()),
                ExitStatus::Io,
            )
        })?;
    }

    match install::run(session, _matches) {
        Ok(result) => {
            if had_lockfile {
                std::fs::remove_file(&backup).map_err(|err| {
                    CliError::new(
                        format!(
                            "updated lockfile but failed to remove backup {}: {err}",
                            backup.display()
                        ),
                        ExitStatus::Io,
                    )
                })?;
            }
            Ok(result)
        }
        Err(err) => {
            if had_lockfile {
                // `specman::install` writes atomically, so a failed update should not leave a
                // stale or partial lockfile in place. Restore the previous pins instead.
                let _ = std::fs::remove_file(&lockfile);
                if let Err(restore_err) = std::fs::rename(&backup, &lockfile) {
                    return Err(CliError::new(
                        format!(
                            "dependency update failed: {}; additionally failed to restore {}: {}",
                            err.message(),
                            lockfile.display(),
                            restore_err
                        ),
                        ExitStatus::Io,
                    ));
                }
            }
            Err(err)
        }
    }
}
