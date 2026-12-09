use cargo_newcpp::command_helper::{cargo_args, run_command};
use cargo_newcpp::{CPPProjectScafolding, TestScaffold};
use clap::Parser;
use color_print::cprintln;
use std::io;
use std::process::{Command, Stdio};

mod cli;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = cli::Cli::parse_from(cargo_args("newcpp"));
    let (scaffold, kind) = if args.ffi {
        (CPPProjectScafolding::ffi(&args.destination), "FFI shim")
    } else {
        let scaffold = CPPProjectScafolding::new(&args.destination, args.lib)
            .with_tests(args.tests.or(args.gtest.then_some(TestScaffold::Gtest)));
        (scaffold, if args.lib { "library" } else { "application" })
    };
    scaffold.generate_project_scafolding()?;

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
