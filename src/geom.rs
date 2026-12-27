use std::f64::consts::PI;

/// A literal because `f64::sqrt` is not const; pinned by a test.
pub const SQRT3: f64 = 1.732_050_807_568_877_2;

/// Neighbour (dr, dc) per edge k (edge normal at 60*k deg), by row parity.
pub const NB: [[(i32, i32); 6]; 2] = [
    [(0, 1), (1, 0), (1, -1), (0, -1), (-1, -1), (-1, 0)],
    [(0, 1), (1, 1), (1, 0), (0, -1), (-1, 0), (-1, 1)],
];

/// Two decimals, trailing zeros stripped, never "-0" -- Python's `int(round(x, 2))`.
pub fn fmt(x: f64) -> String {
    let s = format!("{x:.2}");
    let t = s.trim_end_matches('0').trim_end_matches('.');
    if t == "-0" {
        "0".to_string()
    } else {
        t.to_string()
    }
}

pub fn pts(points: &[(f64, f64)]) -> String {
    points
        .iter()
        .map(|(x, y)| format!("{},{}", fmt(*x), fmt(*y)))
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn regular_poly(cx: f64, cy: f64, r: f64, n: usize, rot: f64) -> Vec<(f64, f64)> {
    (0..n)
        .map(|i| {
            let a = rot + 2.0 * PI * i as f64 / n as f64;
            (cx + r * a.cos(), cy + r * a.sin())
        })
        .collect()
}

pub struct Lattice {
    pub u: f64,
    pub s: f64,
    pub clear_r: f64,
    pub hexes: Vec<(i32, i32)>,
    pub cx0: f64,
    pub cy0: f64,
    d: f64,
    rowh: f64,
}

impl Lattice {
    /// # Panics
    /// If the dimensions exceed the limits accepted by `params::parse_res`.
    pub fn new(w: u32, h: u32) -> Self {
        crate::params::validate_size(w, h).expect("invalid lattice size");
        let (wf, hf) = (w as f64, h as f64);
        let u = wf.min(hf);
        let s = u / 9.0;
        let d = 2.0 * s;
        let rowh = d * SQRT3 / 2.0;
        let rows = (hf / rowh) as i32 + 2;
        let cols = (wf / d) as i32 + 2;
        let hexes = (-1..rows)
            .flat_map(|r| (-1..cols).map(move |c| (r, c)))
            .collect();
        Self {
            u,
            s,
            clear_r: u * 0.28,
            hexes,
            cx0: wf / 2.0,
            cy0: hf / 2.0,
            d,
            rowh,
        }
    }

    /// `rem_euclid`, not `%`: rows start at -1.
    pub fn center(&self, r: i32, c: i32) -> (f64, f64) {
        (
            c as f64 * self.d + r.rem_euclid(2) as f64 * self.d / 2.0,
            r as f64 * self.rowh,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fmt_matches_python() {
        for (x, want) in [
            (1920.0, "1920"),
            (0.0, "0"),
            (-0.0, "0"),
            (-0.001, "0"),
            (0.1, "0.1"),
            (2.5, "2.5"),
            (-1.5, "-1.5"),
            (0.125, "0.12"),
            (0.375, "0.38"),
            (768.0, "768"),
            (1.0 / 3.0, "0.33"),
        ] {
            assert_eq!(fmt(x), want, "fmt({x})");
        }
    }

    #[test]
    fn sqrt3_is_the_same_double_python_computes() {
        assert_eq!(SQRT3, 3f64.sqrt());
    }

    #[test]
    fn odd_row_offset_survives_negative_rows() {
        let lat = Lattice::new(1920, 1080);
        let (x_neg, _) = lat.center(-1, 0);
        let (x_pos, _) = lat.center(1, 0);
        assert_eq!(x_neg, x_pos);
        assert!(x_neg > 0.0, "an odd row is offset by half a cell");
    }
}
