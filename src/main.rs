use std::process::ExitCode;

fn main() -> ExitCode {
    let Ok(args) = std::env::args_os()
        .skip(1)
        .map(|a| a.into_string())
        .collect::<Result<Vec<_>, _>>()
    else {
        eprintln!("config path must be valid UTF-8");
        return ExitCode::from(2);
    };
    ExitCode::from(wallpaper_studio_svg::run(&args) as u8)
}
