pub mod command_helper;
mod cpp_scafolding;

pub use cpp_scafolding::{CPPProjectScafolding, make_defaults, make_project_dir};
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
