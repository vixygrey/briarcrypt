mod output;

use std::{
    fmt::Write as _,
    io::{self, IsTerminal, Write},
    path::PathBuf,
};

use briarcrypt_core::{
    config::{Config, Options},
    model::lookup::ResolveError,
    vault::store::VaultStore,
};

use super::{Failure, input::PasswordArgs, store_failure};

#[derive(clap::Args)]
pub(super) struct Args {
    /// Record names, full IDs, or ID prefixes. Use --json for multiple selectors.
    #[arg(required = true)]
    selectors: Vec<String>,
    /// Write a versioned JSON document.
    #[arg(long, conflicts_with_all = ["field", "no_newline"])]
    json: bool,
    /// Include secret fields in JSON or allow raw output on a terminal.
    #[arg(long)]
    reveal: bool,
    /// Select a built-in or custom field for raw output.
    #[arg(long)]
    field: Option<String>,
    /// Omit the trailing newline from raw output.
    #[arg(long)]
    no_newline: bool,
    #[command(flatten)]
    password: PasswordArgs,
}

impl Args {
    pub(super) fn execute(self, vault: Option<PathBuf>) -> Result<(), Failure> {
        let stdout = io::stdout();
        if !self.json {
            if self.selectors.len() != 1 {
                return Err((2, "multiple record selectors require --json".into()));
            }
            if stdout.is_terminal() && !self.reveal {
                return Err((
                    2,
                    "refusing raw output on a terminal; use --reveal or pipe stdout".into(),
                ));
            }
        }
        let source = self.password.source()?;
        let config = Config::load(Options {
            vault,
            ..Options::default()
        })
        .map_err(|error| (2, error.to_string()))?;
        let store = VaultStore::open(&config.vault.value, false).map_err(store_failure)?;
        let password = source.read(false)?;
        let vault = store.unlock(&password).map_err(store_failure)?;
        drop(password);
        let mut out = stdout.lock();
        if self.json {
            let records = self
                .selectors
                .iter()
                .map(|selector| vault.resolve(selector).map_err(resolve_failure))
                .collect::<Result<Vec<_>, _>>()?;
            output::batch(&mut out, &records, self.reveal)?;
        } else {
            let record = vault.resolve(&self.selectors[0]).map_err(resolve_failure)?;
            output::raw(&mut out, record, self.field.as_deref())?;
        }
        if !self.no_newline {
            out.write_all(b"\n").map_err(output::io_failure)?;
        }
        out.flush().map_err(output::io_failure)
    }
}

fn resolve_failure(error: ResolveError<'_>) -> Failure {
    match error {
        ResolveError::NotFound => (11, "record not found".into()),
        ResolveError::Ambiguous(matches) => {
            let mut message = String::from("record selector is ambiguous; use a full ID:");
            for candidate in matches {
                let _ = write!(
                    message,
                    "\n  {} {:?} {:?} {}",
                    candidate.id, candidate.kind, candidate.name, candidate.updated_at
                );
            }
            (13, message)
        }
    }
}
