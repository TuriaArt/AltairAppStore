use crate::app::AltairApp;
use crate::components::{badge_pill, filter_chip_with_hint};
use crate::state::{Screen, ShortcutAction};
use crate::toasts::ToastLevel;
use altair_core::{KeyboardShortcuts, QueueAutoClearScope};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{ActiveTheme as _, Icon, Sizable as _, StyledExt as _, h_flex, v_flex};
use gpui_kit::*;

use super::{field_label, settings_section, shortcut_row, toggle_row};

pub(super) fn render_logs_queue_tab(
    app_root: &AltairApp,
    view: Entity<AltairApp>,
    cx: &App,
) -> Div {
    let state = &app_root.state;
    let s = &state.settings;
    let v_open_logs = view.clone();
    let v_exp_logs = view.clone();
    let v_clr_logs = view.clone();
    let v_clr_q = view.clone();
    let v_diag_cp = view.clone();
    let logs_dir = state.paths.logs_dir();

    v_flex()
        .gap_4()
        .w_full()
        .child(
            div()
                .p_3p5()
                .rounded(px(10.0))
                .bg(cx.theme().primary.opacity(0.08))
                .border_1()
                .border_color(cx.theme().primary.opacity(0.35))
                .child(
                    h_flex()
                        .gap_3()
                        .items_start()
                        .child(
                            Icon::new(IconName::ShieldCheck)
                                .small()
                                .text_color(cx.theme().primary),
                        )
                        .child(
                            v_flex()
                                .flex_1()
                                .min_w_0()
                                .gap_1()
                                .child(
                                    h_flex()
                                        .gap_2()
                                        .items_center()
                                        .flex_wrap()
                                        .child(
                                            div()
                                                .text_xs()
                                                .font_semibold()
                                                .text_color(cx.theme().foreground)
                                                .child(state.t("settings-privacy-title")),
                                        )
                                        .child(badge_pill(
                                            &state.t("settings-privacy-badge"),
                                            cx.theme().success,
                                            cx.theme().success.opacity(0.16),
                                        )),
                                )
                                .child(
                                    div()
                                        .w_full()
                                        .min_w_0()
                                        .text_xs()
                                        .text_color(cx.theme().muted_foreground)
                                        .child(state.t("settings-privacy-desc")),
                                ),
                        ),
                ),
        )
        .child(settings_section(
            &state.t("settings-queue-section"),
            v_flex()
                .gap_3()
                .child(toggle_row(
                    "q-always-show-term",
                    &state.t("settings-always-show-terminal"),
                    s.always_show_queue_terminal,
                    Some(&state.t("settings-always-show-terminal-hint")),
                    cx,
                    {
                        let v = view.clone();
                        move |enabled, cx| {
                            v.update(cx, |app, cx| {
                                app.state.settings.always_show_queue_terminal = enabled;
                                app.state.terminal_drawer_open = enabled;
                                app.state.save_settings();
                                app.audit_setting_change(
                                    "Always Show Queue Terminal",
                                    if enabled { "Enabled" } else { "Disabled" },
                                );
                                cx.notify();
                            });
                        }
                    },
                ))
                .child(
                    div()
                        .text_xs()
                        .text_color(cx.theme().muted_foreground)
                        .child(state.t("settings-queue-autoremove-desc")),
                )
                .child(
                    h_flex()
                        .gap_2()
                        .items_center()
                        .flex_wrap()
                        .child(field_label(&state.t("settings-auto-remove-label"), cx))
                        .children(
                            [
                                (0u32, state.t("settings-q-autoclr-off")),
                                (5, state.t("settings-q-autoclr-5m")),
                                (15, state.t("settings-q-autoclr-15m")),
                                (30, state.t("settings-q-autoclr-30m")),
                                (60, state.t("settings-q-autoclr-1h")),
                                (1440, state.t("settings-q-autoclr-24h")),
                            ]
                            .into_iter()
                            .map(|(mins, lbl)| {
                                let v = view.clone();
                                let audit_lbl = lbl.clone();
                                filter_chip_with_hint(
                                    &format!("q-autoclr-{mins}"),
                                    &lbl,
                                    s.queue_auto_clear_minutes == mins,
                                    None,
                                    Some(&state.t("settings-q-autoclr-hint")),
                                    cx,
                                    move |_, cx| {
                                        v.update(cx, |app, cx| {
                                            app.state.settings.queue_auto_clear_minutes = mins;
                                            app.state.save_settings();
                                            app.audit_setting_change(
                                                "Queue Auto-Remove Interval",
                                                &audit_lbl,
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
                        .child(field_label(&state.t("settings-removal-scope-label"), cx))
                        .children(
                            [
                                QueueAutoClearScope::CompletedOnly,
                                QueueAutoClearScope::AllFinished,
                            ]
                            .into_iter()
                            .map(|scope| {
                                let v = view.clone();
                                let scope_lbl = match scope {
                                    QueueAutoClearScope::CompletedOnly => {
                                        state.t("settings-q-scope-completed")
                                    }
                                    QueueAutoClearScope::AllFinished => {
                                        state.t("settings-q-scope-all")
                                    }
                                };
                                filter_chip_with_hint(
                                    &format!("q-clrscope-{scope:?}"),
                                    &scope_lbl,
                                    s.queue_auto_clear_scope == scope,
                                    None,
                                    Some(&state.t("settings-q-clrscope-hint")),
                                    cx,
                                    move |_, cx| {
                                        v.update(cx, |app, cx| {
                                            app.state.settings.queue_auto_clear_scope = scope;
                                            app.state.save_settings();
                                            app.audit_setting_change(
                                                "Queue Auto-Remove Scope",
                                                scope.display_label(),
                                            );
                                            cx.notify();
                                        });
                                    },
                                )
                            }),
                        )
                        .child(
                            Button::new("set-q-clear-now")
                                .outline()
                                .small()
                                .icon(IconName::Trash)
                                .label(state.t("settings-btn-clear-queue-now"))
                                .tooltip(state.t("settings-btn-clear-queue-now-hint"))
                                .on_click(move |_, _, cx| {
                                    v_clr_q.update(cx, |app, cx| {
                                        app.state.queue.retain(|t| t.status.is_active());
                                        cx.notify();
                                    });
                                }),
                        ),
                ),
            cx,
        ))
        .child(settings_section(
            &state.t("settings-audit-section"),
            v_flex()
                .gap_3()
                .child({
                    let audit_path = state.paths.audit_log_path().display().to_string();
                    div()
                        .text_xs()
                        .text_color(cx.theme().muted_foreground)
                        .child(state.tf(
                            "settings-audit-summary",
                            &[
                                (
                                    "count",
                                    altair_core::FluentValue::from(state.audit_logs.len() as i64),
                                ),
                                ("path", altair_core::FluentValue::from(audit_path.as_str())),
                            ],
                        ))
                })
                .child(
                    h_flex()
                        .gap_2()
                        .items_center()
                        .flex_wrap()
                        .child(field_label(&state.t("settings-audit-retention-label"), cx))
                        .children(
                            [
                                (0u16, state.t("settings-days-manual")),
                                (3, state.t("settings-days-3")),
                                (7, state.t("settings-days-7")),
                                (15, state.t("settings-days-15")),
                                (30, state.t("settings-days-30")),
                            ]
                            .into_iter()
                            .map(|(days, lbl)| {
                                let v = view.clone();
                                filter_chip_with_hint(
                                    &format!("audit-ret-{days}"),
                                    &lbl,
                                    s.audit_log_retention_days == days,
                                    None,
                                    Some(&state.t("settings-audit-retention-hint")),
                                    cx,
                                    move |_, cx| {
                                        v.update(cx, |app, cx| {
                                            app.set_audit_log_retention_days(days, cx);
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
                        .child(field_label(&state.t("settings-diagnostic-logs-label"), cx))
                        .children(
                            [
                                (0u16, state.t("settings-days-manual")),
                                (7, state.t("settings-days-7")),
                                (14, state.t("settings-days-14-rec")),
                                (30, state.t("settings-days-30")),
                            ]
                            .into_iter()
                            .map(|(days, lbl)| {
                                let v = view.clone();
                                filter_chip_with_hint(
                                    &format!("diag-ret-{days}"),
                                    &lbl,
                                    s.diagnostic_log_retention_days == days,
                                    None,
                                    Some(&state.t("settings-diag-retention-hint")),
                                    cx,
                                    move |_, cx| {
                                        v.update(cx, |app, cx| {
                                            app.set_diagnostic_log_retention_days(days, cx);
                                        });
                                    },
                                )
                            }),
                        ),
                )
                .child(
                    h_flex()
                        .gap_2()
                        .flex_wrap()
                        .child(
                            Button::new("set-open-logs")
                                .primary()
                                .small()
                                .icon(IconName::ScrollText)
                                .label(state.t("settings-btn-open-logs-page"))
                                .tooltip(state.t("settings-btn-open-logs-page-hint"))
                                .on_click(move |_, _, cx| {
                                    v_open_logs.update(cx, |app, cx| {
                                        app.navigate(Screen::Logs, cx);
                                    });
                                }),
                        )
                        .child(
                            Button::new("set-export-logs")
                                .outline()
                                .small()
                                .icon(IconName::Download)
                                .label(state.t("settings-btn-export-audit"))
                                .tooltip(state.t("settings-btn-export-audit-hint"))
                                .on_click(move |_, window, cx| {
                                    v_exp_logs.update(cx, |app, cx| app.export_audit_logs(window, cx));
                                }),
                        )
                        .child(
                            Button::new("set-copy-diag")
                                .outline()
                                .small()
                                .icon(IconName::Copy)
                                .label(state.t("settings-btn-copy-diagnostics"))
                                .tooltip(state.t("settings-btn-copy-diag-hint"))
                                .on_click({
                                    let copied_msg = state.t("settings-diag-copied");
                                    move |_, _, cx| {
                                        v_diag_cp.update(cx, |app, cx| {
                                            let diag = app.state.build_diagnostic_summary();
                                            cx.write_to_clipboard(ClipboardItem::new_string(diag));
                                            app.push_toast(
                                                None,
                                                copied_msg.clone(),
                                                Some(ToastLevel::Success),
                                                cx,
                                            );
                                        });
                                    }
                                }),
                        )
                        .child(
                            Button::new("set-open-logs-dir")
                                .outline()
                                .small()
                                .icon(IconName::FolderOpen)
                                .label(state.t("settings-btn-open-logs-folder"))
                                .tooltip(state.t("settings-btn-open-logs-folder-hint"))
                                .on_click(move |_, _, cx| {
                                    let _ = std::fs::create_dir_all(&logs_dir);
                                    cx.open_with_system(&logs_dir);
                                }),
                        )
                        .child(
                            Button::new("set-clear-logs")
                                .danger()
                                .outline()
                                .small()
                                .icon(IconName::Trash)
                                .label(state.t("settings-btn-clear-audit"))
                                .tooltip(state.t("settings-btn-clear-audit-hint"))
                                .on_click(move |_, _, cx| {
                                    v_clr_logs.update(cx, |app, cx| app.clear_audit_logs(cx));
                                }),
                        ),
                ),
            cx,
        ))
}

pub(super) fn render_shortcuts_tab(app_root: &AltairApp, view: Entity<AltairApp>, cx: &App) -> Div {
    let state = &app_root.state;
    let s = &state.settings;

    v_flex()
        .gap_4()
        .w_full()
        .child(settings_section(
            &state.t("settings-shortcuts-section"),
            v_flex()
                .gap_3()
                .child(
                    div()
                        .text_xs()
                        .text_color(cx.theme().muted_foreground)
                        .child(state.t("settings-shortcuts-hint")),
                )
                .child(shortcut_row(
                    &state.t("settings-shortcut-sidebar"),
                    ShortcutAction::ToggleSidebar,
                    &s.shortcuts.toggle_sidebar,
                    state.capturing_shortcut,
                    view.clone(),
                    cx,
                ))
                .child(shortcut_row(
                    &state.t("settings-shortcut-refresh"),
                    ShortcutAction::Refresh,
                    &s.shortcuts.refresh,
                    state.capturing_shortcut,
                    view.clone(),
                    cx,
                ))
                .child(shortcut_row(
                    &state.t("settings-shortcut-palette"),
                    ShortcutAction::CommandPalette,
                    &s.shortcuts.command_palette,
                    state.capturing_shortcut,
                    view.clone(),
                    cx,
                ))
                .child(shortcut_row(
                    &state.t("settings-shortcut-search"),
                    ShortcutAction::FocusSearch,
                    &s.shortcuts.focus_search,
                    state.capturing_shortcut,
                    view.clone(),
                    cx,
                ))
                .child({
                    let v_reset = view.clone();
                    h_flex().justify_end().child(
                        Button::new("sc-reset")
                            .outline()
                            .small()
                            .label(state.t("settings-btn-reset-shortcuts"))
                            .tooltip(state.t("settings-btn-reset-shortcuts-hint"))
                            .on_click(move |_, _, cx| {
                                v_reset.update(cx, |app, cx| {
                                    app.state.settings.shortcuts = KeyboardShortcuts::default();
                                    app.state.capturing_shortcut = None;
                                    app.state.save_settings();
                                    app.audit_setting_change(
                                        "Keyboard Shortcuts",
                                        "Reset to Defaults",
                                    );
                                    cx.notify();
                                });
                            }),
                    )
                }),
            cx,
        ))
        .child(settings_section(
            &state.t("settings-screen-nav-section"),
            v_flex()
                .gap_2()
                .child(
                    div()
                        .text_xs()
                        .text_color(cx.theme().muted_foreground)
                        .child(state.t("settings-screen-nav-hint")),
                )
                .child(
                    div()
                        .grid()
                        .grid_cols(2)
                        .gap_2()
                        .children(
                            [
                                ("Ctrl+1", state.t("settings-screen-nav-discover")),
                                ("Ctrl+2", state.t("settings-screen-nav-browse")),
                                ("Ctrl+3", state.t("settings-screen-nav-packs")),
                                ("Ctrl+4", state.t("settings-screen-nav-library")),
                                ("Ctrl+5", state.t("settings-screen-nav-startup")),
                                ("Ctrl+6", state.t("settings-screen-nav-updates")),
                                ("Ctrl+7", state.t("settings-screen-nav-queue")),
                                ("Ctrl+8", state.t("settings-screen-nav-settings")),
                                ("Ctrl+9", state.t("settings-screen-nav-support")),
                                ("Ctrl+0", state.t("settings-screen-nav-about")),
                                ("Ctrl+L", state.t("settings-screen-nav-logs")),
                                ("Esc", state.t("settings-screen-nav-back")),
                            ]
                            .into_iter()
                            .map(|(keys, desc)| {
                                h_flex()
                                    .justify_between()
                                    .items_center()
                                    .px_2p5()
                                    .py_1p5()
                                    .rounded(px(6.0))
                                    .bg(cx.theme().secondary.opacity(0.65))
                                    .border_1()
                                    .border_color(cx.theme().border)
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(cx.theme().foreground)
                                            .child(desc),
                                    )
                                    .child(
                                        div()
                                            .px_2()
                                            .py_0p5()
                                            .rounded(px(4.0))
                                            .bg(cx.theme().background)
                                            .border_1()
                                            .border_color(cx.theme().border)
                                            .text_xs()
                                            .font_medium()
                                            .text_color(cx.theme().foreground)
                                            .child(keys),
                                    )
                            }),
                        ),
                ),
            cx,
        ))
        .child(settings_section(
            &state.t("settings-cli-section"),
            render_headless_cli_card(app_root, view, cx),
            cx,
        ))
}

fn render_headless_cli_card(app_root: &AltairApp, view: Entity<AltairApp>, cx: &App) -> Div {
    let state = &app_root.state;
    let on_path = state.cli_on_windows_path;
    let dir_label = if state.cli_install_dir.is_empty() {
        state.t("settings-cli-resolving")
    } else {
        state.cli_install_dir.clone()
    };
    let v_path = view.clone();
    let v_recheck = view.clone();

    let examples = [
        (
            "cli-ui",
            state.t("settings-cli-ui-title"),
            "altair ui",
            state.t("settings-cli-ui-desc"),
        ),
        (
            "cli-check",
            state.t("settings-cli-check-title"),
            "altair check",
            state.t("settings-cli-check-desc"),
        ),
        (
            "cli-sync",
            state.t("settings-cli-sync-title"),
            "altair sync",
            state.t("settings-cli-sync-desc"),
        ),
        (
            "cli-update",
            state.t("settings-cli-update-title"),
            "altair update --all",
            state.t("settings-cli-update-desc"),
        ),
        (
            "cli-export-json",
            state.t("settings-cli-export-json-title"),
            "altair export --format winget-json --out apps.json",
            state.t("settings-cli-export-json-desc"),
        ),
        (
            "cli-export-ps1",
            state.t("settings-cli-export-ps1-title"),
            "altair export --format ps1 --out setup.ps1",
            state.t("settings-cli-export-ps1-desc"),
        ),
    ];

    v_flex()
        .gap_3()
        .w_full()
        .child(
            div()
                .p_3()
                .rounded(px(8.0))
                .bg(cx.theme().secondary)
                .border_1()
                .border_color(cx.theme().border)
                .child(
                    h_flex()
                        .justify_between()
                        .items_center()
                        .gap_3()
                        .child(
                            v_flex()
                                .flex_1()
                                .min_w_0()
                                .gap_1()
                                .child(
                                    h_flex()
                                        .gap_2()
                                        .items_center()
                                        .flex_wrap()
                                        .child(
                                            div()
                                                .text_xs()
                                                .font_semibold()
                                                .text_color(cx.theme().foreground)
                                                .child(state.t("settings-path-title")),
                                        )
                                        .child(if on_path {
                                            badge_pill(
                                                &state.t("settings-path-registered"),
                                                cx.theme().primary_foreground,
                                                cx.theme().success,
                                            )
                                        } else {
                                            badge_pill(
                                                &state.t("settings-path-not-registered"),
                                                cx.theme().primary_foreground,
                                                cx.theme().warning,
                                            )
                                        }),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(cx.theme().muted_foreground)
                                        .child(state.tf(
                                            "settings-path-folder",
                                            &[(
                                                "dir",
                                                altair_core::FluentValue::from(dir_label.as_str()),
                                            )],
                                        )),
                                ),
                        )
                        .child(
                            h_flex()
                                .gap_2()
                                .child(
                                    Button::new("cli-path-recheck")
                                        .ghost()
                                        .xsmall()
                                        .icon(IconName::RefreshCw)
                                        .tooltip(state.t("settings-path-recheck-hint"))
                                        .on_click(move |_, _, cx| {
                                            v_recheck.update(cx, |app, cx| {
                                                app.refresh_cli_path_status(cx);
                                            });
                                        }),
                                )
                                .child(if on_path {
                                    Button::new("cli-path-toggle")
                                        .outline()
                                        .xsmall()
                                        .label(state.t("settings-btn-remove-path"))
                                        .tooltip(state.t("settings-btn-remove-path-hint"))
                                        .on_click(move |_, _, cx| {
                                            v_path.update(cx, |app, cx| {
                                                app.toggle_cli_windows_path(cx);
                                            });
                                        })
                                } else {
                                    Button::new("cli-path-toggle")
                                        .primary()
                                        .xsmall()
                                        .label(state.t("settings-btn-add-path"))
                                        .tooltip(state.t("settings-btn-add-path-hint"))
                                        .on_click(move |_, _, cx| {
                                            v_path.update(cx, |app, cx| {
                                                app.toggle_cli_windows_path(cx);
                                            });
                                        })
                                }),
                        ),
                ),
        )
        .child(
            div()
                .text_xs()
                .text_color(cx.theme().muted_foreground)
                .child(state.t("settings-cli-run-hint")),
        )
        .children(examples.into_iter().map(|(id, title, cmd, desc)| {
            let v_copy = view.clone();
            let cmd_str = cmd.to_string();
            let copied_msg = state.tf(
                "settings-cli-copied",
                &[("cmd", altair_core::FluentValue::from(cmd))],
            );
            div()
                .px_3()
                .py_2()
                .rounded(px(8.0))
                .bg(cx.theme().secondary)
                .border_1()
                .border_color(cx.theme().border)
                .child(
                    h_flex()
                        .justify_between()
                        .items_center()
                        .gap_3()
                        .child(
                            v_flex()
                                .flex_1()
                                .min_w_0()
                                .gap_0p5()
                                .child(
                                    h_flex()
                                        .gap_2()
                                        .items_center()
                                        .flex_wrap()
                                        .child(
                                            div()
                                                .text_xs()
                                                .font_semibold()
                                                .text_color(cx.theme().foreground)
                                                .child(title),
                                        )
                                        .child(
                                            div()
                                                .px_2()
                                                .py_0p5()
                                                .rounded(px(5.0))
                                                .bg(cx.theme().popover)
                                                .text_xs()
                                                .text_color(cx.theme().primary)
                                                .child(cmd),
                                        ),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(cx.theme().muted_foreground)
                                        .child(desc),
                                ),
                        )
                        .child(
                            Button::new(id)
                                .outline()
                                .xsmall()
                                .icon(IconName::Copy)
                                .label(state.t("settings-btn-copy"))
                                .tooltip(state.t("settings-btn-copy-hint"))
                                .on_click(move |_, _, cx| {
                                    cx.write_to_clipboard(ClipboardItem::new_string(
                                        cmd_str.clone(),
                                    ));
                                    v_copy.update(cx, |app, cx| {
                                        app.push_toast(
                                            None,
                                            copied_msg.clone(),
                                            Some(ToastLevel::Success),
                                            cx,
                                        );
                                    });
                                }),
                        ),
                )
        }))
        .child(
            div()
                .text_xs()
                .text_color(cx.theme().muted_foreground)
                .child(state.t("settings-cli-flags-hint")),
        )
}
