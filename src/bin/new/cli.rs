use clap::Parser;
use std::path::PathBuf;

#[derive(Parser)]
#[command(bin_name = "cargo newcpp", version, about = "Create a C++ project")]
pub struct Cli {
    /// Path to a new project directory
    pub destination: PathBuf,

    /// Generate a library instead of an executable
    #[arg(long)]
    pub lib: bool,

    /// Include an example GoogleTest suite
    #[arg(long)]
    pub gtest: bool,
}
