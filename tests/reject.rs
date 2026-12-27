use std::process::{Command, Stdio};

const BIN: &str = env!("CARGO_BIN_EXE_wallpaper-studio-svg");

fn rejected(config: Option<&str>, why: &str) {
    let dir = std::env::temp_dir().join(format!(
        "wallpaper-studio-svg-reject-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("parameters.json");
    if let Some(text) = config {
        std::fs::write(&path, text).unwrap();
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

// through the binary: `main` handing its code to the shell is the one line a
// call to `run` cannot cover
#[test]
fn two_arguments_are_a_usage_error() {
    let out = Command::new(BIN)
        .args(["a.json", "b.json"])
        .output()
        .expect("the binary runs");
    assert_eq!(out.status.code(), Some(2));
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
    std::fs::write(&path, r#"{"output":{"stdout":{}}}"#).unwrap();
    let out = Command::new(BIN).arg(&path).output().unwrap();
    assert!(out.status.success());
    assert!(out.stdout.starts_with(b"<svg"));

    let defaults = Command::new(BIN).current_dir(&dir).output().unwrap();
    assert!(defaults.status.success());
    let name = String::from_utf8(defaults.stdout).unwrap();
    assert_eq!(
        name.trim(),
        "out/trihex-static-rotate-hexatri-none-none-1920x1080.svg"
    );
    assert_eq!(std::fs::read(dir.join(name.trim())).unwrap(), out.stdout);
    std::fs::remove_dir_all(dir).unwrap();
}

#[cfg(unix)]
#[test]
fn a_non_utf8_argument_does_not_panic() {
    use std::os::unix::ffi::OsStrExt;
    let out = Command::new(BIN)
        .arg(std::ffi::OsStr::from_bytes(b"\xff"))
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
}

#[test]
fn output_failures_name_the_sink_not_the_config() {
    let dir = std::env::temp_dir().join(format!("wallpaper-studio-svg-io-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let config = dir.join("config.json");
    let run = |sink: serde_json::Value, stdout: Stdio, label: &str| {
        std::fs::write(&config, serde_json::json!({"output": sink}).to_string()).unwrap();
        let out = Command::new(BIN)
            .current_dir(&dir)
            .arg("config.json")
            .stdout(stdout)
            .output()
            .unwrap();
        let message = String::from_utf8(out.stderr).unwrap();
        assert_eq!(out.status.code(), Some(2), "{message}");
        assert!(message.starts_with(label), "{message}");
    };
    run(
        serde_json::json!({"file":{"path":"missing/out.svg"}}),
        Stdio::null(),
        "missing/out.svg:",
    );
    run(
        serde_json::json!({"directory":{"path":"config.json/sub"}}),
        Stdio::null(),
        "config.json/sub:",
    );
    for sink in [
        serde_json::json!({"stdout":{}}),
        serde_json::json!({"file":{"path":"out.svg"}}),
        serde_json::json!({"directory":{}}),
    ] {
        let (reader, writer) = std::io::pipe().unwrap();
        drop(reader);
        run(sink, writer.into(), "stdout:");
    }
    std::fs::remove_dir_all(dir).unwrap();
}
