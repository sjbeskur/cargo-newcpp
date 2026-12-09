use cargo_newcpp::command_helper::{BuildProfile, cargo_args, exit_code, run_command};
use clap::Parser;
use std::path::Path;
use std::process::{Command, ExitCode};

#[derive(Parser)]
#[command(
    bin_name = "cargo gtest",
    version,
    about = "Run tests in a CMake build directory"
)]
struct Cli {
    #[command(flatten)]
    profile: BuildProfile,
}

fn main() -> Result<ExitCode, Box<dyn std::error::Error>> {
    let args = Cli::parse_from(cargo_args("gtest"));
    let target_dir = Path::new(args.profile.target_dir());
    let legacy_test_dir = target_dir.join("tests");
    let test_dir = [target_dir, &legacy_test_dir]
        .into_iter()
        .find(|dir| dir.join("CTestTestfile.cmake").is_file())
        .ok_or_else(|| {
            format!(
                "tests are not configured in {}; build the project with tests enabled first",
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
