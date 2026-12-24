//! The presence colours: legible on every surface, and apart from each other, from the
//! reserved colours and under colour blindness. A colour that fails is changed, never waived.
#![allow(unused_must_use)]
use egui::{vec2, Color32};
use tokito_ui::studio::*;
use tokito_ui::{testing, Tokens};

// ---------------------------------------------------------------------------
// Colour maths, ported from the reference script (P3-T3.2-palette-check.py).

fn lin(c: u8) -> f64 {
    let c = f64::from(c) / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn unlin(v: f64) -> f64 {
    let v = v.clamp(0.0, 1.0);
    if v <= 0.003_130_8 {
        12.92 * v
    } else {
        1.055 * v.powf(1.0 / 2.4) - 0.055
    }
}

type Rgb = (u8, u8, u8);

fn rgb(c: Color32) -> Rgb {
    (c.r(), c.g(), c.b())
}

const PROT: [[f64; 3]; 3] = [
    [0.152286, 1.052583, -0.204868],
    [0.114503, 0.786281, 0.099216],
    [-0.003882, -0.048116, 1.051998],
];
const DEUT: [[f64; 3]; 3] = [
    [0.367322, 0.860646, -0.227968],
    [0.280085, 0.672501, 0.047413],
    [-0.011820, 0.042940, 0.968881],
];
const TRIT: [[f64; 3]; 3] = [
    [1.255528, -0.076749, -0.178779],
    [-0.078411, 0.930809, 0.147602],
    [0.004733, 0.691367, 0.303900],
];

/// Machado 2009 severity 1.0 on linear RGB, clamped, re-encoded and rounded.
fn simulate(c: Rgb, m: &[[f64; 3]; 3]) -> Rgb {
    let l = [lin(c.0), lin(c.1), lin(c.2)];
    let o = |i: usize| {
        let v: f64 = (0..3).map(|j| m[i][j] * l[j]).sum();
        (unlin(v) * 255.0).round() as u8
    };
    (o(0), o(1), o(2))
}

fn lab(c: Rgb) -> (f64, f64, f64) {
    let (r, g, b) = (lin(c.0), lin(c.1), lin(c.2));
    let x = (0.4124564 * r + 0.3575761 * g + 0.1804375 * b) / 0.95047;
    let y = 0.2126729 * r + 0.7151522 * g + 0.0721750 * b;
    let z = (0.0193339 * r + 0.1191920 * g + 0.9503041 * b) / 1.08883;
    let f = |t: f64| {
        if t > 216.0 / 24389.0 {
            t.cbrt()
        } else {
            (24389.0 / 27.0 * t + 16.0) / 116.0
        }
    };
    let (fx, fy, fz) = (f(x), f(y), f(z));
    (116.0 * fy - 16.0, 500.0 * (fx - fy), 200.0 * (fy - fz))
}

/// CIEDE2000 (Sharma, Wu, Dalal 2005) on two Lab colours.
fn de2000_lab(l1: (f64, f64, f64), l2: (f64, f64, f64)) -> f64 {
    let (la, a1, b1) = l1;
    let (lb, a2, b2) = l2;
    let c1 = a1.hypot(b1);
    let c2 = a2.hypot(b2);
    let cb = (c1 + c2) / 2.0;
    let g = 0.5 * (1.0 - (cb.powi(7) / (cb.powi(7) + 25f64.powi(7))).sqrt());
    let (a1p, a2p) = ((1.0 + g) * a1, (1.0 + g) * a2);
    let (c1p, c2p) = (a1p.hypot(b1), a2p.hypot(b2));
    let h1p = b1.atan2(a1p).to_degrees().rem_euclid(360.0);
    let h2p = b2.atan2(a2p).to_degrees().rem_euclid(360.0);
    let dlp = lb - la;
    let dcp = c2p - c1p;
    let dhp = if c1p * c2p == 0.0 {
        0.0
    } else if (h2p - h1p).abs() <= 180.0 {
        h2p - h1p
    } else if h2p - h1p > 180.0 {
        h2p - h1p - 360.0
    } else {
        h2p - h1p + 360.0
    };
    let dhh = 2.0 * (c1p * c2p).sqrt() * (dhp.to_radians() / 2.0).sin();
    let lbp = (la + lb) / 2.0;
    let cbp = (c1p + c2p) / 2.0;
    let hbp = if c1p * c2p == 0.0 {
        h1p + h2p
    } else if (h1p - h2p).abs() <= 180.0 {
        (h1p + h2p) / 2.0
    } else if h1p + h2p < 360.0 {
        (h1p + h2p + 360.0) / 2.0
    } else {
        (h1p + h2p - 360.0) / 2.0
    };
    let t = 1.0 - 0.17 * (hbp - 30.0).to_radians().cos()
        + 0.24 * (2.0 * hbp).to_radians().cos()
        + 0.32 * (3.0 * hbp + 6.0).to_radians().cos()
        - 0.20 * (4.0 * hbp - 63.0).to_radians().cos();
    let dth = 30.0 * (-((hbp - 275.0) / 25.0).powi(2)).exp();
    let rc = 2.0 * (cbp.powi(7) / (cbp.powi(7) + 25f64.powi(7))).sqrt();
    let sl = 1.0 + 0.015 * (lbp - 50.0).powi(2) / (20.0 + (lbp - 50.0).powi(2)).sqrt();
    let sc = 1.0 + 0.045 * cbp;
    let sh = 1.0 + 0.015 * cbp * t;
    let rt = -(2.0 * dth).to_radians().sin() * rc;
    ((dlp / sl).powi(2) + (dcp / sc).powi(2) + (dhh / sh).powi(2) + rt * (dcp / sc) * (dhh / sh))
        .sqrt()
}

fn de2000(a: Rgb, b: Rgb) -> f64 {
    de2000_lab(lab(a), lab(b))
}

const NAMES: [&str; 6] = ["sky", "rose", "mauve", "lime", "cyan", "peach"];

#[test]
fn presence_colours_are_legible_and_stay_apart_for_colour_blind_people() {
    // The implementation first agrees with the Sharma reference pairs.
    for (a, b, want) in [
        ((50.0, 2.6772, -79.7751), (50.0, 0.0, -82.7485), 2.0425),
        ((50.0, 2.8361, -74.0200), (50.0, 0.0, -82.7485), 3.4412),
        (
            (60.2574, -34.0099, 36.2677),
            (60.4626, -34.1751, 39.4387),
            1.2644,
        ),
    ] {
        let got = de2000_lab(a, b);
        assert!(
            (got - want).abs() < 1e-4,
            "Sharma pair: got {got}, want {want}"
        );
    }

    testing::steps(|case| {
        // `steps` runs the dark and light presets; the high-contrast presets follow.
        let presets = [
            ("case", case.tokens),
            ("high_contrast_dark", Tokens::high_contrast_dark()),
            ("high_contrast_light", Tokens::high_contrast_light()),
        ];
        for (preset, t) in presets {
            let theme = if preset == "case" {
                if t.colors.dark {
                    "dark"
                } else {
                    "light"
                }
            } else {
                preset
            };
            let p = t.studio.presence;
            let mut people: Vec<(&str, Color32)> = NAMES.into_iter().zip(p.slots).collect();
            let slots = people.clone();
            people.push(("ai", p.ai));

            // 1. every slot and the AI colour reads on every surface (3:1).
            for (n, c) in &people {
                for (sn, s) in [
                    ("canvas_bg", t.studio.schematic.canvas_bg),
                    ("background", t.colors.background),
                    ("popover", t.colors.popover),
                    ("card", t.colors.card),
                ] {
                    let r = testing::contrast(*c, s);
                    assert!(
                        r >= 3.0,
                        "{theme}: {n} {c:?} on {sn} {s:?} is {r:.2}:1, want >= 3"
                    );
                }
            }
            // 2. the ink on every fill reads (4.5:1).
            for (n, c) in &people {
                let ink = presence_ink(&t, *c);
                let r = testing::contrast(ink, *c);
                assert!(
                    r >= 4.5,
                    "{theme}: ink {ink:?} on {n} {c:?} is {r:.2}:1, want >= 4.5"
                );
            }
            // 3 and 4. the slots stay apart, also under each colour blindness.
            for (i, (na, a)) in slots.iter().enumerate() {
                for (nb, b) in &slots[i + 1..] {
                    let d = de2000(rgb(*a), rgb(*b));
                    assert!(d >= 20.0, "{theme}: {na}/{nb} are {d:.1} apart, want >= 20");
                    for (sim, m) in [
                        ("protanopia", &PROT),
                        ("deuteranopia", &DEUT),
                        ("tritanopia", &TRIT),
                    ] {
                        let d = de2000(simulate(rgb(*a), m), simulate(rgb(*b), m));
                        assert!(
                            d >= 10.0,
                            "{theme}: {na}/{nb} are {d:.1} apart under {sim}, want >= 10"
                        );
                    }
                }
            }
            // 5. the slots keep clear of the reserved colours.
            for (n, c) in &slots {
                for (rn, r) in [
                    ("sym_sel_ring", t.studio.schematic.sym_sel_ring),
                    ("primary", t.colors.primary),
                    ("violet", t.colors.violet),
                    ("warning", t.colors.warning),
                    ("destructive", t.colors.destructive),
                    ("success", t.colors.success),
                ] {
                    let d = de2000(rgb(*c), rgb(r));
                    assert!(
                        d >= 15.0,
                        "{theme}: {n} {c:?} is {d:.1} from {rn} {r:?}, want >= 15"
                    );
                }
            }
            // 6. the AI colour is the violet, so a canvas never hard-codes it.
            assert_eq!(
                p.ai, t.colors.violet,
                "{theme}: presence.ai is colors.violet"
            );
        }

        let p = case.tokens.studio.presence;
        let canvas = case.tokens.studio.schematic.canvas_bg;
        case.render("studio/presence-palette", [420.0, 120.0], |ui, t| {
            let (rect, _) = ui.allocate_exact_size(vec2(400.0, 100.0), egui::Sense::hover());
            ui.painter().rect_filled(rect, 0.0, canvas);
            let mut x = rect.left() + 8.0;
            let mut y = rect.top() + 8.0;
            for (i, (name, fill)) in NAMES
                .into_iter()
                .zip(p.slots)
                .chain([("Tokito AI", p.ai)])
                .enumerate()
            {
                if i == 4 {
                    x = rect.left() + 8.0;
                    y += 34.0;
                }
                let g = ui.painter().layout_no_wrap(
                    name.to_owned(),
                    egui::FontId::proportional(13.0),
                    presence_ink(t, fill),
                );
                let tag = egui::Rect::from_min_size(egui::pos2(x, y), g.size() + vec2(12.0, 6.0));
                ui.painter().rect_filled(tag, 4.0, fill);
                ui.painter()
                    .galley(tag.min + vec2(6.0, 3.0), g, presence_ink(t, fill));
                x = tag.right() + 8.0;
            }
        });
    });
}
