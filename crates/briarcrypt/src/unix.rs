mod add;
mod browse;
mod get;
mod input;
mod mutate;
mod output;

use std::{
    io,
    path::PathBuf,
    process::ExitCode,
    time::{SystemTime, UNIX_EPOCH},
};

use briarcrypt_core::{
    config::{Config, Options},
    fsx::OsFilesystem,
    model::{change::ChangeError, record::RecordTimestamp},
    vault::{
        service::{UnlockedVault, VaultError, WeakPassword},
        store::{GenerationError, StoreError, VaultStore},
    },
};
use clap::{Parser, Subcommand, error::ErrorKind};

#[derive(Parser)]
#[command(version, about)]
struct Cli {
    #[arg(long, global = true, value_name = "DIRECTORY")]
    vault: Option<PathBuf>,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Create an encrypted vault.
    Init {
        #[command(flatten)]
        password: input::PasswordArgs,
        /// Permit a weak master password when running non-interactively.
        #[arg(long)]
        allow_weak_password: bool,
    },
    /// Add a record from a structured JSON document.
    Add(add::Args),
    /// Read a record field or return a batch of records as JSON.
    Get(get::Args),
    /// List records without revealing their secret values.
    List(browse::Options),
    /// Search record metadata without revealing secret values.
    Search {
        /// Case-insensitive substring to match.
        query: String,
        #[command(flatten)]
        options: browse::Options,
    },
    /// Replace an existing record from a structured JSON document.
    Edit(mutate::Edit),
    /// Delete a record from the active vault.
    Rm(mutate::Remove),
}

type Failure = (u8, String);

pub fn run() -> ExitCode {
    let limit = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    // The pointer is valid for the duration of the call; this changes only this process.
    if unsafe { libc::setrlimit(libc::RLIMIT_CORE, &limit) } != 0 {
        eprintln!(
            "error: could not disable core dumps: {}",
            io::Error::last_os_error()
        );
        return ExitCode::from(14);
    }
    #[cfg(target_os = "linux")]
    // Linux may pipe core dumps to a handler even when RLIMIT_CORE is zero.
    if unsafe { libc::prctl(libc::PR_SET_DUMPABLE, 0, 0, 0, 0) } != 0 {
        eprintln!(
            "error: could not disable process dumps: {}",
            io::Error::last_os_error()
        );
        return ExitCode::from(14);
    }
    match Cli::try_parse() {
        Ok(cli) => match execute(cli) {
            Ok(()) => ExitCode::SUCCESS,
            Err((code, message)) => {
                eprintln!("error: {message}");
                ExitCode::from(code)
            }
        },
        Err(error)
            if matches!(
                error.kind(),
                ErrorKind::DisplayHelp | ErrorKind::DisplayVersion
            ) =>
        {
            match error.print() {
                Ok(()) => ExitCode::SUCCESS,
                Err(_) => ExitCode::from(14),
            }
        }
        Err(_) => {
            // Parser diagnostics can repeat unrecognized arguments verbatim.
            eprintln!("error: invalid arguments; see briarcrypt --help");
            ExitCode::from(2)
        }
    }
}

fn execute(cli: Cli) -> Result<(), Failure> {
    let (password, allow_weak_password) = match cli.command {
        Command::Init {
            password,
            allow_weak_password,
        } => (password, allow_weak_password),
        Command::Add(args) => return args.execute(cli.vault),
        Command::Get(args) => return args.execute(cli.vault),
        Command::List(options) => return options.execute(cli.vault, None),
        Command::Search { query, options } => return options.execute(cli.vault, Some(&query)),
        Command::Edit(args) => return args.execute(cli.vault),
        Command::Rm(args) => return args.execute(cli.vault),
    };
    let config = Config::load(Options {
        vault: cli.vault,
        ..Options::default()
    })
    .map_err(|error| (2, error.to_string()))?;
    let source = password.source()?;
    let password = source.read(true)?;
    let mut store = VaultStore::open(&config.vault.value, true).map_err(store_failure)?;
    let result = store.create(&password, WeakPassword::Reject);
    let warning = match result {
        Err(StoreError::Vault(VaultError::WeakPassword)) => {
            eprintln!("warning: the master password is weak");
            let confirmed = if source.is_prompt() {
                input::confirm_weak()?
            } else {
                allow_weak_password
            };
            if !confirmed {
                return Err((
                    2,
                    if source.is_prompt() {
                        "vault creation cancelled"
                    } else {
                        "choose a stronger password or pass --allow-weak-password"
                    }
                    .into(),
                ));
            }
            store.create(&password, WeakPassword::Allow)
        }
        result => result,
    }
    .map_err(store_failure)?;
    eprintln!("warning: {warning}");
    Ok(())
}

fn unlock(vault: Option<PathBuf>, password: input::PasswordArgs) -> Result<UnlockedVault, Failure> {
    let source = password.source()?;
    let store = open_existing(vault)?;
    let password = source.read(false)?;
    store.unlock(&password).map_err(store_failure)
}

fn open_existing(vault: Option<PathBuf>) -> Result<VaultStore<OsFilesystem>, Failure> {
    let config = Config::load(Options {
        vault,
        ..Options::default()
    })
    .map_err(|error| (2, error.to_string()))?;
    VaultStore::open(&config.vault.value, false).map_err(store_failure)
}

fn now() -> Result<RecordTimestamp, Failure> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|duration| i64::try_from(duration.as_secs()).ok())
        .and_then(|seconds| RecordTimestamp::from_unix_seconds(seconds).ok())
        .ok_or_else(|| {
            (
                14,
                "system clock is outside the supported timestamp range".into(),
            )
        })
}

fn store_failure(error: StoreError) -> Failure {
    let code = match &error {
        StoreError::Io(error) if error.kind() == io::ErrorKind::NotFound => 11,
        StoreError::Open(GenerationError::Missing) => 11,
        StoreError::Open(GenerationError::Vault(error)) | StoreError::Vault(error) => match error {
            VaultError::UnlockFailure => 10,
            VaultError::InvalidPassword | VaultError::PasswordTooLong => 2,
            VaultError::Format(_) | VaultError::InvalidSnapshot => 15,
            VaultError::Change(ChangeError::InvalidRecord(_) | ChangeError::KindChanged) => 2,
            VaultError::Change(ChangeError::Conflict) => 13,
            _ => 14,
        },
        StoreError::Lock(error) if error.kind() == io::ErrorKind::WouldBlock => 12,
        StoreError::AlreadyExists | StoreError::Changed => 13,
        _ => 14,
    };
    (code, error.to_string())
}
