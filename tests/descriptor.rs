use wallpaper_studio_svg::params::DESCRIPTOR;

#[test]
fn the_descriptor_carries_the_whole_schema() {
    assert!(!DESCRIPTOR.is_empty(), "build.rs must embed descriptor.bin");

    let s = String::from_utf8_lossy(DESCRIPTOR);
    for name in [
        "wallpaper.studio.svg",
        "Parameters",
        "Output",
        "Background",
        "Trihex",
        "Icon",
        "Hexatri",
        "Ship",
        "Overlay",
        "Matrix",
        "CLOSEOPEN",
        "STARFIELD",
        "ROTATE",
    ] {
        assert!(s.contains(name), "descriptor does not mention {name}");
    }
}
