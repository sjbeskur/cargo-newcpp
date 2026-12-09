pub mod command_helper;
mod cpp_scafolding;
mod ffi_scaffold;
#[cfg(any(feature = "gtest", feature = "testcpp"))]
pub mod test_runner;

pub use cpp_scafolding::{CPPProjectScafolding, TestScaffold, make_defaults, make_project_dir};
pub use std::error::Error;

pub enum FileTypes<'a> {
    Main,
    Library,
    Header,
    Cmake(&'a str),
    CmakeModule,
    CmakeTest,
    GitIgnore,
    UnitTestExample,
    ReadMe(&'a str),
}
