use std::{
    borrow::Borrow,
    io::{self, Write},
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

use briarcrypt_core::model::{
    data::RecordData,
    record::{Record, RecordTimestamp},
};

use super::{Failure, input::PasswordArgs, output, unlock};

#[derive(clap::Args)]
pub(super) struct Options {
    /// Write versioned JSON instead of a text listing.
    #[arg(long)]
    json: bool,
    #[command(flatten)]
    password: PasswordArgs,
}

impl Options {
    pub(super) fn execute(
        self,
        vault: Option<PathBuf>,
        query: Option<&str>,
    ) -> Result<(), Failure> {
        let vault = unlock(vault, self.password)?;
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .ok()
            .and_then(|duration| i64::try_from(duration.as_secs()).ok())
            .and_then(|seconds| RecordTimestamp::from_unix_seconds(seconds).ok())
            .ok_or_else(|| {
                (
                    14,
                    "system clock is outside the supported timestamp range".into(),
                )
            })?;
        let stdout = io::stdout();
        let mut out = stdout.lock();
        match query {
            Some(query) if !query.is_empty() => {
                emit(&mut out, &vault.search(query), self.json, now)?
            }
            _ => emit(&mut out, vault.snapshot().records(), self.json, now)?,
        }
        out.flush().map_err(output::io_failure)
    }
}

fn emit<R: Borrow<Record>>(
    out: &mut impl Write,
    records: &[R],
    json: bool,
    now: RecordTimestamp,
) -> Result<(), Failure> {
    if json {
        output::batch(out, records, false, Some(now))?;
        return out.write_all(b"\n").map_err(output::io_failure);
    }
    for record in records {
        let record = record.borrow();
        let fields = record.fields();
        let status = if output::expired(record, now) {
            "expired"
        } else {
            "active"
        };
        write!(
            out,
            "{}\t{}\t{}\t{:?}",
            record.id(),
            output::kind_name(record.kind()),
            status,
            fields.name.expose()
        )
        .map_err(output::io_failure)?;
        if let RecordData::Passkey(passkey) = record.data() {
            write!(
                out,
                "\t{:?}\t{:?}\t{}",
                passkey.rp_id, passkey.display_name, fields.created_at
            )
            .map_err(output::io_failure)?;
        }
        out.write_all(b"\n").map_err(output::io_failure)?;
    }
    Ok(())
}
