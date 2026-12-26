use std::io::Write;

fn rejected(config: Option<&str>, why: &str) {
    let dir = std::env::temp_dir().join(format!(
        "wallpaper-studio-svg-reject-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("parameters.json");
    if let Some(text) = config {
        let mut f = std::fs::File::create(&path).unwrap();
        f.write_all(text.as_bytes()).unwrap();
    } else {
        let _ = std::fs::remove_file(&path);
    }
    let code = wallpaper_studio_svg::run(&[path.to_string_lossy().into_owned()]);
    std::fs::remove_dir_all(&dir).ok();
    assert_eq!(code, 2, "{why}: expected exit 2, got {code}");
}

#[test]
fn every_bad_config_exits_two() {
    rejected(
        Some(r#"{"icon":{"ship":{"motion":"ROTATE"}}}"#),
        "the ship must not accept a motion",
    );
    rejected(
        Some(r#"{"overlay":{"angle":90}}"#),
        "matrix knobs outside matrix must be rejected",
    );
    rejected(
        Some(r#"{"output":{"file":{"path":"a.svg"},"stdout":{}}}"#),
        "two output sinks at once must be rejected",
    );
    rejected(
        Some(r#"{"backgrond":{}}"#),
        "a typo'd key must be rejected, not silently ignored",
    );
    rejected(
        Some(r#"{"background":{"trihex":{"motion":"CLOSEOPEN","image":"NONE"}}}"#),
        "closeopen without an image must be rejected",
    );
    rejected(
        Some(r#"{"overlay":{"matrix":{"angle":400}}}"#),
        "an out-of-range matrix angle must be rejected",
    );
    rejected(
        Some(r#"{"overlay":{"matrix":{"color":"395e53"}}}"#),
        "a malformed matrix colour must be rejected",
    );
    rejected(
        Some(r#"{"output":{"directory":{"resolutions":["1080"]}}}"#),
        "a malformed resolution must be rejected",
    );
    rejected(Some("{not json"), "malformed JSON must be rejected");
    rejected(None, "a missing config file must be rejected");
}

#[test]
fn two_arguments_are_a_usage_error() {
    let args = ["--configs".to_string(), "--configs".to_string()];
    assert_eq!(wallpaper_studio_svg::run(&args), 2);
}

// the only line `run` cannot cover: `main` has to hand its code to the shell
#[test]
fn the_binary_exits_with_the_code_run_returns() {
    let status = std::process::Command::new(env!("CARGO_BIN_EXE_wallpaper-studio-svg"))
        .args(["--configs", "--configs"])
        .stderr(std::process::Stdio::null())
        .status()
        .expect("the binary runs");
    assert_eq!(status.code(), Some(2));
}

// the control: otherwise a run() that always returned 2 would pass every rejection above
#[test]
fn a_valid_config_exits_zero() {
    // own directory: tests run in parallel
    let dir = std::env::temp_dir().join(format!(
        "wallpaper-studio-svg-accept-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("parameters.json");
    let mut f = std::fs::File::create(&path).unwrap();
    f.write_all(br#"{"output":{"stdout":{}}}"#).unwrap();
    let code = wallpaper_studio_svg::run(&[path.to_string_lossy().into_owned()]);
    std::fs::remove_dir_all(&dir).ok();
    assert_eq!(code, 0, "a valid config must exit 0, got {code}");
}
