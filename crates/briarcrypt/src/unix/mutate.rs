use std::{
    io::{self, Write},
    path::PathBuf,
};

use briarcrypt_core::model::change::{Change, ChangeResult};

use super::{
    Failure, add::DocumentArgs, get::resolve_failure, input::PasswordArgs, now, open_existing,
    store_failure,
};

#[derive(clap::Args)]
pub(super) struct Edit {
    /// Record name, exact ID, or ID prefix.
    selector: String,
    #[command(flatten)]
    document: DocumentArgs,
    #[command(flatten)]
    password: PasswordArgs,
}

impl Edit {
    pub(super) fn execute(self, vault: Option<PathBuf>) -> Result<(), Failure> {
        self.document.validate(&self.password)?;
        let source = self.password.source()?;
        let mut store = open_existing(vault)?;
        let password = source.read(false)?;
        let base = store.unlock(&password).map_err(store_failure)?;
        let record = base.resolve(&self.selector).map_err(resolve_failure)?;
        let (id, kind, expected) = (record.id(), record.kind(), record.version());
        drop(base);
        let draft = self.document.read(kind)?;
        let ChangeResult::Edited(id) = store
            .apply(
                &password,
                Change::Edit {
                    id,
                    expected,
                    draft,
                },
                now()?,
            )
            .map_err(store_failure)?
        else {
            unreachable!("edit returns an edited ID")
        };
        drop(password);
        writeln!(io::stdout().lock(), "{id}").map_err(|error| {
            (
                14,
                format!("record was edited, but could not write its ID: {error}"),
            )
        })
    }
}

#[derive(clap::Args)]
pub(super) struct Remove {
    /// Record name, exact ID, or ID prefix.
    selector: String,
    #[command(flatten)]
    password: PasswordArgs,
}

impl Remove {
    pub(super) fn execute(self, vault: Option<PathBuf>) -> Result<(), Failure> {
        let source = self.password.source()?;
        let mut store = open_existing(vault)?;
        let password = source.read(false)?;
        let base = store.unlock(&password).map_err(store_failure)?;
        let record = base.resolve(&self.selector).map_err(resolve_failure)?;
        let change = Change::Delete {
            id: record.id(),
            expected: record.version(),
        };
        drop(base);
        store
            .apply(&password, change, now()?)
            .map_err(store_failure)?;
        drop(password);
        eprintln!("warning: earlier backups and Git history can still contain the removed record");
        Ok(())
    }
}
