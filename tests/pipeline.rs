use wallpaper_studio_svg::{Error, load, render_to_string};

#[test]
fn render_to_string_is_the_pipeline_the_cli_runs() {
    let (_, scene) = load("{}").expect("{} is a complete config");
    assert_eq!(
        render_to_string("{}", 640, 360).unwrap(),
        wallpaper_studio_svg::svg::build_svg(640, 360, &scene),
        "render_to_string must produce exactly what the CLI would write"
    );
}

#[test]
fn render_to_string_validates_before_it_renders() {
    let e = render_to_string(
        r#"{"background":{"trihex":{"motion":"CLOSEOPEN","image":"NONE"}}}"#,
        640,
        360,
    )
    .expect_err("CLOSEOPEN with NONE has nothing to reveal");
    assert!(matches!(e, Error::Invalid(_)), "got {e:?}");

    assert!(matches!(
        render_to_string(r#"{"backgrond":{}}"#, 640, 360).unwrap_err(),
        Error::Schema(_)
    ));
}

#[test]
fn load_returns_the_message_too_so_the_cli_can_pick_a_sink() {
    let (p, scene) = load(r#"{"seed":7,"output":{"stdout":{"resolution":"4k"}}}"#).unwrap();
    assert_eq!(scene.seed, 7);
    assert!(p.output.is_some(), "the sink must survive load()");
}

#[test]
fn render_to_string_rejects_invalid_dimensions_before_drawing() {
    for (w, h) in [(0, 360), (640, 0), (32769, 1080), (65, 1), (1, 65)] {
        assert!(
            matches!(render_to_string("{}", w, h), Err(Error::Invalid(_))),
            "{w}x{h}"
        );
    }
    assert!(render_to_string("{}", 640, 360).is_ok());
}

#[test]
#[should_panic(expected = "64:1")]
fn build_svg_rejects_excessive_aspect_ratios() {
    let (_, scene) = load("{}").unwrap();
    wallpaper_studio_svg::svg::build_svg(65, 1, &scene);
}
