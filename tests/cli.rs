#![cfg(all(
    feature = "new",
    feature = "build",
    feature = "clean",
    feature = "gtest"
))]

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::time::{SystemTime, UNIX_EPOCH};

struct Workspace(PathBuf);

impl Workspace {
    fn new(name: &str) -> Self {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = env::temp_dir().join(format!(
            "cargo-newcpp-{name}-{}-{nonce}",
            std::process::id()
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn write(&self, path: &str, contents: &str) {
        fs::write(self.0.join(path), contents).unwrap();
    }

    fn cargo(&self, args: &[&str]) -> Output {
        cargo(&self.0, args)
    }
}

impl Drop for Workspace {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn cargo(cwd: &Path, args: &[&str]) -> Output {
    let bin_dir = Path::new(env!("CARGO_BIN_EXE_cargo-newcpp"))
        .parent()
        .unwrap();
    let path = env::join_paths(
        std::iter::once(bin_dir.to_path_buf())
            .chain(env::split_paths(&env::var_os("PATH").unwrap_or_default())),
    )
    .unwrap();
    Command::new(env!("CARGO"))
        .current_dir(cwd)
        .args(args)
        .env("PATH", path)
        .env("GIT_ALLOW_PROTOCOL", "file")
        .output()
        .unwrap()
}

fn cmake(cwd: &Path, args: &[&str]) -> Output {
    Command::new("cmake")
        .current_dir(cwd)
        .args(args)
        .env("GIT_ALLOW_PROTOCOL", "file")
        .output()
        .unwrap()
}

fn output_text(output: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

fn success(output: Output) -> String {
    assert!(output.status.success(), "{}", output_text(&output));
    output_text(&output)
}

fn failure(output: Output) -> String {
    assert!(!output.status.success(), "{}", output_text(&output));
    output_text(&output)
}

#[test]
fn new_rejects_existing_destinations_and_unknown_arguments() {
    let workspace = Workspace::new("new");
    fs::create_dir(workspace.0.join("existing")).unwrap();
    workspace.write("existing/README.md", "original");
    workspace.write("existing/CMakeLists.txt", "# original");

    assert!(failure(workspace.cargo(&["newcpp", "existing"])).contains("existing"));
    assert_eq!(
        fs::read_to_string(workspace.0.join("existing/README.md")).unwrap(),
        "original"
    );
    assert_eq!(
        fs::read_to_string(workspace.0.join("existing/CMakeLists.txt")).unwrap(),
        "# original"
    );
    assert!(!workspace.0.join("existing/src").exists());
    assert!(success(workspace.cargo(&["newcpp", "--help"])).contains("Usage: cargo newcpp"));
    assert!(!workspace.0.join("--help").exists());
    failure(workspace.cargo(&["newcpp", "typo", "--unknown"]));
    assert!(!workspace.0.join("typo").exists());
    failure(workspace.cargo(&["newcpp", "invalid", "--tests", "unknown"]));
    failure(workspace.cargo(&["newcpp", "conflict", "--tests", "smoke", "--gtest"]));
    failure(workspace.cargo(&["newcpp", "ffi-conflict", "--ffi", "--lib"]));
    failure(workspace.cargo(&["newcpp", "ffi-conflict", "--ffi", "--tests", "smoke"]));
    failure(workspace.cargo(&["newcpp", "ffi-conflict", "--ffi", "--gtest"]));
    assert!(!workspace.0.join("invalid").exists());
    assert!(!workspace.0.join("conflict").exists());
    assert!(!workspace.0.join("ffi-conflict").exists());
}

#[test]
fn a_failed_write_rolls_back_the_scaffold_files() {
    let workspace = Workspace::new("rollback");
    workspace.write("README.md", "original");

    let error = cargo_newcpp::make_defaults(workspace.0.to_str().unwrap(), false).unwrap_err();
    assert!(error.to_string().contains("README.md"));
    assert_eq!(
        fs::read_to_string(workspace.0.join("README.md")).unwrap(),
        "original"
    );
    assert!(!workspace.0.join("CMakeLists.txt").exists());
    assert!(!workspace.0.join("src").exists());
}

#[test]
fn generates_and_builds_a_minimal_executable() {
    let workspace = Workspace::new("app");
    fs::create_dir(workspace.0.join("parent directory")).unwrap();
    success(workspace.cargo(&["newcpp", "parent directory/hello-world"]));
    let project = workspace.0.join("parent directory/hello-world");

    assert!(project.join("src/main.cpp").is_file());
    for optional in ["include", "tests", "cmake"] {
        assert!(!project.join(optional).exists());
    }
    assert!(success(cargo(&project, &["buildcpp", "--help"])).contains("Usage: cargo buildcpp"));
    success(cargo(&project, &["buildcpp"]));
    let executable = format!("hello-world{}", env::consts::EXE_SUFFIX);
    let output = Command::new(project.join("target/debug/bin").join(executable))
        .output()
        .unwrap();
    assert_eq!(success(output).trim(), "Hello, C++!");
}

#[test]
fn generates_and_builds_a_minimal_library() {
    let workspace = Workspace::new("lib");
    success(workspace.cargo(&["newcpp", "greetings", "--lib"]));
    let project = workspace.0.join("greetings");
    assert!(project.join("include/greeting.hpp").is_file());
    assert!(project.join("src/greeting.cpp").is_file());
    assert!(!project.join("tests").exists());

    fs::write(
        project.join("consumer.cpp"),
        "#include \"greeting.hpp\"\nint main() { return greeting(\"C++\") != \"Hello, C++!\"; }\n",
    )
    .unwrap();
    let cmake_path = project.join("CMakeLists.txt");
    let mut contents = fs::read_to_string(&cmake_path).unwrap();
    contents.push_str("\nadd_executable(consumer consumer.cpp)\ntarget_link_libraries(consumer PRIVATE greetings_lib)\n");
    fs::write(cmake_path, contents).unwrap();

    success(cargo(&project, &["buildcpp", "--release"]));
    let executable = format!("consumer{}", env::consts::EXE_SUFFIX);
    success(
        Command::new(project.join("target/release").join(executable))
            .output()
            .unwrap(),
    );
}

#[test]
fn framework_scaffolds_can_build_with_testing_disabled() {
    let workspace = Workspace::new("optional-frameworks");
    for (project_name, args) in [
        ("gtest-app", vec!["newcpp", "gtest-app", "--gtest"]),
        (
            "gtest-lib",
            vec!["newcpp", "gtest-lib", "--tests", "gtest", "--lib"],
        ),
        ("catch-app", vec!["newcpp", "catch-app", "--tests=catch2"]),
        (
            "catch-lib",
            vec!["newcpp", "catch-lib", "--tests", "catch2", "--lib"],
        ),
    ] {
        success(workspace.cargo(&args));
        let project = workspace.0.join(project_name);
        assert!(project.join("tests/CMakeLists.txt").is_file());
        assert!(project.join("tests/example_test.cpp").is_file());
        success(cmake(
            &project,
            &[
                "-S",
                ".",
                "-B",
                "build",
                "-G",
                "Ninja",
                "-DBUILD_TESTING=OFF",
            ],
        ));
        success(cmake(&project, &["--build", "build"]));
        assert!(!project.join("build/CTestTestfile.cmake").exists());
    }
}

#[cfg(feature = "testcpp")]
#[test]
fn app_smoke_test_runs_offline_and_detects_wrong_output() {
    let workspace = Workspace::new("smoke app");
    success(workspace.cargo(&["newcpp", "app", "--tests", "smoke"]));
    let project = workspace.0.join("app");
    assert!(success(cargo(&project, &["testcpp", "--help"])).contains("Usage: cargo testcpp"));

    success(cargo(&project, &["buildcpp"]));
    assert!(success(cargo(&project, &["testcpp"])).contains("app.smoke"));

    workspace.write(
        "app/src/main.cpp",
        "#include <iostream>\nint main() { std::cout << \"Unexpected greeting\\n\"; }\n",
    );
    success(cargo(&project, &["buildcpp"]));
    assert!(failure(cargo(&project, &["testcpp"])).contains("Unexpected greeting"));
}

#[cfg(feature = "testcpp")]
#[test]
fn library_smoke_test_runs_offline_in_release() {
    let workspace = Workspace::new("smoke-lib");
    success(workspace.cargo(&["newcpp", "lib", "--lib", "--tests", "smoke"]));
    let project = workspace.0.join("lib");

    success(cargo(&project, &["buildcpp", "--release"]));
    assert!(success(cargo(&project, &["testcpp", "--release"])).contains("lib.smoke"));
}

#[cfg(feature = "testcpp")]
#[test]
fn ffi_scaffold_builds_and_tests_offline() {
    let workspace = Workspace::new("ffi example");
    let name = "9ffi-test.v1";
    success(workspace.cargo(&["newcpp", name, "--ffi"]));
    let project = workspace.0.join(name);
    assert!(project.join("include/shim_9ffi_test_v1.h").is_file());
    assert!(project.join("upstream/CMakeLists.txt").is_file());

    for profile in [None, Some("--release")] {
        let mut build_args = vec!["buildcpp"];
        build_args.extend(profile);
        success(cargo(&project, &build_args));

        let mut c_test_args = vec!["testcpp"];
        c_test_args.extend(profile);
        assert!(success(cargo(&project, &c_test_args)).contains("9ffi-test.v1.ffi-c"));

        #[cfg(target_os = "linux")]
        {
            let mut rust_test_args = vec![
                "test",
                "--offline",
                "--manifest-path",
                "examples/rust/Cargo.toml",
            ];
            rust_test_args.extend(profile);
            let output = success(cargo(&project, &rust_test_args));
            assert!(output.contains("counter_lifecycle"));
            assert!(output.contains("rejects_invalid_initial_value"));
        }
    }
}

#[test]
fn build_stops_after_a_failed_configuration() {
    let workspace = Workspace::new("build-error");
    failure(workspace.cargo(&["buildcpp"]));
    workspace.write(
        "CMakeLists.txt",
        "cmake_minimum_required(VERSION 3.16)\nproject(broken NONE)\n",
    );
    success(workspace.cargo(&["buildcpp"]));
    workspace.write(
        "CMakeLists.txt",
        "cmake_minimum_required(VERSION 3.16)\nproject(broken NONE)\nmessage(FATAL_ERROR \"test configuration failure\")\n",
    );
    let output = failure(workspace.cargo(&["buildcpp"]));
    assert_eq!(
        output.matches("test configuration failure").count(),
        1,
        "{output}"
    );
}

#[test]
fn gtest_returns_the_ctest_exit_code_and_output() {
    let workspace = Workspace::new("test-error");
    failure(workspace.cargo(&["gtest"]));
    workspace.write(
        "CMakeLists.txt",
        r#"cmake_minimum_required(VERSION 3.16)
project(test_failure NONE)
enable_testing()
add_test(NAME intentional_failure COMMAND "${CMAKE_COMMAND}" -E false)
"#,
    );
    success(workspace.cargo(&["buildcpp", "--release"]));
    let output = workspace.cargo(&["gtest", "--release"]);
    assert_eq!(output.status.code(), Some(8), "{}", output_text(&output));
    assert!(output_text(&output).contains("intentional_failure"));
}

#[test]
fn gtest_can_run_a_suite_registered_in_the_legacy_tests_directory() {
    let workspace = Workspace::new("legacy-tests");
    workspace.write(
        "CMakeLists.txt",
        "cmake_minimum_required(VERSION 3.16)\nproject(legacy NONE)\nadd_subdirectory(tests)\n",
    );
    fs::create_dir(workspace.0.join("tests")).unwrap();
    workspace.write(
        "tests/CMakeLists.txt",
        "enable_testing()\nadd_test(NAME legacy_test COMMAND \"${CMAKE_COMMAND}\" -E true)\n",
    );

    success(workspace.cargo(&["buildcpp"]));
    assert!(success(workspace.cargo(&["gtest"])).contains("legacy_test"));
}

#[test]
fn clean_only_removes_build_directories_for_this_project() {
    let workspace = Workspace::new("clean");
    fs::create_dir_all(workspace.0.join("target/debug")).unwrap();
    workspace.write("target/debug/sentinel", "keep");
    success(workspace.cargo(&["cleancpp", "--help"]));
    failure(workspace.cargo(&["cleancpp"]));
    assert!(workspace.0.join("target/debug/sentinel").is_file());

    workspace.write(
        "CMakeLists.txt",
        "cmake_minimum_required(VERSION 3.16)\nproject(owned NONE)\n",
    );
    success(workspace.cargo(&["cleancpp"]));
    assert!(workspace.0.join("target/debug/sentinel").is_file());

    let foreign = Workspace::new("foreign");
    foreign.write(
        "CMakeLists.txt",
        "cmake_minimum_required(VERSION 3.16)\nproject(foreign NONE)\n",
    );
    success(cmake(
        &workspace.0,
        &[
            "-S",
            foreign.0.to_str().unwrap(),
            "-B",
            "target/release",
            "-G",
            "Ninja",
        ],
    ));
    success(workspace.cargo(&["buildcpp"]));
    success(workspace.cargo(&["cleancpp"]));
    success(workspace.cargo(&["cleancpp"]));

    assert!(!workspace.0.join("target/debug").exists());
    assert!(workspace.0.join("target/release/CMakeCache.txt").is_file());
}
