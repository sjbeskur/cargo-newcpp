use cargo_newcpp::CPPProjectScafolding;
use cargo_newcpp::command_helper::{cargo_args, run_command};
use clap::Parser;
use color_print::cprintln;
use std::io;
use std::process::{Command, Stdio};

mod cli;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = cli::Cli::parse_from(cargo_args("newcpp"));
    CPPProjectScafolding::new(&args.destination, args.lib)
        .with_gtest(args.gtest)
        .generate_project_scafolding()?;

    let kind = if args.lib { "library" } else { "application" };
    cprintln!(
        "   <green,bold>Created</green,bold> C++ {kind} `{}`",
        args.destination.display()
    );

    let mut git = Command::new("git");
    git.arg("init")
        .current_dir(&args.destination)
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    match run_command(&mut git) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => eprintln!("warning: {error}"),
        Ok(status) if !status.success() => eprintln!("warning: git init failed ({status})"),
        Ok(_) => {}
    }

    Ok(())
}
