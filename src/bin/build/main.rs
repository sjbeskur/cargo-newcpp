use cargo_newcpp::command_helper::{BuildProfile, cargo_args, exit_code, run_command};
use clap::Parser;
use std::path::Path;
use std::process::{Command, ExitCode};

#[derive(Parser)]
#[command(
    bin_name = "cargo buildcpp",
    version,
    about = "Configure and build a CMake project"
)]
struct Cli {
    #[command(flatten)]
    profile: BuildProfile,
}

fn main() -> Result<ExitCode, Box<dyn std::error::Error>> {
    let args = Cli::parse_from(cargo_args("buildcpp"));
    if !Path::new("CMakeLists.txt").is_file() {
        return Err("could not find CMakeLists.txt in the current directory".into());
    }

    let target_dir = args.profile.target_dir();
    let build_type = args.profile.cmake_build_type();
    let status = run_command(Command::new("cmake").args([
        "-S",
        ".",
        "-B",
        target_dir,
        "-G",
        "Ninja",
        &format!("-DCMAKE_BUILD_TYPE={build_type}"),
    ]))?;
    if !status.success() {
        return Ok(exit_code(status));
    }

    let status = run_command(Command::new("cmake").args(["--build", target_dir]))?;
    Ok(exit_code(status))
}
