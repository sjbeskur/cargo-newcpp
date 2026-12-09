# cargo newcpp

Create a small C++17 project with CMake using a Cargo-style command.

```sh
cargo install cargo-newcpp
cargo newcpp hello
cd hello
cargo buildcpp
./target/debug/bin/hello
```

Building requires a C++17 compiler and CMake 3.16 or later. `cargo buildcpp`
also requires Ninja. On Debian or Ubuntu, install them with
`sudo apt install build-essential cmake ninja-build`.

## Create a project

- `cargo newcpp hello` creates an executable with one source file.
- `cargo newcpp hello --lib` creates a static library with a public header and one source file.
- Add `--gtest` to either command to include a sample GoogleTest suite.

Each project includes a CMake file, a README with build instructions, and a
`.gitignore`. The destination must be a new directory. If Git is installed,
`newcpp` initializes a Git repository there.

## Build, test, and clean

Run these commands from the generated project directory.

| Command | Result |
| --- | --- |
| `cargo buildcpp` | Builds under `target/debug`. |
| `cargo buildcpp --release` | Builds under `target/release`. |
| `cargo gtest [--release]` | Runs configured tests for the selected build profile. |
| `cargo cleancpp` | Removes this project's CMake build directories under `target/`. |

The generated project also builds directly with CMake.

```sh
cmake -S . -B build
cmake --build build
```

Plain executable and library scaffolds build offline. With `--gtest`, CMake
uses an installed GoogleTest if available or downloads a pinned version.
Use `cmake -S . -B build -DBUILD_TESTING=OFF` to build that scaffold without
GoogleTest.

## Test cargo-newcpp

Run `cargo test --locked` with CMake, Ninja, and a C++17 compiler installed.
The CLI tests exercise the Cargo subcommands and block remote Git fetches
while building the generated projects.

## License

Choose either license for this project. [Apache 2.0](LICENSE-APACHE) or
[MIT](LICENSE).
