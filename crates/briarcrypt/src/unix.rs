mod add;
mod get;
mod input;

use std::{io, path::PathBuf, process::ExitCode};

use briarcrypt_core::{
    config::{Config, Options},
    vault::{
        service::{VaultError, WeakPassword},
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

fn store_failure(error: StoreError) -> Failure {
    let code = match &error {
        StoreError::Io(error) if error.kind() == io::ErrorKind::NotFound => 11,
        StoreError::Open(GenerationError::Missing) => 11,
        StoreError::Open(GenerationError::Vault(error)) | StoreError::Vault(error) => match error {
            VaultError::UnlockFailure => 10,
            VaultError::InvalidPassword | VaultError::PasswordTooLong => 2,
            VaultError::Format(_) | VaultError::InvalidSnapshot => 15,
            VaultError::Change(briarcrypt_core::model::change::ChangeError::InvalidRecord(_)) => 2,
            _ => 14,
        },
        StoreError::Lock(error) if error.kind() == io::ErrorKind::WouldBlock => 12,
        StoreError::AlreadyExists | StoreError::Changed => 13,
        _ => 14,
    };
    (code, error.to_string())
}
