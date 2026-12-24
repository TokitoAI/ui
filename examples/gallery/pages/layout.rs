//! Disclosures link to their rendered region. Only the active tab controls the visible panel.
use super::super::*;

#[derive(Clone)]
struct LayoutDemoState {
    doc_title: String,
    editing_title: bool,
    collapsible_open: bool,
    accordion_single: c::AccordionState,
    accordion_multi: c::AccordionState,
    active_tab: String,
    active_vtab: String,
    tab_bar_idx: usize,
    page: usize,
    sidebar_state: c::SidebarState,
    sidebar_active: usize,
    sidebar_variant: usize,
    carousel_state: c::CarouselState,
    selected_item: usize,
}

impl Default for LayoutDemoState {
    fn default() -> Self {
        Self {
            doc_title: "Buck converter rev C".to_owned(),
            editing_title: false,
            collapsible_open: true,
            accordion_single: c::AccordionState::single(Some("a1".into())),
            accordion_multi: c::AccordionState::multiple(["m1", "m2"]),
            active_tab: "overview".to_owned(),
            active_vtab: "general".to_owned(),
            tab_bar_idx: 0,
            page: 4,
            sidebar_state: c::SidebarState::new(true),
            sidebar_active: 0,
            sidebar_variant: 0,
            carousel_state: c::CarouselState::new(0),
            selected_item: 0,
        }
    }
}

impl Gallery {
    pub(crate) fn layout(&mut self, ui: &mut egui::Ui, t: &Tokens) {
        let state_id = ui.make_persistent_id("gallery_layout_state");
        let mut st = ui.data(|d| d.get_temp::<LayoutDemoState>(state_id).unwrap_or_default());

        // ---- Headers & AppHeader ----
        c::PageHeader::new("Layout and navigation")
            .subtitle("Cards, disclosure, tabs, breadcrumbs, pagination, sidebar, split panes, scroll areas, carousels, toolbars, items, and empty states.")
            .show(ui, t);
        ui.add_space(t.spacing.s3);

        let _ = c::AppHeader::new(ui, "demo_header", "Workspace header")
            .bordered(true)
            .show(
                ui,
                t,
                |ui| {
                    ui.label("Workspace");
                },
                |ui| {
                    let _ = c::editable_title(
                        ui,
                        t,
                        "demo_doc_title",
                        &mut st.doc_title,
                        &mut st.editing_title,
                        t.sizes.sidebar_width,
                        "Project title",
                    );
                },
                |ui| {
                    let _ = c::text_button(
                        ui,
                        t,
                        c::ButtonKind::Secondary,
                        "Share",
                        t.sizes.control_sm,
                    );
                },
            );
        ui.add_space(t.spacing.s3);

        // ---- Breadcrumb & Pagination ----
        c::SectionHeader::new("Breadcrumb & Pagination")
            .description("Navigation trails with ellipsis collapsing and page controls.")
            .show(ui, t);
        ui.add_space(t.spacing.s2);
        let crumbs = [
            c::BreadcrumbItem::new("Projects").icon(icons::ph::FOLDER),
            c::BreadcrumbItem::new("Hardware"),
            c::BreadcrumbItem::new("Power"),
            c::BreadcrumbItem::new("Buck rev C"),
        ];
        let _ = c::Breadcrumb::new(ui, "gallery_bc_full").show(ui, t, &crumbs);
        let _ = c::Breadcrumb::new(ui, "gallery_bc_ellipsis")
            .separator(c::BreadcrumbSeparator::Slash)
            .max_items(3)
            .show(ui, t, &crumbs);
        ui.add_space(t.spacing.s2);
        let _ = c::Pagination::new(ui, "gallery_pages")
            .show_edges(true)
            .show(ui, t, &mut st.page, 12);
        ui.add_space(t.spacing.s1);
        let _ = c::Pagination::new(ui, "gallery_pages_compact")
            .variant(c::PaginationVariant::Compact)
            .size(c::PaginationSize::Sm)
            .show(ui, t, &mut st.page, 12);
        ui.add_space(t.spacing.s4);

        // ---- Cards ----
        c::SectionHeader::new("Cards").show(ui, t);
        ui.add_space(t.spacing.s2);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(t.spacing.s3, t.spacing.s3);
            for (title, variant, size) in [
                (
                    "Default card",
                    c::CardVariant::Default,
                    c::CardSize::Default,
                ),
                ("Outlined card", c::CardVariant::Outlined, c::CardSize::Sm),
                ("Muted card", c::CardVariant::Muted, c::CardSize::Sm),
            ] {
                let _ = c::Card::new()
                    .id(ui, title)
                    .variant(variant)
                    .size(size)
                    .width(t.sizes.sidebar_width)
                    .show(ui, t, |ui, slots| {
                        slots.header_simple(ui, title, Some("Coordinated slot layout"), |ui| {
                            let _ = c::text_button(
                                ui,
                                t,
                                c::ButtonKind::Secondary,
                                "Open",
                                t.sizes.control_sm,
                            );
                        });
                        slots.content(ui, |ui| {
                            ui.label("Header, content and footer share token rhythm.");
                        });
                        slots.footer(ui, true, |ui| {
                            ui.label("Updated 2 h ago");
                        });
                    });
            }
            let _ = c::new_tile(
                ui,
                t,
                "New project",
                Some("Blank schematic"),
                egui::vec2(t.sizes.sidebar_width, t.sizes.row_height_lg * 2.5),
            );
        });
        ui.add_space(t.spacing.s4);

        // ---- Collapsible & Accordion ----
        c::SectionHeader::new("Collapsible & Accordion").show(ui, t);
        ui.add_space(t.spacing.s2);
        let _ = c::Collapsible::new(ui, "gallery_collapsible").show_controlled(
            ui,
            t,
            &mut st.collapsible_open,
            "Thermal design margins",
            |ui| {
                ui.label("Peak MOSFET junction temperature stays below 85 C.");
            },
        );
        ui.add_space(t.spacing.s2);
        let _ = c::Accordion::new(ui, "gallery_acc_single")
            .variant(c::AccordionVariant::Bordered)
            .show_controlled(ui, t, &mut st.accordion_single, |acc| {
                acc.item("a1", "Single-open item 1", |ui| {
                    ui.label("ArrowDown / ArrowUp / Home / End navigate between headers.");
                });
                acc.item("a2", "Single-open item 2", |ui| {
                    ui.label("Opening this item closes the previous one.");
                });
                acc.item_disabled("a3", "Disabled item", true, |ui| {
                    ui.label("Unreachable while disabled.");
                });
            });
        ui.add_space(t.spacing.s2);
        let _ = c::Accordion::new(ui, "gallery_acc_multi")
            .kind(c::AccordionType::Multiple)
            .variant(c::AccordionVariant::Separated)
            .show_controlled(ui, t, &mut st.accordion_multi, |acc| {
                acc.item("m1", "Multiple mode A", |ui| {
                    ui.label("Both items can stay open simultaneously.");
                });
                acc.item("m2", "Multiple mode B", |ui| {
                    ui.label("Separated cards frame each disclosure independently.");
                });
            });
        ui.add_space(t.spacing.s4);

        // ---- Tabs & Tab Bar ----
        c::SectionHeader::new("Tabs & Tab Bar").show(ui, t);
        ui.add_space(t.spacing.s2);
        let h_tabs = [
            c::TabDef::new("overview", "Overview").icon(icons::ph::HOUSE),
            c::TabDef::new("bom", "BOM").badge("12"),
            c::TabDef::new("locked", "Restricted").disabled(true),
        ];
        let _ = c::Tabs::new(ui, "gallery_tabs_default")
            .variant(c::TabsVariant::Default)
            .show(ui, t, &h_tabs, &mut st.active_tab, |ui, active| {
                ui.label(format!("Active horizontal panel: {active}"));
            });
        ui.add_space(t.spacing.s2);
        let v_tabs = [
            c::TabDef::new("general", "General"),
            c::TabDef::new("routing", "Routing"),
            c::TabDef::new("export", "Export"),
        ];
        let _ = c::Tabs::new(ui, "gallery_tabs_line")
            .orientation(c::TabsOrientation::Vertical)
            .variant(c::TabsVariant::Line)
            .show(ui, t, &v_tabs, &mut st.active_vtab, |ui, active| {
                ui.label(format!("Active vertical line panel: {active}"));
            });
        ui.add_space(t.spacing.s2);
        let strip = [
            c::TabItem::Tab {
                icon: icons::ph::CHAT_CIRCLE,
                label: "Chat",
            },
            c::TabItem::Divider,
            c::TabItem::Tab {
                icon: icons::ph::TREE_STRUCTURE,
                label: "Schematic",
            },
            c::TabItem::Tab {
                icon: icons::ph::CPU,
                label: "PCB",
            },
        ];
        if let Some(idx) = c::tab_bar(ui, t, "Studio views", &strip, st.tab_bar_idx) {
            st.tab_bar_idx = idx;
        }
        ui.add_space(t.spacing.s4);

        // ---- Sidebar ----
        c::SectionHeader::new("Sidebar").show(ui, t);
        ui.add_space(t.spacing.s2);
        let sb_variants = ["Sidebar", "Floating", "Inset"];
        c::segmented(
            ui,
            t,
            "Sidebar variant",
            &sb_variants,
            &mut st.sidebar_variant,
            t.sizes.sidebar_width,
        );
        ui.add_space(t.spacing.s2);
        let sb_var = match st.sidebar_variant {
            1 => c::SidebarVariant::Floating,
            2 => c::SidebarVariant::Inset,
            _ => c::SidebarVariant::Sidebar,
        };
        ui.allocate_ui(
            egui::vec2(
                ui.available_width(),
                t.sizes.menu_scroll_height + t.spacing.s7,
            ),
            |ui| {
                let _ = c::Sidebar::new(ui, "gallery_sidebar")
                    .variant(sb_var)
                    .collapsible(c::SidebarCollapsible::Icon)
                    .mobile_breakpoint(t.sizes.panel_width)
                    .show(
                        ui,
                        t,
                        &mut st.sidebar_state,
                        |sb| {
                            sb.content(|content| {
                                content.group(Some("Workspace"), |g| {
                                    let _ = g.group_action(icons::ph::PLUS, "New item");
                                    g.menu(|m| {
                                        if m.item(
                                            c::SidebarMenuItem::new("Projects")
                                                .icon(icons::ph::FOLDER)
                                                .active(st.sidebar_active == 0)
                                                .badge("8"),
                                        )
                                        .response
                                        .clicked()
                                        {
                                            st.sidebar_active = 0;
                                        }
                                        let _ = m.sub_menu(
                                            "libs",
                                            c::SidebarMenuItem::new("Libraries")
                                                .icon(icons::ph::BOOKS)
                                                .active(st.sidebar_active == 1),
                                            true,
                                            |sub| {
                                                if sub
                                                    .sub_item(
                                                        "Symbols",
                                                        st.sidebar_active == 1,
                                                        false,
                                                    )
                                                    .clicked()
                                                {
                                                    st.sidebar_active = 1;
                                                }
                                                let _ = sub.sub_item("Footprints", false, false);
                                            },
                                        );
                                    });
                                });
                            });
                        },
                        |ui, sb_state| {
                            ui.horizontal(|ui| {
                                let _ = c::sidebar_trigger(ui, t, sb_state);
                                ui.label("Toggle icon-rail collapse (Ctrl+B)");
                            });
                        },
                    );
            },
        );
        ui.add_space(t.spacing.s4);

        // ---- Resizable, Scroll Area, Carousel ----
        c::SectionHeader::new("Resizable, Scroll Area & Carousel").show(ui, t);
        ui.add_space(t.spacing.s2);
        let specs = [
            c::PanelSpec::new(35.0)
                .min_size(15.0)
                .collapsible(true, 0.0),
            c::PanelSpec::new(65.0).min_size(25.0),
        ];
        let _ = c::ResizableGroup::new(ui, "gallery_split")
            .handle_style(c::HandleStyle::WithGrip)
            .size(egui::vec2(
                ui.available_width(),
                t.sizes.row_height_lg * 2.5,
            ))
            .show(ui, t, &specs, |ui, idx, collapsed| {
                if !collapsed {
                    c::content_card(ui, t, |ui| {
                        ui.label(format!("Resizable pane {}", idx + 1));
                    });
                }
            });
        ui.add_space(t.spacing.s3);

        let _ = c::ScrollArea::new(ui, "gallery_scroll")
            .axis(c::ScrollAxis::Both)
            .scrollbar(c::ScrollbarMode::Always)
            .max_height(t.sizes.row_height_lg * 2.0)
            .accessible_label("Sample log")
            .show(ui, t, |ui| {
                for row in 0..8 {
                    ui.label(format!(
                        "Scrollable entry #{row} — horizontal and vertical axes"
                    ));
                }
            });
        ui.add_space(t.spacing.s3);

        let _ = c::Carousel::new(ui, "gallery_carousel")
            .height(t.sizes.row_height_lg * 2.0)
            .show_dots(true)
            .loop_slides(true)
            .autoplay(4.0)
            .show(ui, t, &mut st.carousel_state, 3, |ui, idx| {
                c::content_card(ui, t, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(format!("Carousel slide {} of 3", idx + 1));
                });
            });
        ui.add_space(t.spacing.s4);

        // ---- Toolbar, NavItem, Item & Empty ----
        c::TabHeader::new("Toolbar, Items & Empty")
            .meta("APG roving toolbar · Accessible list rows · Empty states")
            .show(ui, t, |_| {});
        ui.add_space(t.spacing.s2);
        let _ = c::Toolbar::new(ui, "gallery_toolbar").bordered(true).show(
            ui,
            t,
            |slot| {
                let _ = slot.add(|ui| {
                    c::text_button(
                        ui,
                        t,
                        c::ButtonKind::Secondary,
                        "Filter",
                        t.sizes.control_sm,
                    )
                });
            },
            |slot| {
                let _ = slot.add(|ui| {
                    c::text_button(
                        ui,
                        t,
                        c::ButtonKind::Primary,
                        "New part",
                        t.sizes.control_sm,
                    )
                });
            },
        );
        ui.add_space(t.spacing.s2);

        let _ = c::NavItem::new("General")
            .icon(icons::ph::GEAR_SIX)
            .selected(true)
            .show(ui, t);
        let _ = c::NavItem::new("Plan & billing")
            .icon(icons::ph::CREDIT_CARD)
            .variant(c::NavItemVariant::Accent)
            .badge("Pro")
            .dot(t.colors.warning, Some("Needs attention"))
            .show(ui, t);
        ui.add_space(t.spacing.s2);

        c::list_section_label(ui, t, "Items", 2);
        let _ = c::item_group(ui, t, "gallery_items", Some("Components"), |ui| {
            if c::Item::new("LM2596S-3.3")
                .id(ui, "it0")
                .variant(c::ItemVariant::Outline)
                .description("Step-down voltage regulator · TO-263")
                .media_icon(icons::ph::CPU, c::ItemMediaVariant::Icon)
                .interactive(true)
                .selected(st.selected_item == 0)
                .show(ui, t)
                .clicked()
            {
                st.selected_item = 0;
            }
            c::item_separator(ui, t);
            if c::Item::new("TPS62130A")
                .id(ui, "it1")
                .variant(c::ItemVariant::Muted)
                .size(c::ItemSize::Sm)
                .description("3–17 V 3 A synchronous buck")
                .media_icon(icons::ph::LIGHTNING, c::ItemMediaVariant::Accent)
                .interactive(true)
                .selected(st.selected_item == 1)
                .show(ui, t)
                .clicked()
            {
                st.selected_item = 1;
            }
        });
        ui.add_space(t.spacing.s2);
        let row0 = icons::icon_text(
            icons::ph::CPU,
            t.sizes.icon_base,
            "LM2596S-3.3",
            t.typography.label,
            t.colors.foreground,
        );
        if c::list_row(ui, t, row0, st.selected_item == 0).clicked() {
            st.selected_item = 0;
        }
        let row1 = icons::icon_text(
            icons::ph::LIGHTNING,
            t.sizes.icon_base,
            "TPS62130A",
            t.typography.label,
            t.colors.foreground,
        );
        if c::list_row(ui, t, row1, st.selected_item == 1).clicked() {
            st.selected_item = 1;
        }
        let _ = c::list_row_detail(ui, t, "Step-down converter, 3 A, 2.5 MHz.");
        let _ = c::list_row_static(
            ui,
            t,
            icons::icon_text(
                icons::ph::WARNING,
                t.sizes.icon_base,
                "Not a control",
                t.typography.label,
                t.colors.foreground,
            ),
        );
        ui.add_space(t.spacing.s2);
        c::inspector_row(ui, t, "Package", "VQFN-16");
        let _ = c::label_tile(ui, t, "QFN-16", icons::ph::CPU, t.sizes.control_tall);
        ui.add_space(t.spacing.s3);

        let _ = c::Empty::new(ui, "gallery_empty", "No boards created")
            .variant(c::EmptyVariant::Dashed)
            .size(c::EmptySize::Sm)
            .media_icon(icons::ph::CPU, c::EmptyMediaVariant::Icon)
            .description("Start a schematic and push it to PCB when ready.")
            .show_with_content(ui, t, |ui| {
                let _ = c::text_button(
                    ui,
                    t,
                    c::ButtonKind::Primary,
                    "Create schematic",
                    t.sizes.control_sm,
                );
            });
        ui.add_space(t.spacing.s2);
        c::empty_state(ui, t, "Inline empty state placeholder");

        ui.data_mut(|d| d.insert_temp(state_id, st));
        legacy_chrome(ui, t);
    }
}

fn toolbar_actions(slot: &mut c::ToolbarSlot<'_>, t: &Tokens) {
    for label in ["Undo", "Redo"] {
        let _ = slot.add(|ui| {
            c::Button::new(label)
                .variant(c::ActionVariant::Outline)
                .show(ui, t)
        });
    }
}

fn legacy_chrome(ui: &mut egui::Ui, t: &Tokens) {
    c::section_header(ui, t, "Classic headers", None);
    c::page_header(
        ui,
        t,
        "Classic page header",
        "Title and subtitle in one call",
    );
    let _ = c::app_header(
        ui,
        t,
        "gallery-classic-app-header",
        "Classic workspace header",
        |ui| {
            ui.label("Files");
        },
        |ui| {
            ui.label("Projects");
        },
        |ui| {
            let _ = c::Button::new("Share").show(ui, t);
        },
    );
    let _ = c::breadcrumb(
        ui,
        t,
        "gallery-classic-breadcrumb",
        &["Projects", "Hardware", "Buck rev C"],
    );
    c::tab_header(ui, t, "Schematic", "12 sheets", |ui| {
        let _ = c::Button::new("Add sheet").show(ui, t);
    });
    let _ = c::toolbar_labeled(
        ui,
        t,
        Some("Editing tools"),
        t.sizes.control_lg,
        |ui| {
            ui.label("Tools");
        },
        |ui| {
            let _ = c::Button::new("Done").show(ui, t);
        },
    );
    let _ = c::toolbar(
        ui,
        t,
        t.sizes.control_lg,
        |ui| {
            ui.label("Filter");
        },
        |ui| {
            let _ = c::Button::new("Add part").show(ui, t);
        },
    );
    let _ = c::Toolbar::new(ui, "gallery-classic-toolbar")
        .accessible_label("History")
        .show(ui, t, |slot| toolbar_actions(slot, t), |_| {});

    c::section_header(ui, t, "Classic navigation", None);
    let selected_id = egui::Id::unique("gallery-layout-nav");
    let mut selected = ui.data(|d| d.get_temp::<usize>(selected_id)).unwrap_or(0);
    for (i, label) in ["Overview", "Activity", "Members"].into_iter().enumerate() {
        if c::nav_item(ui, t, label, selected == i).clicked() {
            selected = i;
        }
    }
    if c::nav_item_icon_dot(
        ui,
        t,
        icons::ph::BELL,
        "Inbox",
        selected == 3,
        Some(t.colors.destructive),
    )
    .clicked()
    {
        selected = 3;
    }
    if c::nav_item_icon(ui, t, icons::ph::GEAR, "Settings", selected == 4).clicked() {
        selected = 4;
    }
    ui.data_mut(|d| d.insert_temp(selected_id, selected));

    c::section_header(ui, t, "Classic panels", None);
    c::collapsing(
        ui,
        t,
        "gallery-classic-collapsing",
        "Revision notes",
        |ui| {
            ui.label("Rev C raises the switching frequency to 600 kHz.");
        },
    );
    let _ = c::card(
        ui,
        t,
        "Open power supply",
        egui::vec2(ui.available_width(), t.sizes.row_height_lg + t.spacing.s8),
        |ui| {
            ui.label("Power supply");
        },
    );
    let empty_height = t.sizes.panel_width;
    ui.allocate_ui(egui::vec2(ui.available_width(), empty_height), |ui| {
        c::empty_panel(
            ui,
            t,
            "gallery-classic-empty-panel",
            icons::ph::SHOPPING_CART,
            "No parts in BOM",
            "Place components on the schematic to populate the bill of materials.",
            |ui| {
                let _ = c::Button::new("Open schematic").show(ui, t);
            },
        );
    });
    c::flush_card(ui, t, |ui| {
        ui.label("A card without padding");
    });
    let height = t.sizes.panel_width;
    ui.allocate_ui(egui::vec2(ui.available_width(), height), |ui| {
        c::docked_footer(ui, t, "gallery-docked-footer", t.sizes.control_lg, |ui| {
            let _ = c::Button::new("Save").show(ui, t);
        });
        c::scrollable_content(ui, t, "gallery-scrollable", |ui| {
            for line in 0..20 {
                ui.label(format!("Inspector row {line}"));
            }
        });
    });
}
