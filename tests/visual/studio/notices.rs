use egui::Color32;
use egui_kittest::{kittest::Queryable, Harness};
use tokito_ui::components::ScrollAreaExt as _;
use tokito_ui::testing::inspect::*;
use tokito_ui::testing::painted_text;
use tokito_ui::{testing, Tokens};
#[test]
fn each_notice_is_its_vendored_upstream_file_byte_for_byte() {
    testing::steps(|case| {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/licenses/");
        let files = [
            ("Phosphor Icons", "phosphor-icons.LICENSE"),
            ("egui-phosphor", "egui-phosphor.LICENSE-MIT"),
            ("GitHub mark (Octicons)", "octicons.LICENSE"),
        ];
        for (name, file) in files {
            let notice = tokito_ui::studio::THIRD_PARTY_NOTICES
                .iter()
                .find(|n| n.name == name)
                .unwrap_or_else(|| panic!("{name} is not listed"));
            let on_disk = std::fs::read_to_string(format!("{dir}{file}")).unwrap();
            assert_eq!(notice.text, on_disk, "{name} differs from {file}");
            for needle in [
                "MIT License",
                "Copyright (c) ",
                "Permission is hereby granted",
                "WITHOUT WARRANTY OF ANY KIND",
                "OUT OF OR IN CONNECTION WITH THE SOFTWARE",
            ] {
                assert!(notice.text.contains(needle), "{name}: {needle:?} missing");
            }
        }
        let phosphor = &tokito_ui::studio::THIRD_PARTY_NOTICES[0];
        assert!(phosphor
            .text
            .starts_with("MIT License\n\nCopyright (c) 2020 Phosphor Icons"));
        assert!(tokito_ui::studio::THIRD_PARTY_NOTICES
            .iter()
            .all(|n| !n.summary.is_empty() && !n.text.is_empty()));
        case.render(
            "studio/each_notice_is_its_vendored_upstream_file_byte_for_byte",
            [600.0, 360.0],
            |ui, t| {
                tokito_ui::studio::notices_view(ui, t, tokito_ui::studio::THIRD_PARTY_NOTICES);
            },
        );
    });
}

/// SHA-256 of `data`, as lower-case hex (to pin vendored files).
fn sha256_hex(data: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&((data.len() as u64) * 8).to_be_bytes());
    for chunk in msg.chunks(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[4 * i],
                chunk[4 * i + 1],
                chunk[4 * i + 2],
                chunk[4 * i + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let mut v = h;
        for i in 0..64 {
            let s1 = v[4].rotate_right(6) ^ v[4].rotate_right(11) ^ v[4].rotate_right(25);
            let ch = (v[4] & v[5]) ^ (!v[4] & v[6]);
            let t1 = v[7]
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = v[0].rotate_right(2) ^ v[0].rotate_right(13) ^ v[0].rotate_right(22);
            let maj = (v[0] & v[1]) ^ (v[0] & v[2]) ^ (v[1] & v[2]);
            let t2 = s0.wrapping_add(maj);
            v = [
                t1.wrapping_add(t2),
                v[0],
                v[1],
                v[2],
                v[3].wrapping_add(t1),
                v[4],
                v[5],
                v[6],
            ];
        }
        for i in 0..8 {
            h[i] = h[i].wrapping_add(v[i]);
        }
    }
    h.iter().map(|x| format!("{x:08x}")).collect()
}

/// The vendored licence files are the upstream bytes: SHA-256 taken from the
/// upstream files (Phosphor and Octicons fetched from their repositories,
/// egui-phosphor's from its crate), so any edit, even a same-length one in the
/// middle of a sentence, fails. What the page shows is those bytes too.
#[test]
fn the_vendored_licences_are_pinned_to_the_upstream_sha256() {
    testing::steps(|case| {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/licenses/");
        let pins: [(&str, usize, &str); 4] = [
            (
                "inter.OFL.txt",
                4380,
                "262481e844521b326f5ecd053e59b98c8b2da78c8ee1bdbb6e8174305e54935a",
            ),
            (
                "phosphor-icons.LICENSE",
                1071,
                "6918b72504641180600cbbd4a86b0dfa9dfccf788775694325b71b9a029f6eb4",
            ),
            (
                "egui-phosphor.LICENSE-MIT",
                1092,
                "84babc5467307b56318bc7941383643d206a9278c8624600abd80a76a8aa9337",
            ),
            (
                "octicons.LICENSE",
                1068,
                "da259c8bd0de62713ccdcf88910aebca810644f98c2c912bad814fc79ea778df",
            ),
        ];
        for (file, len, sha) in pins {
            let bytes = std::fs::read(format!("{dir}{file}")).unwrap();
            assert_eq!(bytes.len(), len, "{file}: length");
            assert_eq!(
                sha256_hex(&bytes),
                sha,
                "{file}: bytes differ from upstream"
            );
        }
        for n in tokito_ui::studio::THIRD_PARTY_NOTICES.iter().take(4) {
            let h = sha256_hex(n.text.as_bytes());
            assert!(
                pins.iter().any(|(_, _, sha)| *sha == h),
                "{} is not a pinned file",
                n.name
            );
        }
        case.render(
            "studio/the_vendored_licences_are_pinned_to_the_upstream_sha256",
            [600.0, 360.0],
            |ui, t| {
                tokito_ui::studio::notices_view(ui, t, tokito_ui::studio::THIRD_PARTY_NOTICES);
            },
        );
    });
}

fn many_notices(n: usize) -> &'static [tokito_ui::studio::notices::Notice<'static>] {
    let text: &'static str = Box::leak("licence text line\n".repeat(40).into_boxed_str());
    Box::leak(
        (0..n)
            .map(|i| {
                tokito_ui::studio::notices::Notice::new(
                    Box::leak(format!("crate {i}").into_boxed_str()),
                    Box::leak(
                        format!("MIT · Copyright (c) 2020 Holder {i}\nUsed by:\ncrate{i} 1.0 https://example.com/{i}")
                            .into_boxed_str(),
                    ),
                    text,
                )
            })
            .collect::<Vec<_>>()
            .into_boxed_slice(),
    )
}

/// A scroll area at `offset` over `notices`, 700 x 400.
fn notices_harness(
    palette: Tokens,
    notices: &'static [tokito_ui::studio::notices::Notice<'static>],
    offset: f32,
) -> Harness<'static> {
    let t = palette;

    let mut h = testing::builder(palette)
        .with_size(egui::vec2(700.0, 400.0))
        .build_ui(move |ui| {
            // an offset of 0 leaves the scroll area free, so a scroll the view
            // asks for (a row gaining focus) is not undone
            let mut area = egui::ScrollArea::vertical();
            if offset > 0.0 {
                area = area.vertical_scroll_offset(offset);
            }
            area.show_themed(ui, &t, |ui| {
                tokito_ui::studio::settings::notices_view(ui, &t, notices)
            });
        });
    for _ in 0..4 {
        h.step();
    }
    h
}

/// A page of hundreds of notices must lay out only the rows near the viewport:
/// at the top, and scrolled deep into the list, a frame lays out a handful.
#[test]
fn the_notices_view_lays_out_only_what_is_near_the_viewport() {
    testing::steps(|case| {
        let palette = case.tokens;
        let notices = many_notices(300);
        for offset in [0.0, 6_000.0] {
            let mut h = notices_harness(palette, notices, offset);
            let before = tokito_ui::studio::settings::notices_laid_out(&h.ctx);
            h.step();
            h.step();
            let per_frame = (tokito_ui::studio::settings::notices_laid_out(&h.ctx) - before) / 2;
            assert!(
                per_frame > 0 && per_frame <= 20,
                "offset {offset}: {per_frame} rows laid out per frame"
            );
            case.snapshot(&mut h, &format!("studio/notices-offset-{offset}"));
        }
    });
}

/// A row opens on click and shows its text, and closing hides it again.
#[test]
fn a_notice_row_expands_to_its_text() {
    testing::steps(|case| {
        let palette = case.tokens;
        let notices = many_notices(30);
        let mut h = notices_harness(palette, notices, 0.0);
        let shows_text = |h: &Harness<'_>| {
            painted_text(h)
                .iter()
                .any(|(t, _, _)| t.contains("licence text line"))
        };
        assert!(!shows_text(&h), "collapsed rows show no licence text");
        h.get_by_label("crate 2").click();
        h.step();
        h.step();
        assert!(shows_text(&h), "the expanded row shows its text");
        assert!(painted_text(&h)
            .iter()
            .any(|(t, _, _)| t.contains("https://example.com/2")));
        h.get_by_label("crate 2").click();
        h.step();
        h.step();
        assert!(!shows_text(&h));
        case.snapshot(&mut h, "studio/a_notice_row_expands_to_its_text");
    });
}

/// The filter keeps the rows whose name or summary contains it, any case.
#[test]
fn the_notices_filter_matches_names_and_summaries() {
    testing::steps(|case| {
        let notices = many_notices(300);
        let refs: Vec<&tokito_ui::studio::notices::Notice<'_>> = notices.iter().collect();
        assert_eq!(matching_notices(&refs, "").len(), 300);
        assert_eq!(
            matching_notices(&refs, "CRATE 17"),
            [vec![17], (170..180).collect()].concat()
        );
        assert_eq!(matching_notices(&refs, "holder 29").len(), 11);
        assert_eq!(matching_notices(&refs, "example.com/299"), vec![299]);
        assert!(matching_notices(&refs, "nonexistent").is_empty());
        case.render(
            "studio/the_notices_filter_matches_names_and_summaries",
            [600.0, 360.0],
            |ui, t| {
                tokito_ui::studio::notices_view(ui, t, tokito_ui::studio::THIRD_PARTY_NOTICES);
            },
        );
    });
}

/// Typing in the filter field narrows the rows on screen.
#[test]
fn typing_in_the_notices_filter_narrows_the_list() {
    testing::steps(|case| {
        let palette = case.tokens;
        let notices = many_notices(300);
        let mut h = notices_harness(palette, notices, 0.0);
        assert!(h.query_by_label("crate 0").is_some());
        let field = h.get_by_role(egui::accesskit::Role::SearchInput);
        field.click();
        field.type_text("crate 17");
        h.step();
        h.step();
        assert!(h.query_by_label("crate 17").is_some());
        assert!(h.query_by_label("crate 0").is_none());
        assert!(painted_text(&h)
            .iter()
            .any(|(t, _, _)| t.contains("1 of 300")));
        case.snapshot(
            &mut h,
            "studio/typing_in_the_notices_filter_narrows_the_list",
        );
    });
}

/// A scroll area over `notices` whose offset the test can change.
fn scrollable_notices(
    palette: Tokens,
    notices: &'static [tokito_ui::studio::notices::Notice<'static>],
    offset: std::rc::Rc<std::cell::Cell<f32>>,
) -> Harness<'static> {
    let t = palette;

    let mut h = testing::builder(palette)
        .with_size(egui::vec2(700.0, 400.0))
        .build_ui(move |ui| {
            let area = egui::ScrollArea::vertical()
                .vertical_scroll_offset(offset.get())
                .show_themed(ui, &t, |ui| {
                    tokito_ui::studio::settings::notices_view(ui, &t, notices)
                });
            // Feed back egui's clamped offset instead of forcing the overshoot every frame.
            offset.set(area.state.clamped_offset().y);
        });
    for _ in 0..4 {
        h.step();
    }
    h
}

/// A row's accessibility id is its own: it does not change when an expanded
/// row above it is painted, scrolls out of view and becomes a gap.
#[test]
fn a_notice_rows_ids_survive_scrolling_an_expanded_row_away() {
    testing::steps(|case| {
        let palette = case.tokens;
        use egui_kittest::kittest::NodeT;
        let notices = many_notices(60);
        let offset = std::rc::Rc::new(std::cell::Cell::new(0.0));
        let mut h = scrollable_notices(palette, notices, offset.clone());
        h.get_by_label("crate 2").click();
        for _ in 0..3 {
            h.step();
        }
        let ids = |h: &Harness<'_>| {
            ["crate 5", "crate 30"].map(|l| h.get_by_label(l).accesskit_node().id())
        };
        let near = ids(&h);
        offset.set(9_000.0);
        for _ in 0..3 {
            h.step();
        }
        assert!(offset.get() < 9_000.0);
        // The expanded row above the viewport uses an estimated height.
        // A late row must actually be painted, not just present in AccessKit.
        let viewport = h.ctx.content_rect();
        assert!(painted_text(&h).iter().any(|(text, pos, _)| {
            text.starts_with("crate 5") && text.len() == "crate 59".len() && viewport.contains(*pos)
        }));
        assert_eq!(
            near,
            ids(&h),
            "ids moved when the expanded row left the viewport"
        );
        case.snapshot(
            &mut h,
            "studio/a_notice_rows_ids_survive_scrolling_an_expanded_row_away",
        );
    });
}

/// A row that gains focus is scrolled into view, even from far away.
#[test]
fn focusing_a_notice_row_scrolls_it_into_view() {
    testing::steps(|case| {
        let palette = case.tokens;
        let notices = many_notices(300);
        let mut h = notices_harness(palette, notices, 0.0);
        assert!(!painted_text(&h).iter().any(|(t, _, _)| t == "crate 120"));
        h.get_by_label("crate 120").focus();
        for _ in 0..4 {
            h.step();
        }
        let texts = painted_text(&h);
        let at = texts
            .iter()
            .find(|(t, _, _)| t == "crate 120")
            .unwrap_or_else(|| {
                panic!(
                    "not scrolled into view: {:?}",
                    texts.iter().take(6).collect::<Vec<_>>()
                )
            });
        assert!(at.1.y >= 0.0 && at.1.y < 400.0, "painted at {:?}", at.1);
        case.snapshot(&mut h, "studio/focusing_a_notice_row_scrolls_it_into_view");
    });
}

/// The focused row paints a focus state: an accent outline, and only on it.
#[test]
fn the_focused_notice_row_paints_a_focus_ring() {
    testing::steps(|case| {
        let palette = case.tokens;
        fn accent_rects<S>(h: &Harness<'_, S>, accent: Color32) -> usize {
            fn walk(s: &egui::epaint::Shape, accent: Color32, n: &mut usize) {
                match s {
                    egui::epaint::Shape::Vec(v) => v.iter().for_each(|s| walk(s, accent, n)),
                    egui::epaint::Shape::Rect(r)
                        if r.stroke.color == accent && r.stroke.width > 1.0 =>
                    {
                        *n += 1
                    }
                    _ => {}
                }
            }
            let mut n = 0;
            for c in &h.output().shapes {
                walk(&c.shape, accent, &mut n);
            }
            n
        }
        let accent = palette.colors.ring;
        let notices = many_notices(30);
        let mut h = notices_harness(palette, notices, 0.0);
        assert_eq!(accent_rects(&h, accent), 0);
        h.get_by_label("crate 3").focus();
        for _ in 0..3 {
            h.step();
        }
        assert_eq!(accent_rects(&h, accent), 1);
        case.snapshot(&mut h, "studio/the_focused_notice_row_paints_a_focus_ring");
    });
}

/// A collapsed row is 52 pt tall, and an expanded row that has not been laid
/// out yet is assumed to be 240 pt, or its last height scaled by the width.
#[test]
fn notice_row_and_body_heights_are_pinned() {
    testing::steps(|case| {
        let palette = case.tokens;

        use egui_kittest::kittest::NodeT;
        assert_eq!(case.tokens.studio.notice_row_height, 52.0);
        assert_eq!(case.tokens.studio.notice_body_estimate, 240.0);
        assert_eq!(expanded_body_estimate(&case.tokens, None, 600.0), 240.0);
        assert_eq!(
            expanded_body_estimate(&case.tokens, Some((300.0, 600.0)), 600.0),
            300.0
        );
        assert_eq!(
            expanded_body_estimate(&case.tokens, Some((300.0, 600.0)), 300.0),
            600.0
        );
        assert_eq!(
            expanded_body_estimate(&case.tokens, Some((300.0, 600.0)), 1200.0),
            150.0
        );
        assert_eq!(
            expanded_body_estimate(&case.tokens, Some((300.0, 600.0)), 100.0),
            600.0
        );
        let notices = many_notices(10);
        let mut h = notices_harness(palette, notices, 0.0);
        let a = h
            .get_by_label("crate 1")
            .accesskit_node()
            .raw_bounds()
            .unwrap();
        let b = h
            .get_by_label("crate 2")
            .accesskit_node()
            .raw_bounds()
            .unwrap();
        assert!(
            (b.y0 - a.y0 - 52.0).abs() < 0.5,
            "row pitch {}",
            b.y0 - a.y0
        );
        case.snapshot(&mut h, "studio/notice_row_and_body_heights_are_pinned");
    });
}

/// An expanded row's accessibility node carries the licence text and the
/// sources.
#[test]
fn an_expanded_notice_exposes_its_text_and_sources() {
    testing::steps(|case| {
        let palette = case.tokens;
        use egui_kittest::kittest::NodeT;
        let notices = many_notices(10);
        let mut h = notices_harness(palette, notices, 0.0);
        h.get_by_label("crate 2").click();
        for _ in 0..3 {
            h.step();
        }
        let body = h.get_by_label_contains("crate 2, licence text");
        let node = body.accesskit_node();
        let label = node.label().or_else(|| node.value()).unwrap();
        assert!(label.contains("licence text line"));
        assert!(label.contains("https://example.com/2"));
        case.snapshot(
            &mut h,
            "studio/an_expanded_notice_exposes_its_text_and_sources",
        );
    });
}

/// The node of the row labelled `label`: its top in content coordinates (the
/// scroll offset added back) and its id.
fn row_top_and_id(h: &Harness<'_>, label: &str, offset: f32) -> (f32, String) {
    use egui_kittest::kittest::NodeT;
    let n = h.get_by_label(label).accesskit_node();
    (
        n.raw_bounds().unwrap().y0 as f32 + offset,
        format!("{:?}", n.id()),
    )
}

/// A row sits where it sits whether the rows above it are painted or drawn as
/// gaps, including an expanded row above it, and an expanded row that is
/// off-screen keeps its accessibility node.
#[test]
fn gap_rows_take_the_space_and_nodes_of_painted_rows() {
    testing::steps(|case| {
        let palette = case.tokens;
        use egui_kittest::kittest::NodeT;
        let notices = many_notices(60);
        let offset = std::rc::Rc::new(std::cell::Cell::new(0.0));
        let mut h = scrollable_notices(palette, notices, offset.clone());
        h.get_by_label("crate 2").click();
        for _ in 0..4 {
            h.step();
        }
        // row 2 is painted (and expanded), rows 12 and 14 are gaps
        let painted = ["crate 12", "crate 14"].map(|l| row_top_and_id(&h, l, 0.0).0);
        offset.set(1_400.0);
        for _ in 0..4 {
            h.step();
        }
        // now row 2 and its body are gaps (far above the viewport) and 12 and 14 are painted
        let gaps = ["crate 12", "crate 14"].map(|l| row_top_and_id(&h, l, 1_400.0).0);
        for (a, b) in painted.iter().zip(gaps.iter()) {
            assert!((a - b).abs() < 0.5, "row moved: {painted:?} vs {gaps:?}");
        }
        let body = h.get_by_label_contains("crate 2, licence text");
        assert!(body
            .accesskit_node()
            .label()
            .or_else(|| body.accesskit_node().value())
            .is_some());
        case.snapshot(
            &mut h,
            "studio/gap_rows_take_the_space_and_nodes_of_painted_rows",
        );
    });
}

/// Filtering does not change a row's id: it comes from the row, not from its
/// place in the list.
#[test]
fn a_notice_rows_id_is_the_same_after_filtering() {
    testing::steps(|case| {
        let palette = case.tokens;
        let notices = many_notices(300);
        let mut h = notices_harness(palette, notices, 0.0);
        let before = row_top_and_id(&h, "crate 3", 0.0).1;
        let field = h.get_by_role(egui::accesskit::Role::SearchInput);
        field.click();
        field.type_text("crate 3");
        for _ in 0..3 {
            h.step();
        }
        // "crate 3" matches 3, 30..39 and 300+: the row moved up the list, not its id
        let after = row_top_and_id(&h, "crate 30", 0.0).1;
        assert_ne!(before, after);
        let again = row_top_and_id(&h, "crate 3", 0.0).1;
        assert_eq!(before, again, "the id changed with the filter");
        case.snapshot(
            &mut h,
            "studio/a_notice_rows_id_is_the_same_after_filtering",
        );
    });
}

#[test]
fn expanded_notice_preserves_host_line_breaks() {
    use tokito_ui::studio::notices::Notice;
    const TEXT: &str = "COPYRIGHT NOTICE\nCopyright 2026 Example\nAll rights reserved.";
    static NOTICES: [Notice<'static>; 1] = [Notice::new("Example", "Custom license", TEXT)];
    testing::steps(|case| {
        let mut h = notices_harness(case.tokens, &NOTICES, 0.0);
        h.get_by_label("Example").click();
        h.run_steps(3);
        assert!(painted_text(&h).iter().any(|(text, _, _)| text == TEXT));
        case.snapshot(&mut h, "studio/notice-host-line-breaks");
    });
}
