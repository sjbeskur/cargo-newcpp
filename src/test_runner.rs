use crate::command_helper::{BuildProfile, cargo_args, exit_code, run_command};
use clap::{CommandFactory, FromArgMatches, Parser};
use std::path::Path;
use std::process::{Command, ExitCode};

#[derive(Parser)]
#[command(version, about = "Run tests in a CMake build directory")]
struct Cli {
    #[command(flatten)]
    profile: BuildProfile,
}

pub fn run(subcommand: &str) -> Result<ExitCode, Box<dyn std::error::Error>> {
    let matches = Cli::command()
        .bin_name(format!("cargo {subcommand}"))
        .get_matches_from(cargo_args(subcommand));
    let args = Cli::from_arg_matches(&matches)?;

    let target_dir = Path::new(args.profile.target_dir());
    let legacy_test_dir = target_dir.join("tests");
    let test_dir = [target_dir, &legacy_test_dir]
        .into_iter()
        .find(|dir| dir.join("CTestTestfile.cmake").is_file())
        .ok_or_else(|| {
            format!(
                concat!(
                    "tests are not configured in {}. Build this profile with testing enabled. ",
                    "For a new project, choose a suite with cargo newcpp <name> --tests <smoke|gtest|catch2>."
                ),
                target_dir.display()
            )
        })?;

    let status = run_command(
        Command::new("ctest")
            .arg("--output-on-failure")
            .current_dir(test_dir),
    )?;
    Ok(exit_code(status))
}
