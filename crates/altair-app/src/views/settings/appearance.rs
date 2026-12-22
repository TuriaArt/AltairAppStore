use crate::app::AltairApp;
use crate::components::filter_chip_with_hint;
use altair_core::{
    BackdropMode, CardDensity, SearchBarWidth, normalize_hex_color, parse_hex_u32_rgba,
};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::Input;
use gpui_kit::component::switch::Switch;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme as _, Sizable as _, StyledExt as _, h_flex, v_flex};
use gpui_kit::*;

use super::{field_label, settings_section, toggle_row};

pub(super) fn render_appearance_tab(
    app_root: &AltairApp,
    view: Entity<AltairApp>,
    cx: &App,
) -> Div {
    let state = &app_root.state;
    let s = &state.settings;

    v_flex().gap_4().w_full().child(settings_section(
        &state.t("settings-appearance-section"),
        v_flex()
            .gap_3()
            .child(
                v_flex()
                    .gap_1p5()
                    .child(
                        h_flex()
                            .justify_between()
                            .items_center()
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(cx.theme().muted_foreground)
                                    .child(state.t("settings-themes-label")),
                            )
                            .child({
                                let v_imp_thm = view.clone();
                                Button::new("set-import-theme")
                                    .outline()
                                    .small()
                                    .icon(IconName::Upload)
                                    .label(state.t("settings-import-theme"))
                                    .tooltip(state.t("settings-import-theme-hint"))
                                    .on_click(move |_, window, cx| {
                                        v_imp_thm.update(cx, |app, cx| {
                                            app.import_custom_theme_file(window, cx)
                                        });
                                    })
                            }),
                    )
                    .child(
                        h_flex()
                            .gap_2()
                            .flex_wrap()
                            .children(state.themes.iter().map(|t| {
                                let name = t.name.clone();
                                let active = s.theme_name.eq_ignore_ascii_case(&name);
                                let v = view.clone();
                                let chip_label = name.clone();
                                filter_chip_with_hint(
                                    &format!("thm-{}", name),
                                    &chip_label,
                                    active,
                                    None,
                                    Some(&state.t("settings-theme-chip-hint")),
                                    cx,
                                    move |window, cx| {
                                        let n = name.clone();
                                        v.update(cx, |app, cx| app.select_theme(&n, window, cx));
                                    },
                                )
                            })),
                    ),
            )
            .child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .child(field_label(&state.t("settings-backdrop-label"), cx))
                    .children(
                        [
                            (state.t("settings-backdrop-mica"), BackdropMode::Mica),
                            (state.t("settings-backdrop-acrylic"), BackdropMode::Acrylic),
                            (state.t("settings-backdrop-solid"), BackdropMode::Solid),
                        ]
                        .into_iter()
                        .map(|(lbl, mode)| {
                            let v = view.clone();
                            filter_chip_with_hint(
                                &format!("bd-{mode:?}"),
                                &lbl,
                                s.backdrop == mode,
                                None,
                                Some(&state.t("settings-backdrop-chip-hint")),
                                cx,
                                move |window, cx| {
                                    v.update(cx, |app, cx| app.set_backdrop(mode, window, cx));
                                },
                            )
                        }),
                    ),
            )
            .child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .child(field_label(&state.t("settings-density-label"), cx))
                    .children(
                        [
                            (state.t("settings-density-compact"), CardDensity::Compact),
                            (
                                state.t("settings-density-comfortable"),
                                CardDensity::Comfortable,
                            ),
                            (state.t("settings-density-spacious"), CardDensity::Spacious),
                        ]
                        .into_iter()
                        .map(|(lbl, d)| {
                            let v = view.clone();
                            let audit_lbl = lbl.clone();
                            filter_chip_with_hint(
                                &format!("dens-{d:?}"),
                                &lbl,
                                s.card_density == d,
                                None,
                                Some(&state.t("settings-density-chip-hint")),
                                cx,
                                move |_, cx| {
                                    let al = audit_lbl.clone();
                                    v.update(cx, |app, cx| {
                                        app.state.settings.card_density = d;
                                        app.state.save_settings();
                                        app.audit_setting_change("Card Density", &al);
                                        cx.notify();
                                    });
                                },
                            )
                        }),
                    ),
            )
            .child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .flex_wrap()
                    .child(field_label(&state.t("settings-search-width-label"), cx))
                    .children(
                        [
                            SearchBarWidth::Compact,
                            SearchBarWidth::Comfortable,
                            SearchBarWidth::FullWidth,
                        ]
                        .into_iter()
                        .map(|width| {
                            let v = view.clone();
                            let sbw_lbl = match width {
                                SearchBarWidth::Compact => state.t("settings-sbw-compact"),
                                SearchBarWidth::Comfortable => state.t("settings-sbw-comfortable"),
                                SearchBarWidth::FullWidth => state.t("settings-sbw-fullwidth"),
                            };
                            filter_chip_with_hint(
                                &format!("sbw-{width:?}"),
                                &sbw_lbl,
                                s.search_bar_width == width,
                                None,
                                Some(&state.t("settings-search-width-chip-hint")),
                                cx,
                                move |_, cx| {
                                    v.update(cx, |app, cx| {
                                        app.state.settings.search_bar_width = width;
                                        app.state.save_settings();
                                        app.audit_setting_change(
                                            "Top Search Bar Width",
                                            width.display_label(),
                                        );
                                        cx.notify();
                                    });
                                },
                            )
                        }),
                    ),
            )
            .child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .flex_wrap()
                    .child(field_label(&state.t("settings-font-scale-label"), cx))
                    .children(
                        [
                            ("90%", 0.90_f32),
                            ("100%", 1.00_f32),
                            ("110%", 1.10_f32),
                            ("115%", 1.15_f32),
                        ]
                        .into_iter()
                        .map(|(lbl, sc)| {
                            let v = view.clone();
                            filter_chip_with_hint(
                                &format!("scale-{lbl}"),
                                lbl,
                                (s.sanitized_font_scale() - sc).abs() < 0.02,
                                None,
                                Some(&state.t("settings-font-scale-chip-hint")),
                                cx,
                                move |window, cx| {
                                    v.update(cx, |app, cx| app.set_font_scale(sc, window, cx));
                                },
                            )
                        }),
                    ),
            )
            .child(
                v_flex()
                    .gap_1p5()
                    .child(
                        h_flex()
                            .gap_2()
                            .items_center()
                            .flex_wrap()
                            .child(field_label(&state.t("settings-accent-label"), cx))
                            .child({
                                let v_def = view.clone();
                                filter_chip_with_hint(
                                    "acc-default",
                                    &state.t("settings-accent-default"),
                                    s.custom_accent_hex.is_none() && !s.sync_windows_accent,
                                    None,
                                    Some(&state.t("settings-accent-default-hint")),
                                    cx,
                                    move |window, cx| {
                                        v_def.update(cx, |app, cx| {
                                            app.set_custom_accent(None, window, cx);
                                        });
                                    },
                                )
                            })
                            .children(
                                [
                                    ("Indigo", "#6366F1"),
                                    ("Sky", "#0EA5E9"),
                                    ("Cyan", "#22D3EE"),
                                    ("Emerald", "#10B981"),
                                    ("Amber", "#F59E0B"),
                                    ("Rose", "#F43F5E"),
                                    ("Violet", "#A855F7"),
                                    ("Pink", "#EC4899"),
                                ]
                                .into_iter()
                                .map(|(lbl, hex)| {
                                    let v = view.clone();
                                    let accent_name = state.t(&format!(
                                        "settings-accent-color-{}",
                                        lbl.to_ascii_lowercase()
                                    ));
                                    let accent_tip = state.tf(
                                        "settings-accent-color-hint",
                                        &[
                                            (
                                                "name",
                                                altair_core::FluentValue::from(
                                                    accent_name.as_str(),
                                                ),
                                            ),
                                            ("hex", altair_core::FluentValue::from(hex)),
                                        ],
                                    );
                                    let active = s
                                        .custom_accent_hex
                                        .as_deref()
                                        .and_then(normalize_hex_color)
                                        .as_deref()
                                        == Some(hex);
                                    let color_u32 = parse_hex_u32_rgba(hex).unwrap_or(0x6366_F1FF);
                                    div()
                                        .id(SharedString::from(format!("acc-sw-{lbl}")))
                                        .px_2p5()
                                        .py_1()
                                        .rounded(px(8.0))
                                        .cursor_pointer()
                                        .bg(if active {
                                            cx.theme().secondary
                                        } else {
                                            cx.theme().popover
                                        })
                                        .border_1()
                                        .border_color(if active {
                                            cx.theme().primary
                                        } else {
                                            cx.theme().border
                                        })
                                        .hover(|s| s.opacity(0.92))
                                        .tooltip(move |window, cx| {
                                            Tooltip::new(accent_tip.clone()).build(window, cx)
                                        })
                                        .flex()
                                        .items_center()
                                        .gap_1p5()
                                        .on_click(move |_, window, cx| {
                                            v.update(cx, |app, cx| {
                                                app.set_custom_accent(
                                                    Some(hex.to_string()),
                                                    window,
                                                    cx,
                                                );
                                            });
                                        })
                                        .child(
                                            div()
                                                .w(px(12.0))
                                                .h(px(12.0))
                                                .rounded_full()
                                                .bg(rgba(color_u32)),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(cx.theme().foreground)
                                                .child(accent_name),
                                        )
                                }),
                            ),
                    )
                    .child({
                        let v_hex = view.clone();
                        h_flex()
                            .gap_2()
                            .items_center()
                            .pl(px(148.0))
                            .child(
                                div()
                                    .w(px(150.0))
                                    .child(Input::new(&app_root.accent_hex_input).cleanable(true)),
                            )
                            .child(
                                Button::new("set-apply-accent-hex")
                                    .primary()
                                    .small()
                                    .icon(IconName::Check)
                                    .label(state.t("settings-accent-apply"))
                                    .tooltip(state.t("settings-accent-apply-hint"))
                                    .on_click(move |_, window, cx| {
                                        v_hex.update(cx, |app, cx| {
                                            app.apply_custom_accent_from_input(window, cx);
                                        });
                                    }),
                            )
                    }),
            )
            .child(toggle_row(
                "set-reduced-motion",
                &state.t("settings-reduced-motion"),
                s.reduced_motion,
                Some(&state.t("settings-reduced-motion-hint")),
                cx,
                {
                    let v = view.clone();
                    move |checked, cx| {
                        v.update(cx, |app, cx| {
                            app.state.settings.reduced_motion = checked;
                            app.state.save_settings();
                            app.audit_setting_change(
                                "Reduced Motion",
                                if checked { "Enabled" } else { "Disabled" },
                            );
                            cx.notify();
                        });
                    }
                },
            ))
            .child(toggle_row(
                "set-os-motion",
                &state.t("settings-os-motion"),
                s.respect_os_reduced_motion,
                Some(&state.t("settings-os-motion-hint")),
                cx,
                {
                    let v = view.clone();
                    move |checked, cx| {
                        v.update(cx, |app, cx| app.set_respect_os_reduced_motion(checked, cx));
                    }
                },
            ))
            .child(
                h_flex()
                    .id("row-set-win-accent")
                    .justify_between()
                    .items_center()
                    .gap_4()
                    .px_2p5()
                    .py_2()
                    .rounded(px(8.0))
                    .hover(|s| s.bg(cx.theme().secondary.opacity(0.45)))
                    .tooltip({
                        let win_accent_tip = state.t("settings-win-accent-tooltip");
                        move |window, cx| Tooltip::new(win_accent_tip.clone()).build(window, cx)
                    })
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .gap_0p5()
                            .child(
                                div()
                                    .text_xs()
                                    .font_medium()
                                    .text_color(cx.theme().foreground)
                                    .child(state.t("settings-sync-win-accent")),
                            )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(cx.theme().muted_foreground)
                                        .child(state.t("settings-sync-win-accent-desc")),
                                ),
                    )
                    .child(
                        Switch::new("set-win-accent")
                            .checked(s.sync_windows_accent)
                            .on_change({
                                let v = view.clone();
                                move |val, window, cx| {
                                    let enabled = *val;
                                    v.update(cx, |app, cx| {
                                        app.set_sync_windows_accent(enabled, window, cx);
                                    });
                                }
                            }),
                    ),
            )
            .child(toggle_row(
                "set-fetch-icons",
                &state.t("settings-fetch-icons"),
                s.auto_fetch_icons,
                Some(&state.t("settings-fetch-icons-hint")),
                cx,
                {
                    let v = view.clone();
                    move |checked, cx| {
                        v.update(cx, |app, cx| {
                            app.state.settings.auto_fetch_icons = checked;
                            app.state.save_settings();
                            app.audit_setting_change(
                                "Auto-Fetch App Icons",
                                if checked { "Enabled" } else { "Disabled" },
                            );
                            if checked {
                                app.prefetch_catalog_icons(cx);
                            }
                            cx.notify();
                        });
                    }
                },
            ))
            .child(toggle_row(
                "set-fetch-shots",
                &state.t("settings-fetch-shots"),
                s.auto_fetch_screenshots,
                Some(&state.t("settings-fetch-shots-hint")),
                cx,
                {
                    let v = view.clone();
                    move |checked, cx| {
                        v.update(cx, |app, cx| {
                            app.state.settings.auto_fetch_screenshots = checked;
                            app.state.save_settings();
                            app.audit_setting_change(
                                "Auto-Fetch Screenshots",
                                if checked { "Enabled" } else { "Disabled" },
                            );
                            cx.notify();
                        });
                    }
                },
            )),
        cx,
    ))
}
