use crate::app::AltairApp;
use crate::components::{badge_pill, filter_chip_with_hint};
use crate::state::Screen;
use altair_core::{SelfUpdateMode, UpdateMode, UpdateSchedule};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{ActiveTheme as _, Sizable as _, h_flex, v_flex};
use gpui_kit::*;

use super::{field_label, settings_section, toggle_row};

mod hooks_workbench;
mod install_defaults;
mod network_catalog;
mod packages_hooks;
mod providers;
mod storage;
mod storage_locations;
pub(super) use packages_hooks::render_packages_hooks_tab;

pub(super) fn render_updates_guards_tab(
    app_root: &AltairApp,
    view: Entity<AltairApp>,
    cx: &App,
) -> Div {
    let state = &app_root.state;
    let s = &state.settings;
    let g = &state.guard_status;
    let power_lbl = match (g.on_ac_power, g.battery_percent) {
        (true, Some(p)) => state.tf(
            "settings-power-ac-p",
            &[("percent", altair_core::FluentValue::from(i64::from(p)))],
        ),
        (true, None) => state.t("settings-power-ac"),
        (false, Some(p)) => state.tf(
            "settings-power-bat-p",
            &[("percent", altair_core::FluentValue::from(i64::from(p)))],
        ),
        (false, None) => state.t("settings-power-bat"),
    };
    let net_lbl = if g.is_metered_network {
        state.t("settings-net-metered")
    } else {
        state.t("settings-net-unrestricted")
    };
    let fs_lbl = if g.is_gaming_or_fullscreen {
        state.t("settings-fs-active")
    } else {
        state.t("settings-fs-idle")
    };
    let v_chk = view.clone();

    v_flex().gap_4().w_full().child(settings_section(
        &state.t("settings-updates-section"),
        v_flex()
            .gap_3()
            .child(toggle_row(
                "upd-auto-on-detect",
                &state.t("settings-auto-update-detect"),
                s.is_auto_update_enabled(),
                Some(&state.t("settings-auto-update-detect-hint")),
                cx,
                {
                    let v = view.clone();
                    move |enabled, cx| {
                        v.update(cx, |app, cx| {
                            app.state.settings.auto_update_on_detection = enabled;
                            if enabled {
                                app.state.settings.update_mode = UpdateMode::SilentAuto;
                            } else if app.state.settings.update_mode == UpdateMode::SilentAuto {
                                app.state.settings.update_mode = UpdateMode::Notify;
                            }
                            app.state.save_settings();
                            app.audit_setting_change(
                                "Auto-Update on Detection",
                                if enabled { "Enabled" } else { "Disabled" },
                            );
                            if enabled {
                                app.maybe_apply_auto_update_policy(cx);
                            }
                            cx.notify();
                        });
                    }
                },
            ))
            .child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .flex_wrap()
                    .child(field_label(&state.t("settings-update-policy-label"), cx))
                    .children(
                        [
                            (
                                state.t("settings-policy-manual"),
                                UpdateMode::Manual,
                                state.t("settings-policy-manual-hint"),
                            ),
                            (
                                state.t("settings-policy-notify"),
                                UpdateMode::Notify,
                                state.t("settings-policy-notify-hint"),
                            ),
                            (
                                state.t("settings-policy-silent"),
                                UpdateMode::SilentAuto,
                                state.t("settings-policy-silent-hint"),
                            ),
                        ]
                        .into_iter()
                        .map(|(lbl, mode, hint)| {
                            let v = view.clone();
                            let audit_lbl = lbl.clone();
                            let active = match mode {
                                UpdateMode::Manual => s.update_mode == UpdateMode::Manual,
                                UpdateMode::Notify => {
                                    s.update_mode == UpdateMode::Notify
                                        && !s.auto_update_on_detection
                                }
                                UpdateMode::SilentAuto => s.is_auto_update_enabled(),
                            };
                            filter_chip_with_hint(
                                &format!("upd-mode-{mode:?}"),
                                &lbl,
                                active,
                                None,
                                Some(hint.as_str()),
                                cx,
                                move |_, cx| {
                                    let al = audit_lbl.clone();
                                    v.update(cx, |app, cx| {
                                        app.state.settings.update_mode = mode;
                                        app.state.settings.auto_update_on_detection =
                                            mode == UpdateMode::SilentAuto;
                                        app.state.save_settings();
                                        app.audit_setting_change(state.t("settings-update-policy-label"), &al);
                                        if mode == UpdateMode::SilentAuto {
                                            app.maybe_apply_auto_update_policy(cx);
                                        }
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
                    .child(field_label(&state.t("settings-check-schedule-label"), cx))
                    .children(
                        [
                            UpdateSchedule::OnStartup,
                            UpdateSchedule::Every4Hours,
                            UpdateSchedule::Every6Hours,
                            UpdateSchedule::Every12Hours,
                            UpdateSchedule::Every24Hours,
                        ]
                        .into_iter()
                        .map(|sched| {
                            let v = view.clone();
                            let sched_lbl = match sched {
                                UpdateSchedule::OnStartup => state.t("settings-sched-onstartup"),
                                UpdateSchedule::Every4Hours => state.t("settings-usched-4h"),
                                UpdateSchedule::Every6Hours => state.t("settings-usched-6h"),
                                UpdateSchedule::Every12Hours => state.t("settings-usched-12h"),
                                UpdateSchedule::Every24Hours => state.t("settings-usched-24h"),
                            };
                            filter_chip_with_hint(
                                &format!("upd-sched-{sched:?}"),
                                &sched_lbl,
                                s.update_schedule == sched,
                                None,
                                Some(&state.t("settings-upd-sched-hint")),
                                cx,
                                move |_, cx| {
                                    v.update(cx, |app, cx| {
                                        app.state.settings.update_schedule = sched;
                                        app.state.save_settings();
                                        if app.state.settings.background_scheduler_enabled {
                                            let _ =
                                                altair_pm::sync_background_scheduler(true, sched);
                                        }
                                        app.audit_setting_change(
                                            state.t("settings-check-schedule-label"),
                                            sched.display_label(),
                                        );
                                        cx.notify();
                                    });
                                },
                            )
                        }),
                    ),
            )
            .child(toggle_row(
                "upd-bg-sched",
                &state.t("settings-bg-scheduler"),
                s.background_scheduler_enabled,
                Some(&state.t("settings-bg-scheduler-hint")),
                cx,
                {
                    let v = view.clone();
                    move |c, cx| {
                        v.update(cx, |app, cx| app.set_background_scheduler(c, cx));
                    }
                },
            ))
            .child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .flex_wrap()
                    .child(field_label(&state.t("settings-self-update-label"), cx))
                    .children(
                        [
                            SelfUpdateMode::AutoDownloadPrompt,
                            SelfUpdateMode::Notify,
                            SelfUpdateMode::Manual,
                        ]
                        .into_iter()
                        .map(|mode| {
                            let v = view.clone();
                            let mode_lbl = match mode {
                                SelfUpdateMode::AutoDownloadPrompt => {
                                    state.t("settings-selfupd-auto")
                                }
                                SelfUpdateMode::Notify => state.t("settings-selfupd-notify"),
                                SelfUpdateMode::Manual => state.t("settings-selfupd-manual"),
                            };
                            filter_chip_with_hint(
                                &format!("self-upd-{mode:?}"),
                                &mode_lbl,
                                s.self_update_mode == mode,
                                None,
                                Some(&state.t("settings-self-update-hint")),
                                cx,
                                move |_, cx| {
                                    v.update(cx, |app, cx| {
                                        app.state.settings.self_update_mode = mode;
                                        app.state.save_settings();
                                        app.audit_setting_change(
                                            state.t("settings-self-update-label"),
                                            mode.display_label(),
                                        );
                                        cx.notify();
                                    });
                                },
                            )
                        }),
                    )
                    .child({
                        let v_chk2 = view.clone();
                        Button::new("set-check-altair-update")
                            .outline()
                            .xsmall()
                            .icon(IconName::RefreshCw)
                            .label(state.t("settings-btn-check-altair"))
                            .tooltip(state.t("settings-btn-check-altair-hint"))
                            .on_click(move |_, _, cx| {
                                v_chk2.update(cx, |app, cx| {
                                    app.state.about_changelog_expanded = true;
                                    app.check_for_self_update(true, cx);
                                    app.navigate(Screen::About, cx);
                                });
                            })
                    }),
            )
            .child(toggle_row(
                "gd-gaming",
                &state.t("settings-guard-gaming"),
                s.pause_on_gaming_fullscreen,
                Some(&state.t("settings-guard-gaming-hint")),
                cx,
                {
                    let v = view.clone();
                    move |c, cx| {
                        v.update(cx, |app, cx| {
                            app.state.settings.pause_on_gaming_fullscreen = c;
                            app.state.refresh_guard_status();
                            app.state.save_settings();
                            app.audit_setting_change(
                                "Guard: Gaming/Fullscreen",
                                if c { "Enabled" } else { "Disabled" },
                            );
                            cx.notify();
                        })
                    }
                },
            ))
            .child(toggle_row(
                "gd-metered",
                &state.t("settings-guard-metered"),
                s.pause_on_metered_network,
                Some(&state.t("settings-guard-metered-hint")),
                cx,
                {
                    let v = view.clone();
                    move |c, cx| {
                        v.update(cx, |app, cx| {
                            app.state.settings.pause_on_metered_network = c;
                            app.state.refresh_guard_status();
                            app.state.save_settings();
                            app.audit_setting_change(
                                "Guard: Metered Network",
                                if c { "Enabled" } else { "Disabled" },
                            );
                            cx.notify();
                        })
                    }
                },
            ))
            .child(toggle_row(
                "gd-battery",
                &state.t("settings-guard-battery"),
                s.pause_on_low_battery,
                Some(&state.t("settings-guard-battery-hint")),
                cx,
                {
                    let v = view.clone();
                    move |c, cx| {
                        v.update(cx, |app, cx| {
                            app.state.settings.pause_on_low_battery = c;
                            app.state.refresh_guard_status();
                            app.state.save_settings();
                            app.audit_setting_change(
                                "Guard: Low Battery",
                                if c { "Enabled" } else { "Disabled" },
                            );
                            cx.notify();
                        })
                    }
                },
            ))
            .child(toggle_row(
                "gd-quiet",
                &state.tf(
                    "settings-guard-quiet",
                    &[
                        (
                            "start",
                            altair_core::FluentValue::from(s.quiet_hours_start.as_str()),
                        ),
                        (
                            "end",
                            altair_core::FluentValue::from(s.quiet_hours_end.as_str()),
                        ),
                    ],
                ),
                s.quiet_hours_enabled,
                Some(&state.t("settings-guard-quiet-hint")),
                cx,
                {
                    let v = view.clone();
                    move |c, cx| {
                        v.update(cx, |app, cx| {
                            app.state.settings.quiet_hours_enabled = c;
                            app.state.refresh_guard_status();
                            app.state.save_settings();
                            app.audit_setting_change(
                                "Guard: Quiet Hours",
                                if c { "Enabled" } else { "Disabled" },
                            );
                            cx.notify();
                        })
                    }
                },
            ))
            .child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .flex_wrap()
                    .child(field_label(&state.t("settings-quiet-window-label"), cx))
                    .children(
                        [
                            ("23:00", "08:00", state.t("settings-qh-night")),
                            ("22:00", "07:00", state.t("settings-qh-early")),
                            ("00:00", "06:00", state.t("settings-qh-deep")),
                            ("09:00", "17:00", state.t("settings-qh-work")),
                        ]
                        .into_iter()
                        .map(|(st, en, lbl)| {
                            let v = view.clone();
                            let audit_lbl = lbl.clone();
                            let active = s.quiet_hours_start == st && s.quiet_hours_end == en;
                            filter_chip_with_hint(
                                &format!("qh-{st}-{en}"),
                                &lbl,
                                active,
                                None,
                                Some(&state.t("settings-qh-hint")),
                                cx,
                                move |_, cx| {
                                    v.update(cx, |app, cx| {
                                        app.state.settings.quiet_hours_enabled = true;
                                        app.state.settings.quiet_hours_start = st.to_string();
                                        app.state.settings.quiet_hours_end = en.to_string();
                                        app.state.refresh_guard_status();
                                        app.state.save_settings();
                                        app.audit_setting_change("Quiet Hours Window", &audit_lbl);
                                        cx.notify();
                                    });
                                },
                            )
                        }),
                    ),
            )
            .child(toggle_row(
                "gd-auto-elev",
                &state.t("settings-auto-elevate"),
                s.auto_elevate_admin_packages,
                Some(&state.t("settings-auto-elevate-hint")),
                cx,
                {
                    let v = view.clone();
                    move |c, cx| {
                        v.update(cx, |app, cx| {
                            app.state.settings.auto_elevate_admin_packages = c;
                            app.state.save_settings();
                            app.audit_setting_change(
                                "Auto-Elevate Admin Packages",
                                if c { "Enabled" } else { "Disabled" },
                            );
                            cx.notify();
                        })
                    }
                },
            ))
            .child(toggle_row(
                "gd-self",
                &state.t("settings-skip-self-updaters"),
                s.auto_ignore_self_updaters,
                Some(&state.t("settings-skip-self-updaters-hint")),
                cx,
                {
                    let v = view.clone();
                    move |c, cx| {
                        v.update(cx, |app, cx| {
                            app.state.settings.auto_ignore_self_updaters = c;
                            app.state.save_settings();
                            app.sync_tray_status();
                            app.audit_setting_change(
                                "Skip Self-Updating Apps",
                                if c { "Enabled" } else { "Disabled" },
                            );
                            cx.notify();
                        })
                    }
                },
            ))
            .child(toggle_row(
                "gd-edge",
                &state.t("settings-check-edge-updates"),
                s.check_edge_updates,
                Some(&state.t("settings-check-edge-updates-hint")),
                cx,
                {
                    let v = view.clone();
                    move |c, cx| {
                        v.update(cx, |app, cx| {
                            app.state.settings.check_edge_updates = c;
                            app.state.save_settings();
                            app.audit_setting_change(
                                "Check Microsoft Edge Updates",
                                if c { "Enabled" } else { "Disabled" },
                            );
                            app.refresh_installed_inventory(true, cx);
                            cx.notify();
                        })
                    }
                },
            ))
            .child(
                div()
                    .mt_1()
                    .p_3()
                    .rounded(px(8.0))
                    .bg(cx.theme().secondary)
                    .child(
                        h_flex()
                            .justify_between()
                            .items_center()
                            .flex_wrap()
                            .gap_2()
                            .child(
                                h_flex()
                                    .gap_1p5()
                                    .items_center()
                                    .flex_wrap()
                                    .child(badge_pill(
                                        &if g.is_clear() {
                                            state.t("settings-guards-clear")
                                        } else {
                                            state.tf(
                                                "settings-guards-paused",
                                                &[(
                                                    "reasons",
                                                    altair_core::FluentValue::from(
                                                        g.summary_reasons(),
                                                    ),
                                                )],
                                            )
                                        },
                                        if g.is_clear() {
                                            cx.theme().accent
                                        } else {
                                            cx.theme().warning
                                        },
                                        if g.is_clear() {
                                            cx.theme().accent.opacity(0.14)
                                        } else {
                                            cx.theme().warning.opacity(0.16)
                                        },
                                    ))
                                    .child(badge_pill(
                                        &power_lbl,
                                        cx.theme().muted_foreground,
                                        cx.theme().popover,
                                    ))
                                    .child(badge_pill(
                                        &net_lbl,
                                        cx.theme().muted_foreground,
                                        cx.theme().popover,
                                    ))
                                    .child(badge_pill(
                                        &fs_lbl,
                                        cx.theme().muted_foreground,
                                        cx.theme().popover,
                                    )),
                            )
                            .child(
                                Button::new("set-recheck-guards")
                                    .ghost()
                                    .xsmall()
                                    .icon(IconName::RefreshCw)
                                    .label(state.t("settings-recheck-now"))
                                    .tooltip(state.t("settings-recheck-now-hint"))
                                    .on_click(move |_, _, cx| {
                                        v_chk.update(cx, |app, cx| {
                                            app.recheck_guards_and_processes(cx);
                                        });
                                    }),
                            ),
                    ),
            ),
        cx,
    ))
}
