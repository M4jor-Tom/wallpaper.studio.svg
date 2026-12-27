//! Animated SVG background builder, in two moods: the trihexagonal blueprint and the zine print.

pub mod blueprint;
pub mod color;
pub mod geom;
pub mod mood;
pub mod params;
pub mod rng;
pub mod svg;
pub mod zine;

use std::fmt;
use std::io::{self, Write};

#[derive(Debug)]
pub enum Error {
    Io(std::io::Error),
    Schema(serde_json::Error),
    Invalid(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Io(e) => write!(f, "{e}"),
            Error::Schema(e) => write!(f, "{e}"),
            Error::Invalid(m) => write!(f, "{m}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Error::Io(e)
    }
}

impl From<serde_json::Error> for Error {
    fn from(e: serde_json::Error) -> Self {
        Error::Schema(e)
    }
}

pub fn load(json: &str) -> Result<(params::Parameters, params::Scene), Error> {
    let p = params::parse(json)?;
    params::validate(&p)?;
    let scene = params::resolve(&p);
    Ok((p, scene))
}

/// Accepts the same dimensions as `params::parse_res`.
pub fn render_to_string(json: &str, w: u32, h: u32) -> Result<String, Error> {
    params::validate_size(w, h)?;
    let (_, scene) = load(json)?;
    Ok(svg::build_svg(w, h, &scene))
}

fn render(p: &params::Parameters, scene: &params::Scene) -> Result<(), Error> {
    let at = |path: &str, e: io::Error| Error::Io(io::Error::new(e.kind(), format!("{path}: {e}")));
    let stdout = |s: &str| {
        let mut out = io::stdout().lock();
        out.write_all(s.as_bytes())
            .and_then(|_| out.flush())
            .map_err(|e| at("stdout", e))
    };
    let file = |path: &str, w, h| {
        std::fs::write(path, svg::build_svg(w, h, scene)).map_err(|e| at(path, e))?;
        stdout(&format!("{path}\n"))
    };
    let (dir, resolutions): (&str, &[String]) =
        match p.output.as_ref().and_then(|o| o.sink.as_ref()) {
            Some(params::output::Sink::Stdout(s)) => {
                let (w, h) = params::parse_res(&s.resolution)?;
                return stdout(&svg::build_svg(w, h, scene));
            }
            Some(params::output::Sink::File(f)) => {
                let (w, h) = params::parse_res(&f.resolution)?;
                return file(&f.path, w, h);
            }
            Some(params::output::Sink::Directory(d)) => (&d.path, &d.resolutions),
            None => ("", &[]),
        };
    let dir = if dir.is_empty() { "out" } else { dir };
    std::fs::create_dir_all(dir).map_err(|e| at(dir, e))?;
    let default = [String::new()];
    let resolutions = if resolutions.is_empty() {
        &default
    } else {
        resolutions
    };
    for resolution in resolutions {
        let (w, h) = params::parse_res(resolution)?;
        let path = format!("{dir}/{}-{}-{w}x{h}.svg", scene.prefix(), scene.slug());
        file(&path, w, h)?;
    }
    Ok(())
}

pub fn run(args: &[String]) -> i32 {
    let (label, text) = match args {
        [] => ("(defaults)", Ok("{}".to_string())),
        [a] => (a.as_str(), std::fs::read_to_string(a).map_err(Error::Io)),
        _ => {
            eprintln!("usage: wallpaper-studio-svg [config.json]");
            return 2;
        }
    };
    let result = text
        .and_then(|t| load(&t))
        .map_err(|e| format!("{label}: {e}"))
        .and_then(|(p, scene)| render(&p, &scene).map_err(|e| e.to_string()));
    match result {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("{e}");
            2
        }
    }
}
