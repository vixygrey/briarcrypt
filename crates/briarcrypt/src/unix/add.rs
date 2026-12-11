use std::{
    fs::File,
    io::{self, IsTerminal, Read, Write},
    os::fd::RawFd,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

use briarcrypt_core::{
    config::{Config, Options},
    model::{
        change::{Change, ChangeResult, RecordDraft},
        data::RecordKind,
        record::RecordTimestamp,
    },
    vault::store::VaultStore,
};
use clap::ValueEnum;
use zeroize::Zeroizing;

use super::{
    Failure,
    input::{PasswordArgs, duplicate},
    store_failure,
};

const MAX_DOCUMENT: usize = 64 * 1024 * 1024;

#[derive(clap::Args)]
#[group(id = "add_input", required = true, args = ["from_json", "record_fd"], multiple = false)]
pub(super) struct Args {
    #[arg(long, value_enum)]
    kind: Kind,
    /// Read a record document from a file, or use - for piped stdin.
    #[arg(long, value_name = "FILE")]
    from_json: Option<PathBuf>,
    /// Read a record document from an inherited descriptor (3 or higher).
    #[arg(long, value_name = "N", value_parser = clap::value_parser!(i32).range(3..))]
    record_fd: Option<RawFd>,
    #[command(flatten)]
    password: PasswordArgs,
}

#[derive(Clone, Copy, ValueEnum)]
#[value(rename_all = "snake_case")]
enum Kind {
    Login,
    ApiKey,
    Note,
    Otp,
    Passkey,
    SshKey,
}

impl From<Kind> for RecordKind {
    fn from(kind: Kind) -> Self {
        match kind {
            Kind::Login => Self::Login,
            Kind::ApiKey => Self::ApiKey,
            Kind::Note => Self::Note,
            Kind::Otp => Self::Otp,
            Kind::Passkey => Self::Passkey,
            Kind::SshKey => Self::SshKey,
        }
    }
}

impl Args {
    pub(super) fn execute(self, vault: Option<PathBuf>) -> Result<(), Failure> {
        let stdin = self.from_json.as_deref() == Some(std::path::Path::new("-"));
        self.password
            .validate_record_source(stdin, self.record_fd)?;
        if stdin && io::stdin().is_terminal() {
            return Err((2, "pipe the record document or use --record-fd N; do not type secrets into echoed stdin".into()));
        }
        let source = self.password.source()?;
        let config = Config::load(Options {
            vault,
            ..Options::default()
        })
        .map_err(|error| (2, error.to_string()))?;
        let mut store = VaultStore::open(&config.vault.value, false).map_err(store_failure)?;
        let document = if stdin {
            read_document(io::stdin().lock())?
        } else if let Some(path) = self.from_json {
            read_document(File::open(path).map_err(record_io)?)?
        } else {
            read_document(
                duplicate(self.record_fd.expect("clap requires one record source"))
                    .map_err(record_io)?,
            )?
        };
        let draft = RecordDraft::from_json(self.kind.into(), &document)
            .map_err(|error| (2, error.to_string()))?;
        drop(document);
        let password = source.read(false)?;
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
        let ChangeResult::Added(id) = store
            .apply(&password, Change::Add(draft), now)
            .map_err(store_failure)?
        else {
            unreachable!("add returns an added ID")
        };
        writeln!(io::stdout().lock(), "{id}").map_err(|error| {
            (
                14,
                format!("record was added, but could not write its ID: {error}"),
            )
        })
    }
}

fn read_document(mut input: impl Read) -> Result<Zeroizing<Vec<u8>>, Failure> {
    let mut bytes = Zeroizing::new(Vec::new());
    let mut chunk = Zeroizing::new([0; 8192]);
    loop {
        let n = match input.read(&mut *chunk) {
            Ok(0) => return Ok(bytes),
            Ok(n) => n,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(record_io(error)),
        };
        let len = bytes.len() + n;
        if len > MAX_DOCUMENT {
            return Err((2, "record document exceeds 64 MiB".into()));
        }
        if len > bytes.capacity() {
            // Zeroize the old allocation instead of letting Vec grow in place.
            let mut grown = Zeroizing::new(Vec::with_capacity(
                len.max(bytes.capacity() * 2).min(MAX_DOCUMENT),
            ));
            grown.extend_from_slice(&bytes);
            bytes = grown;
        }
        bytes.extend_from_slice(&chunk[..n]);
    }
}

fn record_io(error: io::Error) -> Failure {
    (14, format!("could not read record document: {error}"))
}
