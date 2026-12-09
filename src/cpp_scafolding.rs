use crate::ffi_scaffold;
use clap::ValueEnum;
use handlebars::Handlebars;
use std::collections::BTreeMap;
use std::error::Error;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum TestScaffold {
    /// A dependency-free CTest smoke test
    Smoke,
    /// A GoogleTest unit test
    Gtest,
    /// A Catch2 unit test
    Catch2,
}

pub struct CPPProjectScafolding {
    destination: PathBuf,
    kind: ProjectKind,
    tests: Option<TestScaffold>,
}

#[derive(PartialEq, Eq)]
enum ProjectKind {
    Application,
    Library,
    Ffi,
}

impl CPPProjectScafolding {
    pub fn new(destination: impl AsRef<Path>, is_library: bool) -> Self {
        Self {
            destination: destination.as_ref().to_owned(),
            kind: if is_library {
                ProjectKind::Library
            } else {
                ProjectKind::Application
            },
            tests: None,
        }
    }

    pub fn ffi(destination: impl AsRef<Path>) -> Self {
        Self {
            destination: destination.as_ref().to_owned(),
            kind: ProjectKind::Ffi,
            tests: None,
        }
    }

    pub fn with_gtest(self, enabled: bool) -> Self {
        self.with_tests(enabled.then_some(TestScaffold::Gtest))
    }

    pub fn with_tests(mut self, tests: Option<TestScaffold>) -> Self {
        self.tests = tests;
        self
    }

    pub fn generate_project_scafolding(&self) -> Result<()> {
        self.write_project(true)
    }

    fn write_project(&self, new_destination: bool) -> Result<()> {
        let name = self
            .destination
            .file_name()
            .and_then(|name| name.to_str())
            .filter(|name| {
                name.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_')
                    && name
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
            })
            .ok_or("project name must start with a letter, digit, or underscore and use only ASCII letters, digits, hyphens, underscores, or periods")?;

        if self.kind == ProjectKind::Ffi {
            if self.tests.is_some() {
                return Err("the FFI scaffold includes its own smoke tests".into());
            }
            let files = ffi_scaffold::render(name)?;
            return self.write_files(
                new_destination,
                ffi_scaffold::DIRECTORIES,
                files
                    .iter()
                    .map(|(path, contents)| (path.as_str(), contents.as_str())),
            );
        }

        let is_library = self.kind == ProjectKind::Library;
        let with_gtest = self.tests == Some(TestScaffold::Gtest);
        let with_catch2 = self.tests == Some(TestScaffold::Catch2);
        let has_library = is_library || with_gtest || with_catch2;
        let templates = Handlebars::new();
        let data = BTreeMap::from([
            ("project_name", handlebars::JsonValue::from(name)),
            ("has_library", has_library.into()),
            ("is_library", is_library.into()),
            ("has_tests", self.tests.is_some().into()),
            ("with_gtest", with_gtest.into()),
            ("with_catch2", with_catch2.into()),
        ]);
        let cmake =
            templates.render_template(include_str!("../templates/fs/CMakeLists.txt.in"), &data)?;
        let readme =
            templates.render_template(include_str!("../templates/fs/README.md.in"), &data)?;
        let main =
            templates.render_template(include_str!("../templates/fs/src/main.cpp.in"), &data)?;

        let mut files = vec![
            ("CMakeLists.txt", cmake.as_str()),
            ("README.md", readme.as_str()),
            (".gitignore", include_str!("../templates/fs/gitignore.in")),
        ];
        let mut directories = vec!["src"];
        if !is_library {
            files.push(("src/main.cpp", main.as_str()));
        }
        if has_library {
            directories.push("include");
            files.extend([
                (
                    "include/greeting.hpp",
                    include_str!("../templates/fs/include/greeting.hpp.in"),
                ),
                (
                    "src/greeting.cpp",
                    include_str!("../templates/fs/src/greeting.cpp.in"),
                ),
            ]);
        }
        if let Some(tests) = self.tests {
            directories.push("tests");
            let (cmake, test_file) = match tests {
                TestScaffold::Gtest => (
                    include_str!("../templates/fs/test/CMakeGTest.make.in"),
                    (
                        "tests/example_test.cpp",
                        include_str!("../templates/fs/test/example_test.cpp.in"),
                    ),
                ),
                TestScaffold::Catch2 => (
                    include_str!("../templates/fs/test/catch2.cmake"),
                    (
                        "tests/example_test.cpp",
                        include_str!("../templates/fs/test/catch2_test.cpp.in"),
                    ),
                ),
                TestScaffold::Smoke if is_library => (
                    include_str!("../templates/fs/test/smoke-library.cmake"),
                    (
                        "tests/smoke_test.cpp",
                        include_str!("../templates/fs/test/smoke_test.cpp.in"),
                    ),
                ),
                TestScaffold::Smoke => (
                    include_str!("../templates/fs/test/smoke-app.cmake"),
                    (
                        "tests/check_output.cmake",
                        include_str!("../templates/fs/test/check_output.cmake"),
                    ),
                ),
            };
            files.extend([("tests/CMakeLists.txt", cmake), test_file]);
        }

        self.write_files(new_destination, &directories, files)
    }

    fn write_files<'a>(
        &self,
        new_destination: bool,
        directories: &[&str],
        files: impl IntoIterator<Item = (&'a str, &'a str)>,
    ) -> Result<()> {
        let mut created_dirs = Vec::new();
        let mut created_files = Vec::new();
        if new_destination {
            let path = &self.destination;
            fs::create_dir(path).map_err(|error| {
                io::Error::new(
                    error.kind(),
                    format!("could not create {}: {error}", path.display()),
                )
            })?;
            created_dirs.push(path.clone());
        }

        let result = (|| {
            for directory in directories {
                let path = self.destination.join(directory);
                match fs::create_dir(&path) {
                    Ok(()) => created_dirs.push(path),
                    Err(error)
                        if !new_destination
                            && error.kind() == io::ErrorKind::AlreadyExists
                            && path.symlink_metadata()?.is_dir() => {}
                    Err(error) => {
                        return Err(io::Error::new(
                            error.kind(),
                            format!("could not create {}: {error}", path.display()),
                        ));
                    }
                }
            }
            for (file, contents) in files {
                let path = self.destination.join(file);
                let write_error = |error: io::Error| {
                    io::Error::new(
                        error.kind(),
                        format!("could not write {}: {error}", path.display()),
                    )
                };
                let mut file = File::create_new(&path).map_err(write_error)?;
                created_files.push(path.clone());
                file.write_all(contents.as_bytes()).map_err(write_error)?;
            }
            Ok(())
        })();

        if result.is_err() {
            for path in created_files.iter().rev() {
                let _ = fs::remove_file(path);
            }
            for path in created_dirs.iter().rev() {
                let _ = fs::remove_dir(path);
            }
        }
        result.map_err(Into::into)
    }
}

pub fn make_project_dir(project_dir: &str) -> io::Result<()> {
    fs::create_dir(project_dir)
}

pub fn make_defaults(project_dir: &str, is_library: bool) -> Result<()> {
    CPPProjectScafolding::new(project_dir, is_library).write_project(false)
}
