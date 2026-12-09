use clap::Args;
use std::ffi::OsString;
use std::io;
use std::process::{Command, ExitCode, ExitStatus};

pub fn cargo_args(subcommand: &str) -> Vec<OsString> {
    let mut args: Vec<_> = std::env::args_os().collect();
    if args.get(1).is_some_and(|arg| arg == subcommand) {
        args.remove(1);
    }
    args
}

#[derive(Args)]
pub struct BuildProfile {
    /// Use the debug build directory (default)
    #[arg(long, conflicts_with = "release")]
    debug: bool,

    /// Use the release build directory
    #[arg(long)]
    release: bool,
}

pub const BUILD_DIRECTORIES: [&str; 2] = ["target/debug", "target/release"];

impl BuildProfile {
    pub fn target_dir(&self) -> &'static str {
        BUILD_DIRECTORIES[usize::from(self.release)]
    }

    pub fn cmake_build_type(&self) -> &'static str {
        if self.release { "Release" } else { "Debug" }
    }
}

pub fn run_command(command: &mut Command) -> io::Result<ExitStatus> {
    command.status().map_err(|error| {
        io::Error::new(
            error.kind(),
            format!(
                "could not run {}: {error}",
                command.get_program().to_string_lossy()
            ),
        )
    })
}

pub use run_command as dump_command;

pub fn exit_code(status: ExitStatus) -> ExitCode {
    status
        .code()
        .and_then(|code| u8::try_from(code).ok())
        .map(ExitCode::from)
        .unwrap_or(ExitCode::FAILURE)
}
