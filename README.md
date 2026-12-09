# cargo newcpp

Scaffold a small C++17 project with CMake and build it with Cargo-style commands.

## Install

Install the published 0.8.0 release from crates.io.

```sh
cargo install cargo-newcpp --version 0.8.0 --locked
```

To use the new smoke and Catch2 scaffolds, `cargo testcpp`, and `--ffi`, install
from the root of this checkout.

```sh
cargo install --path . --locked
```

Use a Rust toolchain that supports edition 2024. To build the generated
projects, install a C++17 compiler and CMake 3.16 or later. `cargo buildcpp`
also requires Ninja. The FFI scaffold uses a C99 compiler as well. On
Debian or Ubuntu, the native tools are available through
`sudo apt install build-essential cmake ninja-build`.

## Quick start

This example works with the published release and the current checkout.

```sh
cargo newcpp hello
cd hello
cargo buildcpp
./target/debug/bin/hello
```

Use `cargo newcpp greetings --lib` for a static library with a public header.
Choose a new destination directory. Each scaffold includes its own CMake file,
README, and `.gitignore`. If Git is available, the command initializes a
repository there.

## Generate and run tests

The current checkout supports the following test options for an executable
or static library.

| Option | Sample |
| --- | --- |
| `--tests smoke` | Offline CTest check of program output or a library function. |
| `--tests catch2` | Catch2 unit test. |
| `--tests gtest` | GoogleTest unit test. `--gtest` is a shortcut. |

```sh
cargo newcpp greetings-tested --lib --tests smoke
(cd greetings-tested && cargo buildcpp && cargo testcpp)

cargo newcpp hello-catch --tests catch2
(cd hello-catch && cargo buildcpp --release && cargo testcpp --release)
```

On 0.8.0, use `cargo newcpp hello-gtest --gtest`, then run
`cargo buildcpp` and `cargo gtest` in the generated directory. Those commands
also work with the current checkout.

Plain projects and smoke tests build offline. When a project uses Catch2 or
GoogleTest, CMake tries the installed framework first and otherwise fetches
the version pinned by the scaffold. For a project with tests, configure
CMake with `-DBUILD_TESTING=OFF` to build just the application or library.

## Wrap a C++ library for Rust FFI

The `--ffi` scaffold builds a shared C ABI shim around a small C++ library in
`upstream/`. Its C and Rust tests exercise handle ownership, successful calls,
and C++ exceptions translated into status codes. The Rust example targets
native Linux builds and can build offline after the shim is built.

```sh
cargo newcpp counter-shim --ffi
cd counter-shim
cargo buildcpp
cargo testcpp
cargo test --offline --manifest-path examples/rust/Cargo.toml
```

Replace the example dependency in `CMakeLists.txt` and adapt the implementation
in `src/counter_shim.cpp`. The generated README shows how to keep the public C
header and Rust declarations in sync, point Rust at a separate CMake build,
and generate bindings with `bindgen`.

## Build, test, and clean

Run these commands from the generated project's root.

| Command | What it does |
| --- | --- |
| `cargo buildcpp [--debug\|--release]` | Configures and builds in `target/debug` by default or `target/release` with `--release`. |
| `cargo testcpp [--debug\|--release]` | Runs CTest in the matching build directory. |
| `cargo gtest [--debug\|--release]` | Runs the same CTest workflow. This command is also available in 0.8.0. |
| `cargo cleancpp` | Removes this project's CMake build directories under `target/`. |

If CTest reports that tests are unconfigured, check that you created the
project with tests and built the same profile you're trying to test.

For the plain CMake workflow and target layout, see the
[CMake notes](docs/cmake.txt).

## Develop cargo-newcpp

Run `just` from the repository root to list recipes. `just check` checks
formatting, runs Clippy, and runs the integration tests. The
[developer notes](docs/dev_notes.txt) walk through `just publish-dry-run` and
`just publish`. Changes by release are recorded in the [changelog](CHANGELOG.rst).

## License

Choose either license for this project. [Apache 2.0](LICENSE-APACHE) or
[MIT](LICENSE).
