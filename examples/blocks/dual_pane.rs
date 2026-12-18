//! A resizable two-pane view: a list of nets on one side and the selected net's details on the other.
use tokito_ui::components::*;
use tokito_ui::Tokens;

/// What the view tells its host.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// A net was picked in the list.
    Select { net: &'static str },
}

/// Each pane's initial share of the width, in percent.
pub const SPLIT: [f32; 2] = [34.0, 66.0];

pub struct State {
    /// Each pane's share of the width, in percent.
    pub sizes: [f32; 2],
    pub selected: usize,
}

impl Default for State {
    fn default() -> Self {
        Self {
            sizes: SPLIT,
            selected: 0,
        }
    }
}

struct Net {
    name: &'static str,
    class: &'static str,
    width: &'static str,
    length: &'static str,
    pins: &'static [&'static str],
}

const NETS: [Net; 8] = [
    Net {
        name: "VIN",
        class: "Power",
        width: "0.5 mm",
        length: "42.3 mm",
        pins: &["J1.1", "C1.1", "U1.2"],
    },
    Net {
        name: "VOUT",
        class: "Power",
        width: "0.5 mm",
        length: "38.1 mm",
        pins: &["L1.2", "C3.1", "R1.1", "J2.1"],
    },
    Net {
        name: "GND",
        class: "Power",
        width: "0.8 mm",
        length: "120.6 mm",
        pins: &["J1.2", "C1.2", "C3.2", "U1.4", "R2.2"],
    },
    Net {
        name: "SW",
        class: "Signal",
        width: "0.4 mm",
        length: "12.8 mm",
        pins: &["U1.8", "L1.1", "D1.1"],
    },
    Net {
        name: "FB",
        class: "Signal",
        width: "0.2 mm",
        length: "18.4 mm",
        pins: &["U1.5", "R1.2", "R2.1"],
    },
    Net {
        name: "EN",
        class: "Signal",
        width: "0.2 mm",
        length: "9.7 mm",
        pins: &["U1.3", "J1.3"],
    },
    Net {
        name: "BOOT",
        class: "Signal",
        width: "0.2 mm",
        length: "6.2 mm",
        pins: &["U1.1", "C2.1"],
    },
    Net {
        name: "PG",
        class: "Signal",
        width: "0.2 mm",
        length: "21.5 mm",
        pins: &["U1.6", "J2.2"],
    },
];

pub fn show(ui: &mut egui::Ui, t: &Tokens, s: &mut State) -> Option<Action> {
    let mut action = None;
    let size = ui.available_size() - egui::vec2(t.spacing.s4 * 2.0, t.spacing.s4 * 2.0);
    // The scroll area clips to its own rectangle, which would cut the focus ring of a
    // row at its edge. Leave room for the ring inside the area.
    let ring = egui::Margin::same((t.sizes.ring_offset + t.sizes.ring_width).ceil() as i8);
    egui::Frame::new()
        .fill(t.colors.background)
        .inner_margin(t.spacing.s4)
        .show(ui, |ui| {
            let State { sizes, selected } = s;
            let specs = [
                PanelSpec::new(SPLIT[0]).min_size(20.0),
                PanelSpec::new(SPLIT[1]).min_size(30.0),
            ];
            let _ = ResizableGroup::new(ui, "nets_split")
                .handle_style(HandleStyle::WithGrip)
                .size(size)
                .show_controlled(ui, t, &specs, sizes, |ui, pane, _collapsed| {
                    if pane == 0 {
                        section_header(ui, t, "Nets", None);
                        // Reserve the thumb's lane beside the rows and leave space
                        // for the grip, which extends beyond the splitter hit area.
                        let scroll = &mut ui.spacing_mut().scroll;
                        scroll.content_margin = ring;
                        scroll.floating_allocated_width = t.sizes.scrollbar_width + t.spacing.half;
                        let width = ui.available_width() - t.spacing.s1;
                        let _ = ScrollArea::new(ui, "nets_scroll")
                            .accessible_label("Nets")
                            .max_width(width)
                            .show(ui, t, |ui| {
                                for (i, net) in NETS.iter().enumerate() {
                                    let description = format!("{} pins", net.pins.len());
                                    let response = Item::new(net.name)
                                        .id(ui, ("net", i))
                                        .interactive(true)
                                        .selected(*selected == i)
                                        .description(&description)
                                        .show(ui, t);
                                    if response.clicked() {
                                        *selected = i;
                                        action = Some(Action::Select { net: net.name });
                                    }
                                }
                            });
                    } else {
                        let net = &NETS[*selected];
                        let _ = Card::new().id(ui, "net_details").show(ui, t, |ui, slots| {
                            slots.header_simple(ui, net.name, None, |_| {});
                            slots.content(ui, |ui| {
                                inspector_row(ui, t, "Pins", net.pins.len().to_string());
                                inspector_row(ui, t, "Class", net.class);
                                inspector_row(ui, t, "Width", net.width);
                                inspector_row(ui, t, "Length", net.length);
                                let _ = code_block(
                                    ui,
                                    t,
                                    "net_pins",
                                    CodeBlock::new("Pin list", &net.pins.join("\n")),
                                );
                            });
                        });
                    }
                });
        });
    action
}
