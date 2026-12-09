use std::process::ExitCode;

fn main() -> Result<ExitCode, Box<dyn std::error::Error>> {
    cargo_newcpp::test_runner::run("testcpp")
}
