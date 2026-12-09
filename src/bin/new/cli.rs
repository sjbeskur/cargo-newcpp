use cargo_newcpp::TestScaffold;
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

    /// Generate a C ABI shim with C and Rust examples
    #[arg(long, conflicts_with_all = ["lib", "tests", "gtest"])]
    pub ffi: bool,

    /// Include an example test suite
    #[arg(long, value_enum, conflicts_with = "gtest")]
    pub tests: Option<TestScaffold>,

    /// Shortcut for --tests gtest
    #[arg(long)]
    pub gtest: bool,
}
