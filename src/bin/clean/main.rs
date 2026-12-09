use cargo_newcpp::command_helper::{BUILD_DIRECTORIES, cargo_args};
use clap::Parser;
use std::fs;
use std::io;
use std::path::Path;

#[derive(Parser)]
#[command(
    bin_name = "cargo cleancpp",
    version,
    about = "Remove this project's CMake build directories"
)]
struct Cli {}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    Cli::parse_from(cargo_args("cleancpp"));
    if !Path::new("CMakeLists.txt").is_file() {
        return Err("could not find CMakeLists.txt in the current directory".into());
    }
    if !is_directory(Path::new("target"))? {
        return Ok(());
    }

    let source = std::env::current_dir()?.canonicalize()?;
    for path in BUILD_DIRECTORIES.map(Path::new) {
        if is_directory(path)? && belongs_to_project(path, &source)? {
            fs::remove_dir_all(path).map_err(|error| {
                io::Error::new(
                    error.kind(),
                    format!("could not remove {}: {error}", path.display()),
                )
            })?;
        }
    }

    Ok(())
}

fn is_directory(path: &Path) -> io::Result<bool> {
    match path.symlink_metadata() {
        Ok(metadata) => Ok(metadata.is_dir()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error),
    }
}

fn belongs_to_project(build: &Path, source: &Path) -> io::Result<bool> {
    let cache_path = build.join("CMakeCache.txt");
    match cache_path.symlink_metadata() {
        Ok(metadata) if metadata.is_file() => {}
        Ok(_) => return Ok(false),
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(error),
    }

    let cache = fs::read_to_string(cache_path)?;
    let cached_path = |key| {
        cache
            .lines()
            .find_map(|line| line.strip_prefix(key))
            .and_then(|path| Path::new(path).canonicalize().ok())
    };
    Ok(
        cached_path("CMAKE_HOME_DIRECTORY:INTERNAL=").as_deref() == Some(source)
            && cached_path("CMAKE_CACHEFILE_DIR:INTERNAL=").as_deref()
                == Some(&build.canonicalize()?),
    )
}
