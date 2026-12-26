use serde_json::json;
use wallpaper_studio_svg::mood::{MOODS, Mood};
use wallpaper_studio_svg::params::{
    Glyph, Ground, parse, resolve, trihex, valid_configs, validate,
};
use wallpaper_studio_svg::svg::build_svg;
use wallpaper_studio_svg::{load, render_to_string};

#[test]
fn every_valid_config_dispatches_correctly() {
    let mut n = 0;
    for cfg in valid_configs(1) {
        let text = serde_json::to_string(&cfg).unwrap();
        let p = parse(&text).unwrap_or_else(|e| panic!("{text}: {e}"));
        validate(&p).unwrap_or_else(|e| panic!("{text}: {e}"));
        let scene = resolve(&p);
        let svg = build_svg(640, 360, &scene);

        assert!(svg.starts_with("<svg") && svg.contains("prefers-reduced-motion"));
        // read off the config itself through the catalogue, so the typed `uses` and the stringly
        // `MOODS` cannot drift: each branch the config takes must be offered in the moods it uses
        let taken: Vec<&[Mood]> = ["background", "icon", "overlay"]
            .iter()
            .flat_map(|axis| {
                let branches = cfg[axis].as_object().into_iter().flat_map(|o| o.keys());
                branches.map(move |b| format!("{axis}.{b}"))
            })
            .map(|key| {
                let entry = MOODS.iter().find(|(k, _)| *k == key);
                entry.unwrap_or_else(|| panic!("{key} has no mood")).1
            })
            .collect();
        for mood in Mood::ALL {
            assert_eq!(
                scene.uses(mood),
                taken.iter().any(|moods| moods.contains(&mood)),
                "{mood:?}: {text}"
            );
        }
        let ship = scene.glyph == Glyph::Ship;
        // zine hatching draws lines clipped to their faces, so these two only tell on a blueprint page
        if !scene.uses(Mood::Zine) {
            assert_eq!(
                svg.contains("<line x1="),
                ship,
                "icon dispatch is wrong: {text}"
            );
            assert_eq!(
                svg.contains("<clipPath"),
                matches!(
                    scene.ground,
                    Ground::Trihex {
                        image: trihex::Image::Starfield,
                        ..
                    }
                ),
                "bg-image dispatch is wrong: {text}"
            );
        }
        assert_eq!(
            svg.contains("url(#shp"),
            ship,
            "ship facets leaked across icons: {text}"
        );
        assert_eq!(
            svg.contains(r#"class="blind""#),
            matches!(
                scene.ground,
                Ground::Trihex {
                    motion: trihex::Motion::Closeopen,
                    ..
                }
            ),
            "blinds must exist exactly when closeopen has windows to cover: {text}"
        );
        assert_eq!(
            svg.contains(r#"class="rain""#),
            scene.overlay.is_some(),
            "overlay dispatch is wrong: {text}"
        );
        assert_eq!(
            svg.contains("@keyframes zrot"),
            scene.uses(Mood::Zine),
            "zine CSS must appear exactly when a zine item does: {text}"
        );
        assert_eq!(
            svg.contains("url(#ink)"),
            matches!(scene.glyph, Glyph::Hexatri { .. } | Glyph::Ship),
            "only blueprint glyphs take the drop shadow: {text}"
        );
        assert!(
            !svg.contains("<filter") || scene.uses(Mood::Blueprint),
            "zine output must never carry a filter: {text}"
        );
        n += 1;
    }
    assert_eq!(n, 147);
}

#[test]
fn an_empty_config_renders_the_defaults() {
    let from_empty = build_svg(640, 360, &resolve(&parse("{}").unwrap()));
    let spelled_out = build_svg(
        640,
        360,
        &resolve(
            &parse(
                r#"{"seed":0,"background":{"trihex":{"motion":"STATIC","image":"NONE"}},"icon":{"hexatri":{"motion":"ROTATE"}}}"#,
            )
            .unwrap(),
        ),
    );
    assert_eq!(from_empty, spelled_out);
}

#[test]
fn an_inert_zine_block_changes_nothing() {
    let render = |cfg: &serde_json::Value| {
        let (_, scene) = load(&cfg.to_string()).unwrap_or_else(|e| panic!("{cfg}: {e}"));
        (scene.uses(Mood::Zine), build_svg(640, 360, &scene))
    };
    let mut n = 0;
    for mut cfg in valid_configs(0) {
        let (zine, plain) = render(&cfg);
        if zine {
            continue;
        }
        cfg["zine"] = json!({"spot": "#22c8e5"});
        assert_eq!(render(&cfg).1, plain, "the zine block moved {cfg}");
        n += 1;
    }
    assert!(n > 0, "no blueprint-only config to try");
}

fn summit_rider(rider: serde_json::Value) -> String {
    let cfg = json!({"background": {"summit": {}}, "icon": {"punk": {"rider": rider}}});
    render_to_string(&cfg.to_string(), 640, 360).unwrap_or_else(|e| panic!("{cfg}: {e}"))
}

#[test]
fn counter_clockwise_without_spin_changes_nothing() {
    assert_eq!(
        summit_rider(json!({"spin_rpm": 0})),
        summit_rider(json!({"spin_rpm": 0, "counter_clockwise": true}))
    );
}

#[test]
fn bpm_without_any_head_animation_changes_nothing() {
    assert_eq!(summit_rider(json!({})), summit_rider(json!({"bpm": 150})));
}

#[test]
fn a_typed_spot_reaches_the_svg_normalised() {
    let svg = render_to_string(
        r##"{"background":{"summit":{}},"zine":{"spot":" #22C8E5 "}}"##,
        640,
        360,
    )
    .unwrap();
    assert!(svg.contains("#22c8e5") && !svg.contains("22C8E5"));
}
