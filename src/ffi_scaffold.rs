use handlebars::{Handlebars, RenderError};
use std::collections::BTreeMap;

pub(crate) const DIRECTORIES: &[&str] = &[
    "include",
    "src",
    "upstream",
    "tests",
    "examples",
    "examples/rust",
    "examples/rust/src",
];

pub(crate) fn render(project_name: &str) -> Result<Vec<(String, String)>, RenderError> {
    let words: Vec<_> = project_name
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|word| !word.is_empty())
        .collect();
    let name = words.join("_").to_ascii_lowercase();
    let prefix = if name.is_empty() {
        String::from("ffi_shim")
    } else if name.starts_with(|c: char| c.is_ascii_digit()) {
        format!("shim_{name}")
    } else {
        name
    };
    let data = BTreeMap::from([
        ("project_name", project_name.to_owned()),
        ("prefix", prefix.clone()),
        ("prefix_upper", prefix.to_ascii_uppercase()),
    ]);
    let renderer = Handlebars::new();
    let templates = [
        (
            "CMakeLists.txt".into(),
            include_str!("../templates/ffi/CMakeLists.txt.in"),
        ),
        (
            "README.md".into(),
            include_str!("../templates/ffi/README.md.in"),
        ),
        (
            ".gitignore".into(),
            include_str!("../templates/ffi/gitignore.in"),
        ),
        (
            format!("include/{prefix}.h"),
            include_str!("../templates/ffi/shim.h.in"),
        ),
        (
            format!("src/{prefix}.cpp"),
            include_str!("../templates/ffi/shim.cpp.in"),
        ),
        (
            "upstream/CMakeLists.txt".into(),
            include_str!("../templates/ffi/upstream.cmake.in"),
        ),
        (
            "upstream/counter.hpp".into(),
            include_str!("../templates/ffi/counter.hpp.in"),
        ),
        (
            "upstream/counter.cpp".into(),
            include_str!("../templates/ffi/counter.cpp.in"),
        ),
        (
            "tests/ffi_smoke.c".into(),
            include_str!("../templates/ffi/ffi_smoke.c.in"),
        ),
        (
            "examples/rust/Cargo.toml".into(),
            include_str!("../templates/ffi/Cargo.toml.in"),
        ),
        (
            "examples/rust/build.rs".into(),
            include_str!("../templates/ffi/build.rs.in"),
        ),
        (
            "examples/rust/src/lib.rs".into(),
            include_str!("../templates/ffi/lib.rs.in"),
        ),
    ];
    templates
        .into_iter()
        .map(|(path, template)| Ok((path, renderer.render_template(template, &data)?)))
        .collect()
}
