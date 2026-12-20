//! The tokito mark: path data, a minimal SVG path parser, flattening,
//! bounding boxes and point-in-polygon (non-zero winding, like the canvas
//! `isPointInPath` default).

pub type V2 = [f64; 2];

pub const LEFT_D: &str = "M26.36.92C11.072.92.88 13.268.88 31.3v127.4c0 18.032 12.544 30.38 30.772 30.38H39.1c19.992 0 35.868-16.072 35.868-36.848 0-9.212-4.704-16.856-12.936-21.756-11.76-7.056-17.836-17.64-17.836-29.988 0-15.876 10.388-28.616 25.872-34.496 4.704-1.764 6.272-7.056 3.528-11.172L50.664 17.776C45.568 7.388 38.512.92 26.36.92Z";
pub const RIGHT_D: &str = "M151.8.92c15.092 0 25.48 12.348 25.48 30.38v127.4c0 18.032-12.544 30.38-30.772 30.38h-6.86c-21.168 0-37.24-16.66-37.24-37.632 0-4.508 2.352-7.84 6.468-9.604 15.68-6.664 25.676-22.344 25.676-41.356 0-18.62-9.996-33.32-24.892-40.376-4.508-2.156-5.684-7.448-2.94-11.368l21.952-32.732C133.964 6.604 141.608.92 151.8.92Z";

pub struct Dot {
    pub cx: f64,
    pub cy: f64,
    pub r: f64,
}
pub const DOT: Dot = Dot {
    cx: 89.08,
    cy: 100.88,
    r: 25.872,
};

/// Light tint the layer styles mix towards.
pub const LIGHT: [f64; 3] = [0xDD as f64, 0xE6 as f64, 0xFF as f64];

/// Flattening tolerance used for point-in-polygon tests, in mark units.
pub const FLATTEN_TOL: f64 = 0.001;
/// Finer tolerance for polygons that get drawn or rasterised.
pub const FLATTEN_TOL_DRAW: f64 = 0.02;

#[derive(Clone, Copy, Debug)]
pub enum Seg {
    Line(V2, V2),
    Cubic([V2; 4]),
}

struct Scanner<'a> {
    b: &'a [u8],
    i: usize,
}

impl Scanner<'_> {
    fn skip_sep(&mut self) {
        while self.i < self.b.len() && (self.b[self.i] == b' ' || self.b[self.i] == b',') {
            self.i += 1;
        }
    }
    fn peek_cmd(&mut self) -> Option<u8> {
        self.skip_sep();
        let c = *self.b.get(self.i)?;
        if c.is_ascii_alphabetic() {
            Some(c)
        } else {
            None
        }
    }
    fn at_number(&mut self) -> bool {
        self.skip_sep();
        match self.b.get(self.i) {
            Some(c) => c.is_ascii_digit() || *c == b'-' || *c == b'+' || *c == b'.',
            None => false,
        }
    }
    /// Compact SVG numbers: `.88`, `-17.64`, `1.764-7.056`, `.92.88`.
    fn number(&mut self) -> f64 {
        self.skip_sep();
        let s = self.i;
        if matches!(self.b[self.i], b'-' | b'+') {
            self.i += 1;
        }
        while self.i < self.b.len() && self.b[self.i].is_ascii_digit() {
            self.i += 1;
        }
        if self.i < self.b.len() && self.b[self.i] == b'.' {
            self.i += 1;
            while self.i < self.b.len() && self.b[self.i].is_ascii_digit() {
                self.i += 1;
            }
        }
        std::str::from_utf8(&self.b[s..self.i])
            .unwrap()
            .parse()
            .expect("svg number")
    }
}

/// Parses M m L l H h V v C c S s Z z (with implicit repeats). Returns the
/// subpaths, each a list of segments; closed subpaths end with a line back
/// to the start.
pub fn parse_path(d: &str) -> Vec<Vec<Seg>> {
    let mut sc = Scanner {
        b: d.as_bytes(),
        i: 0,
    };
    let mut out: Vec<Vec<Seg>> = Vec::new();
    let (mut cur, mut start): (V2, V2) = ([0.0; 2], [0.0; 2]);
    let mut last_c2: Option<V2> = None;
    let mut cmd = b'M';
    loop {
        if let Some(c) = sc.peek_cmd() {
            cmd = c;
            sc.i += 1;
        } else if !sc.at_number() {
            break;
        }
        let rel = cmd.is_ascii_lowercase();
        let (ox, oy) = if rel { (cur[0], cur[1]) } else { (0.0, 0.0) };
        let mut c2_next = None;
        match cmd.to_ascii_uppercase() {
            b'M' => {
                let p = [ox + sc.number(), oy + sc.number()];
                out.push(Vec::new());
                cur = p;
                start = p;
                cmd = if rel { b'l' } else { b'L' };
            }
            b'L' => {
                let p = [ox + sc.number(), oy + sc.number()];
                out.last_mut().unwrap().push(Seg::Line(cur, p));
                cur = p;
            }
            b'H' => {
                let p = [ox + sc.number(), cur[1]];
                out.last_mut().unwrap().push(Seg::Line(cur, p));
                cur = p;
            }
            b'V' => {
                let p = [cur[0], oy + sc.number()];
                out.last_mut().unwrap().push(Seg::Line(cur, p));
                cur = p;
            }
            b'C' => {
                let a = [ox + sc.number(), oy + sc.number()];
                let b = [ox + sc.number(), oy + sc.number()];
                let p = [ox + sc.number(), oy + sc.number()];
                out.last_mut().unwrap().push(Seg::Cubic([cur, a, b, p]));
                cur = p;
                c2_next = Some(b);
            }
            b'S' => {
                let a = match last_c2 {
                    Some(c) => [2.0 * cur[0] - c[0], 2.0 * cur[1] - c[1]],
                    None => cur,
                };
                let b = [ox + sc.number(), oy + sc.number()];
                let p = [ox + sc.number(), oy + sc.number()];
                out.last_mut().unwrap().push(Seg::Cubic([cur, a, b, p]));
                cur = p;
                c2_next = Some(b);
            }
            b'Z' => {
                if cur != start {
                    out.last_mut().unwrap().push(Seg::Line(cur, start));
                }
                cur = start;
            }
            other => panic!("unsupported svg command {}", other as char),
        }
        last_c2 = c2_next;
    }
    out
}

fn flatten_cubic(p: &[V2; 4], tol: f64, out: &mut Vec<V2>) {
    let d = |a: V2, b: V2, c: V2| {
        let (x, y) = (a[0] - 2.0 * b[0] + c[0], a[1] - 2.0 * b[1] + c[1]);
        (x * x + y * y).sqrt()
    };
    let m = d(p[0], p[1], p[2]).max(d(p[1], p[2], p[3]));
    let n = ((0.75 * m / tol).sqrt().ceil() as usize).max(1);
    for i in 1..=n {
        let t = i as f64 / n as f64;
        out.push(cubic_at(p, t));
    }
}

fn cubic_at(p: &[V2; 4], t: f64) -> V2 {
    let u = 1.0 - t;
    let (a, b, c, d) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
    [
        a * p[0][0] + b * p[1][0] + c * p[2][0] + d * p[3][0],
        a * p[0][1] + b * p[1][1] + c * p[2][1] + d * p[3][1],
    ]
}

/// Flattens one subpath into a closed polygon (no repeated end point).
pub fn flatten(sub: &[Seg], tol: f64) -> Vec<V2> {
    let mut out = Vec::new();
    for (i, s) in sub.iter().enumerate() {
        match s {
            Seg::Line(a, b) => {
                if i == 0 {
                    out.push(*a);
                }
                out.push(*b);
            }
            Seg::Cubic(p) => {
                if i == 0 {
                    out.push(p[0]);
                }
                flatten_cubic(p, tol, &mut out);
            }
        }
    }
    if out.len() > 1 && out[0] == out[out.len() - 1] {
        out.pop();
    }
    out
}

/// Exact bounding box `[x0, y0, x1, y1]` (cubic extrema included).
pub fn bbox(subs: &[Vec<Seg>]) -> [f64; 4] {
    let mut b = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
    let mut add = |p: V2| {
        b[0] = b[0].min(p[0]);
        b[1] = b[1].min(p[1]);
        b[2] = b[2].max(p[0]);
        b[3] = b[3].max(p[1]);
    };
    for s in subs.iter().flatten() {
        match s {
            Seg::Line(a, c) => {
                add(*a);
                add(*c);
            }
            Seg::Cubic(p) => {
                add(p[0]);
                add(p[3]);
                for k in 0..2 {
                    // derivative: a t^2 + b t + c
                    let (p0, p1, p2, p3) = (p[0][k], p[1][k], p[2][k], p[3][k]);
                    let a = -p0 + 3.0 * p1 - 3.0 * p2 + p3;
                    let bq = 2.0 * (p0 - 2.0 * p1 + p2);
                    let c = p1 - p0;
                    let mut ts = Vec::new();
                    if a.abs() < 1e-12 {
                        if bq.abs() > 1e-12 {
                            ts.push(-c / bq);
                        }
                    } else {
                        let disc = bq * bq - 4.0 * a * c;
                        if disc >= 0.0 {
                            let sq = disc.sqrt();
                            ts.push((-bq + sq) / (2.0 * a));
                            ts.push((-bq - sq) / (2.0 * a));
                        }
                    }
                    for t in ts {
                        if t > 0.0 && t < 1.0 {
                            add(cubic_at(p, t));
                        }
                    }
                }
            }
        }
    }
    b
}

/// Point in polygon, non-zero winding rule.
pub fn point_in_poly(poly: &[V2], x: f64, y: f64) -> bool {
    let mut wn = 0i32;
    let n = poly.len();
    for i in 0..n {
        let (a, b) = (poly[i], poly[(i + 1) % n]);
        let side = (b[0] - a[0]) * (y - a[1]) - (x - a[0]) * (b[1] - a[1]);
        if a[1] <= y {
            if b[1] > y && side > 0.0 {
                wn += 1;
            }
        } else if b[1] <= y && side < 0.0 {
            wn -= 1;
        }
    }
    wn != 0
}

/// One piece of the mark.
#[allow(dead_code)] // kept for parity with the prototype
pub struct PartGeom {
    pub name: &'static str,
    /// Flattened at [`FLATTEN_TOL`]; used for point-in-polygon.
    pub poly: Vec<V2>,
    /// Flattened at [`FLATTEN_TOL_DRAW`]; used for outlines and fills.
    pub fine: Vec<V2>,
    /// `[x0, y0, x1, y1]`
    pub bbox: [f64; 4],
    pub c0: [f64; 3],
    pub c1: [f64; 3],
    pub dark: [f64; 3],
    pub cx: f64,
    pub cy: f64,
}

fn circle(n: usize) -> Vec<V2> {
    (0..n)
        .map(|i| {
            let a = i as f64 / n as f64 * std::f64::consts::TAU;
            [DOT.cx + a.cos() * DOT.r, DOT.cy + a.sin() * DOT.r]
        })
        .collect()
}

fn from_path(name: &'static str, d: &str, c0: [f64; 3], c1: [f64; 3], dark: [f64; 3]) -> PartGeom {
    let subs = parse_path(d);
    let bbox = bbox(&subs);
    PartGeom {
        name,
        poly: flatten(&subs[0], FLATTEN_TOL),
        fine: flatten(&subs[0], FLATTEN_TOL_DRAW),
        bbox,
        c0,
        c1,
        dark,
        cx: (bbox[0] + bbox[2]) / 2.0,
        cy: (bbox[1] + bbox[3]) / 2.0,
    }
}

/// The three parts in prototype order: left, right, dot.
pub fn parts() -> [PartGeom; 3] {
    let left = from_path(
        "left",
        LEFT_D,
        [8.0, 201.0, 170.0],
        [24.0, 185.0, 149.0],
        [24.0, 185.0, 149.0],
    );
    let right = from_path(
        "right",
        RIGHT_D,
        [110.0, 103.0, 255.0],
        [52.0, 64.0, 228.0],
        [52.0, 64.0, 228.0],
    );
    let bbox = [
        DOT.cx - DOT.r,
        DOT.cy - DOT.r,
        DOT.cx + DOT.r,
        DOT.cy + DOT.r,
    ];
    let dot = PartGeom {
        name: "dot",
        poly: circle(96),
        fine: circle(192),
        bbox,
        c0: [110.0, 103.0, 255.0],
        c1: [78.0, 86.0, 237.0],
        dark: [78.0, 86.0, 237.0],
        cx: DOT.cx,
        cy: DOT.cy,
    };
    [left, right, dot]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `svgInfo(d).bbox` from the prototype (browser getBBox).
    const LEFT_BBOX: [f64; 4] = [
        0.8799999952316284,
        0.9200000166893005,
        74.9680050611496,
        189.08000367879868,
    ];
    const RIGHT_BBOX: [f64; 4] = [
        102.40798950195312,
        0.9200000166893005,
        177.27999877929688,
        189.08000367879868,
    ];

    #[test]
    fn bboxes_match_prototype() {
        let p = parts();
        for (got, want) in [(p[0].bbox, LEFT_BBOX), (p[1].bbox, RIGHT_BBOX)] {
            for k in 0..4 {
                assert!((got[k] - want[k]).abs() < 0.05, "{got:?} vs {want:?}");
            }
        }
    }

    #[test]
    fn point_in_polygon() {
        let p = parts();
        for part in &p[..2] {
            assert!(!point_in_poly(&part.poly, DOT.cx, DOT.cy));
        }
        assert!(point_in_poly(&p[0].poly, 20.0, 100.0));
        assert!(!point_in_poly(&p[1].poly, 20.0, 100.0));
    }
}
