//! Keep the generator standalone and SVG markup in templates.

use std::path::{Path, PathBuf};

#[test]
fn the_generator_is_independent_of_studio_playback() {
    assert!(!Path::new("project/Cargo.toml").exists());
    let lock = include_str!("../Cargo.lock");
    for package in ["wallpaper-studio-project", "wallpaper-bind"] {
        assert!(
            !lock.contains(&format!("name = \"{package}\"")),
            "unexpected dependency: {package}"
        );
    }
}

fn sources(dir: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(dir)
        .expect("a readable directory")
        .flat_map(|entry| {
            let path = entry.expect("a readable entry").path();
            if path.is_dir() {
                sources(&path)
            } else if path.extension().is_some_and(|e| e == "rs") {
                vec![path]
            } else {
                vec![]
            }
        })
        .collect()
}

#[test]
fn purity_walks_subfolders() {
    assert!(
        sources(Path::new("src")).contains(&Path::new("src").join("blueprint").join("trihex.rs"))
    );
}

/// A smoke test, not a proof -- `format!("{x}<polygon")` would slip through.
#[test]
fn no_svg_markup_in_rust_sources() {
    for path in sources(Path::new("src")) {
        let src = std::fs::read_to_string(&path).expect("valid utf-8");
        let production = match src.find("#[cfg(test)]") {
            Some(i) => &src[..i],
            None => &src[..],
        };
        assert!(
            !production.contains("\"<"),
            "{} contains SVG markup outside its #[cfg(test)] module; \
             move it into templates/ instead of building it in Rust",
            path.display()
        );
    }
}
