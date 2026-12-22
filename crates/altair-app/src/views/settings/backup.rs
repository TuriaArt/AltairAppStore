use crate::app::AltairApp;
use crate::components::{
    EmptyState, EmptyStateTone, EmptyStateVariant, badge_pill, filter_chip_with_hint,
};
use altair_core::{BackupFormat, BackupSchedule};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::Input;
use gpui_kit::component::{
    ActiveTheme as _, Disableable as _, Sizable as _, StyledExt as _, h_flex, v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use super::{field_label, settings_section, toggle_row};

pub(super) fn render_backup_tab(app_root: &AltairApp, view: Entity<AltairApp>, cx: &App) -> Div {
    v_flex()
        .gap_4()
        .w_full()
        .child(render_app_settings_backup_section(
            app_root,
            view.clone(),
            cx,
        ))
        .child(render_backup_section(app_root, view, cx))
}

#[inline(never)]
fn render_app_settings_backup_section(
    app_root: &AltairApp,
    view: Entity<AltairApp>,
    cx: &App,
) -> AnyElement {
    let state = &app_root.state;
    let cfg_path = state.paths.config_path().display().to_string();
    let v_backup = view.clone();
    let v_export = view.clone();
    let v_import = view.clone();
    let v_open = view;
    settings_section(
        &state.t("settings-cfg-backup-section"),
        v_flex()
            .gap_3()
            .child(
                div()
                    .text_xs()
                    .text_color(cx.theme().muted_foreground)
                    .child(state.t("settings-cfg-backup-desc")),
            )
            .child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .flex_wrap()
                    .child(badge_pill(
                        &state.tf(
                            "settings-cfg-badge",
                            &[("path", altair_core::FluentValue::from(cfg_path.as_str()))],
                        ),
                        cx.theme().muted_foreground,
                        cx.theme().secondary,
                    ))
                    .child(badge_pill(
                        &if state.paths.is_portable {
                            state.t("settings-profile-portable")
                        } else {
                            state.t("settings-profile-standard")
                        },
                        cx.theme().accent,
                        cx.theme().accent.opacity(0.14),
                    )),
            )
            .child(
                h_flex()
                    .gap_2()
                    .flex_wrap()
                    .child(
                        Button::new("set-cfg-backup-now")
                            .primary()
                            .small()
                            .icon(IconName::Archive)
                            .label(state.t("settings-btn-backup-now"))
                            .tooltip(state.t("settings-btn-backup-now-hint"))
                            .on_click(move |_, _, cx| {
                                v_backup.update(cx, |app, cx| {
                                    app.backup_settings_now(cx);
                                });
                            }),
                    )
                    .child(
                        Button::new("set-cfg-export")
                            .outline()
                            .small()
                            .icon(IconName::Download)
                            .label(state.t("settings-btn-export-settings"))
                            .tooltip(state.t("settings-btn-export-settings-hint"))
                            .on_click(move |_, window, cx| {
                                v_export.update(cx, |app, cx| {
                                    app.export_settings_file(window, cx);
                                });
                            }),
                    )
                    .child(
                        Button::new("set-cfg-import")
                            .outline()
                            .small()
                            .icon(IconName::Upload)
                            .label(state.t("settings-btn-import-settings"))
                            .tooltip(state.t("settings-btn-import-settings-hint"))
                            .on_click(move |_, window, cx| {
                                v_import.update(cx, |app, cx| {
                                    app.import_settings_file(window, cx);
                                });
                            }),
                    )
                    .child(
                        Button::new("set-cfg-open-folder")
                            .outline()
                            .small()
                            .icon(IconName::FolderOpen)
                            .label(state.t("settings-btn-open-backups"))
                            .tooltip(state.t("settings-btn-open-backups-hint"))
                            .on_click(move |_, _, cx| {
                                v_open.update(cx, |app, cx| {
                                    app.open_backup_directory(cx);
                                });
                            }),
                    ),
            ),
        cx,
    )
    .into_any_element()
}

#[inline(never)]
fn render_backup_section(app_root: &AltairApp, view: Entity<AltairApp>, cx: &App) -> AnyElement {
    let state = &app_root.state;
    let s = &state.settings;
    let v_b_now = view.clone();
    let v_b_gist = view.clone();
    let v_b_browser = view.clone();
    let v_b_open = view.clone();
    let v_b_verify = view.clone();
    let v_b_restore = view.clone();
    let last_backup_lbl = s
        .backup_last_run_utc
        .as_deref()
        .map(|ts| {
            let short: String = ts.chars().take(19).collect();
            state.tf(
                "settings-last-backup",
                &[("time", altair_core::FluentValue::from(short.as_str()))],
            )
        })
        .unwrap_or_else(|| state.t("settings-no-backup-yet"));

    let retention_note = if s.backup_append_timestamp && s.backup_retention_count > 0 {
        state.tf(
            "settings-retention-policy",
            &[(
                "keep",
                altair_core::FluentValue::from(i64::from(s.backup_retention_count)),
            )],
        )
    } else if !s.backup_append_timestamp {
        state.t("settings-retention-single")
    } else {
        state.t("settings-retention-unlimited")
    };

    settings_section(
        &state.t("settings-bkp-section"),
        v_flex()
            .gap_3()
            .child(
                div()
                    .text_xs()
                    .text_color(cx.theme().muted_foreground)
                    .child(state.t("settings-bkp-desc")),
            )
            .child(toggle_row(
                "backup-enabled",
                &state.t("settings-backup-enabled"),
                s.backup_enabled,
                Some(&state.t("settings-backup-enabled-hint")),
                cx,
                {
                    let v = view.clone();
                    move |enabled, cx| {
                        v.update(cx, |app, cx| {
                            app.state.settings.backup_enabled = enabled;
                            app.state.save_settings();
                            app.audit_setting_change(
                                "Scheduled Package Backup",
                                if enabled { "Enabled" } else { "Disabled" },
                            );
                            if enabled {
                                app.maybe_run_scheduled_backup(cx);
                            }
                            cx.notify();
                        });
                    }
                },
            ))
            .child(render_backup_selectors(app_root, view.clone(), cx))
            .child(
                h_flex()
                    .gap_2()
                    .p_2p5()
                    .items_center()
                    .rounded(px(8.0))
                    .bg(cx.theme().secondary.opacity(0.65))
                    .border_1()
                    .border_color(cx.theme().border)
                    .child(
                        gpui_kit::component::Icon::new(IconName::Info)
                            .small()
                            .text_color(cx.theme().accent),
                    )
                    .child(
                        div()
                            .flex_1()
                            .text_xs()
                            .text_color(cx.theme().muted_foreground)
                            .child(retention_note),
                    ),
            )
            .child(toggle_row(
                "backup-timestamp",
                &state.t("settings-backup-timestamp"),
                s.backup_append_timestamp,
                Some(&state.t("settings-backup-timestamp-hint")),
                cx,
                {
                    let v = view.clone();
                    move |enabled, cx| {
                        v.update(cx, |app, cx| {
                            app.state.settings.backup_append_timestamp = enabled;
                            app.state.save_settings();
                            cx.notify();
                        });
                    }
                },
            ))
            .child(toggle_row(
                "backup-prefs",
                &state.t("settings-backup-prefs"),
                s.backup_include_preferences,
                Some(&state.t("settings-backup-prefs-hint")),
                cx,
                {
                    let v = view.clone();
                    move |enabled, cx| {
                        v.update(cx, |app, cx| {
                            app.state.settings.backup_include_preferences = enabled;
                            app.state.save_settings();
                            cx.notify();
                        });
                    }
                },
            ))
            .child(toggle_row(
                "backup-gist",
                &state.t("settings-backup-gist"),
                s.backup_gist_enabled,
                Some(&state.t("settings-backup-gist-hint")),
                cx,
                {
                    let v = view.clone();
                    move |enabled, cx| {
                        v.update(cx, |app, cx| {
                            app.state.settings.backup_gist_enabled = enabled;
                            app.state.save_settings();
                            app.audit_setting_change(
                                "Secret GitHub Gist Backup",
                                if enabled { "Enabled" } else { "Disabled" },
                            );
                            cx.notify();
                        });
                    }
                },
            ))
            .child({
                let gist_pat_configured = state.backup_gist_token_configured;
                let v_save_gist = view.clone();
                let v_clear_gist = view.clone();
                div()
                    .p_3()
                    .rounded(px(10.0))
                    .bg(cx.theme().secondary)
                    .border_1()
                    .border_color(cx.theme().border)
                    .child(
                        v_flex()
                            .gap_2()
                            .child(
                                h_flex()
                                    .justify_between()
                                    .items_center()
                                    .flex_wrap()
                                    .gap_2()
                                    .child(
                                        h_flex()
                                            .gap_2()
                                            .items_center()
                                            .child(
                                                gpui_kit::component::Icon::new(IconName::Github)
                                                    .small(),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .font_semibold()
                                                    .text_color(cx.theme().foreground)
                                                    .child(state.t("settings-gist-token-title")),
                                            )
                                            .child(badge_pill(
                                                &if gist_pat_configured {
                                                    state.t("settings-gist-saved")
                                                } else {
                                                    state.t("settings-gist-not-set")
                                                },
                                                if gist_pat_configured {
                                                    cx.theme().success
                                                } else {
                                                    cx.theme().muted_foreground
                                                },
                                                if gist_pat_configured {
                                                    cx.theme().success.opacity(0.16)
                                                } else {
                                                    cx.theme().popover
                                                },
                                            )),
                                    ),
                            )
                            .child(
                                div()
                                    .text_xs()
                                        .text_color(cx.theme().muted_foreground)
                                        .child(state.t("settings-gist-note")),
                            )
                            .child(
                                h_flex()
                                    .gap_2()
                                    .items_center()
                                    .flex_wrap()
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w(px(240.0))
                                            .child(Input::new(&app_root.backup_gist_pat_input).small()),
                                    )
                                    .child(
                                        Button::new("bkp-gist-pat-create")
                                            .outline()
                                            .small()
                                            .icon(IconName::ExternalLink)
                                            .label(state.t("settings-btn-create-gist-token"))
                                            .tooltip(state.t("settings-btn-create-gist-token-hint"))
                                            .on_click(|_, _, cx| {
                                                cx.open_url("https://github.com/settings/tokens/new?scopes=gist&description=Altair%20App%20Store%20Backup");
                                            }),
                                    )
                                    .child(
                                        Button::new("bkp-gist-pat-save")
                                            .primary()
                                            .small()
                                            .icon(IconName::ShieldCheck)
                                            .label(if gist_pat_configured {
                                                state.t("settings-btn-update-token")
                                            } else {
                                                state.t("settings-btn-save-gist-token")
                                            })
                                            .on_click(move |_, window, cx| {
                                                v_save_gist.update(cx, |app, cx| {
                                                    app.save_backup_gist_pat(window, cx);
                                                });
                                            }),
                                    )
                                    .when(gist_pat_configured, |row| {
                                        row.child(
                                            Button::new("bkp-gist-pat-clear")
                                                .danger()
                                                .small()
                                                .icon(IconName::Trash)
                                                .label(state.t("settings-btn-remove-token"))
                                                .on_click(move |_, window, cx| {
                                                    v_clear_gist.update(cx, |app, cx| {
                                                        app.clear_backup_gist_pat(window, cx);
                                                    });
                                                }),
                                        )
                                    }),
                            ),
                    )
            })
            .child(render_backup_paths_box(app_root, view.clone(), cx))
            .when(s.backup_last_run_utc.is_none(), |this| {
                let v_b_first = view.clone();
                this.child(
                    EmptyState::new(
                        "bkp-empty-first",
                        IconName::Archive,
                        state.t("empty-backup-title"),
                        state.t("empty-backup-desc"),
                    )
                    .variant(EmptyStateVariant::Compact)
                    .tone(EmptyStateTone::Primary)
                    .reduced_motion(state.effective_reduced_motion())
                    .action(
                        Button::new("bkp-empty-run-now")
                            .primary()
                            .small()
                            .icon(IconName::Download)
                            .loading(state.backing_up_now)
                            .disabled(state.backing_up_now)
                            .label(state.t("empty-backup-cta"))
                            .on_click(move |_, _, cx| {
                                v_b_first.update(cx, |app, cx| {
                                    app.run_backup_now(true, true, cx);
                                });
                            }),
                    )
                    .render(cx),
                )
            })
            .child(
                h_flex()
                    .justify_between()
                    .items_center()
                    .flex_wrap()
                    .gap_2()
                    .child(
                        h_flex()
                            .gap_1p5()
                            .flex_wrap()
                            .child(badge_pill(
                                &state.tf(
                                    "settings-local-badge",
                                    &[(
                                        "label",
                                        altair_core::FluentValue::from(last_backup_lbl.as_str()),
                                    )],
                                ),
                                cx.theme().muted_foreground,
                                cx.theme().secondary,
                            ))
                            .child(badge_pill(
                                &if state.backup_gist_token_configured {
                                    state.t("settings-gist-ready")
                                } else {
                                    state.t("settings-gist-local-only")
                                },
                                if state.backup_gist_token_configured {
                                    cx.theme().success
                                } else {
                                    cx.theme().muted_foreground
                                },
                                if state.backup_gist_token_configured {
                                    cx.theme().success.opacity(0.14)
                                } else {
                                    cx.theme().secondary
                                },
                            ))
                            .when_some(s.backup_gist_id.as_deref(), |row, gid| {
                                let gid_open = gid.to_string();
                                row.child(badge_pill(
                                    &state.tf(
                                        "settings-gist-badge",
                                        &[("id", altair_core::FluentValue::from(gid))],
                                    ),
                                    cx.theme().accent,
                                    cx.theme().accent.opacity(0.14),
                                ))
                                .child(
                                    Button::new("bkp-open-saved-gist")
                                        .outline()
                                        .xsmall()
                                        .icon(IconName::ExternalLink)
                                        .label(state.t("settings-btn-open-gist"))
                                        .tooltip(state.t("settings-btn-open-gist-hint"))
                                        .on_click(move |_, _, cx| {
                                            cx.open_url(&format!("https://gist.github.com/{gid_open}"));
                                        }),
                                )
                            }),
                    )
                    .child(
                        h_flex()
                            .gap_2()
                            .flex_wrap()
                            .child(
                                Button::new("bkp-run-now")
                                    .primary()
                                    .small()
                                    .icon(IconName::Download)
                                    .loading(state.backing_up_now)
                                    .disabled(state.backing_up_now)
                                    .label(state.t("settings-btn-backup-run"))
                                    .on_click(move |_, _, cx| {
                                        v_b_now.update(cx, |app, cx| {
                                            app.run_backup_now(true, true, cx);
                                        });
                                    }),
                            )
                            .child(
                                Button::new("bkp-upload-gist")
                                    .outline()
                                    .small()
                                    .icon(IconName::Github)
                                    .loading(state.uploading_backup_gist)
                                    .disabled(state.uploading_backup_gist || state.backing_up_now)
                                    .label(state.t("settings-btn-upload-gist"))
                                    .tooltip(state.t("settings-btn-upload-gist-hint"))
                                    .on_click(move |_, _, cx| {
                                        v_b_gist.update(cx, |app, cx| {
                                            app.upload_backup_to_secret_gist(true, cx);
                                        });
                                    }),
                            )
                            .child(
                                Button::new("bkp-browser-gist")
                                    .outline()
                                    .small()
                                    .icon(IconName::ExternalLink)
                                    .disabled(state.backing_up_now)
                                    .label(state.t("settings-btn-browser-gist"))
                                    .tooltip(state.t("settings-btn-browser-gist-hint"))
                                    .on_click(move |_, _, cx| {
                                        v_b_browser.update(cx, |app, cx| {
                                            app.copy_and_open_backup_in_browser_gist(cx);
                                        });
                                    }),
                            )
                            .child(
                                Button::new("bkp-open-folder-btn")
                                    .outline()
                                    .small()
                                    .icon(IconName::FolderOpen)
                                    .label(state.t("settings-btn-open-folder"))
                                    .tooltip(state.t("settings-btn-open-folder-hint"))
                                    .on_click(move |_, _, cx| {
                                        v_b_open.update(cx, |app, cx| {
                                            app.open_backup_directory(cx);
                                        });
                                    }),
                            )
                            .child(
                                Button::new("bkp-verify")
                                    .outline()
                                    .small()
                                    .icon(IconName::ShieldCheck)
                                    .disabled(state.backing_up_now)
                                    .label(state.t("settings-btn-verify"))
                                    .tooltip(state.t("settings-btn-verify-hint"))
                                    .on_click(move |_, _, cx| {
                                        v_b_verify.update(cx, |app, cx| {
                                            app.verify_latest_local_backup(cx);
                                        });
                                    }),
                            )
                            .child(
                                Button::new("bkp-restore")
                                    .outline()
                                    .small()
                                    .icon(IconName::FolderOpen)
                                    .label(state.t("settings-btn-restore"))
                                    .tooltip(state.t("settings-btn-restore-hint"))
                                    .on_click(move |_, window, cx| {
                                        v_b_restore.update(cx, |app, cx| {
                                            app.import_pack_file(false, window, cx);
                                        });
                                    }),
                            ),
                    ),
            ),
        cx,
    )
    .into_any_element()
}

#[inline(never)]
fn render_backup_selectors(app_root: &AltairApp, view: Entity<AltairApp>, cx: &App) -> AnyElement {
    let state = &app_root.state;
    let s = &state.settings;
    v_flex()
        .gap_3()
        .child(
            h_flex()
                .gap_2()
                .items_center()
                .flex_wrap()
                .child(field_label(&state.t("settings-schedule-label"), cx))
                .children(
                    [
                        BackupSchedule::OnStartup,
                        BackupSchedule::Daily,
                        BackupSchedule::Every3Days,
                        BackupSchedule::Weekly,
                    ]
                    .into_iter()
                    .map(|sched| {
                        let v = view.clone();
                        let sched_lbl = match sched {
                            BackupSchedule::OnStartup => state.t("settings-sched-onstartup"),
                            BackupSchedule::Daily => state.t("settings-sched-daily"),
                            BackupSchedule::Every3Days => state.t("settings-sched-3days"),
                            BackupSchedule::Weekly => state.t("settings-sched-weekly"),
                        };
                        filter_chip_with_hint(
                            &format!("bkp-sched-{sched:?}"),
                            &sched_lbl,
                            s.backup_schedule == sched,
                            None,
                            Some(&state.t("settings-sched-hint")),
                            cx,
                            move |_, cx| {
                                v.update(cx, |app, cx| {
                                    app.state.settings.backup_schedule = sched;
                                    app.state.save_settings();
                                    app.audit_setting_change(
                                        "Backup Schedule",
                                        sched.display_label(),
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
                .child(field_label(&state.t("settings-format-label"), cx))
                .children(
                    [
                        BackupFormat::Toml,
                        BackupFormat::Ubundle,
                        BackupFormat::Both,
                    ]
                    .into_iter()
                    .map(|fmt| {
                        let v = view.clone();
                        let fmt_lbl = match fmt {
                            BackupFormat::Toml => state.t("settings-fmt-toml"),
                            BackupFormat::Ubundle => state.t("settings-fmt-ubundle"),
                            BackupFormat::Both => state.t("settings-fmt-both"),
                        };
                        filter_chip_with_hint(
                            &format!("bkp-fmt-{fmt:?}"),
                            &fmt_lbl,
                            s.backup_format == fmt,
                            None,
                            Some(&state.t("settings-fmt-hint")),
                            cx,
                            move |_, cx| {
                                v.update(cx, |app, cx| {
                                    app.state.settings.backup_format = fmt;
                                    app.state.save_settings();
                                    app.audit_setting_change("Backup Format", fmt.display_label());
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
                .child(field_label(&state.t("settings-keep-label"), cx))
                .children(
                    [
                        (0u16, state.t("settings-keep-unlimited")),
                        (5, state.t("settings-keep-5")),
                        (10, state.t("settings-keep-10")),
                        (20, state.t("settings-keep-20")),
                        (30, state.t("settings-keep-30")),
                    ]
                    .into_iter()
                    .map(|(keep, lbl)| {
                        let v = view.clone();
                        let audit_lbl = lbl.clone();
                        filter_chip_with_hint(
                            &format!("bkp-ret-{keep}"),
                            &lbl,
                            s.backup_retention_count == keep,
                            None,
                            Some(&state.t("settings-keep-hint")),
                            cx,
                            move |_, cx| {
                                v.update(cx, |app, cx| {
                                    app.state.settings.backup_retention_count = keep;
                                    app.state.save_settings();
                                    app.audit_setting_change("Backup Retention", &audit_lbl);
                                    cx.notify();
                                });
                            },
                        )
                    }),
                ),
        )
        .into_any_element()
}

#[inline(never)]
fn render_backup_paths_box(app_root: &AltairApp, view: Entity<AltairApp>, cx: &App) -> AnyElement {
    let state = &app_root.state;
    let s = &state.settings;
    let backup_dir_str = altair_core::resolve_backup_dir(s, &state.paths.data_dir)
        .display()
        .to_string();
    let v_b_browse = view.clone();
    let v_b_reset = view.clone();
    let v_b_open = view.clone();
    let v_b_prefix = view;

    v_flex()
        .gap_2()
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
                    div()
                        .text_xs()
                        .text_color(cx.theme().foreground)
                        .child(state.tf(
                            "settings-backup-folder",
                            &[(
                                "dir",
                                altair_core::FluentValue::from(backup_dir_str.as_str()),
                            )],
                        )),
                )
                .child(
                    h_flex()
                        .gap_1p5()
                        .child(
                            Button::new("bkp-browse-dir")
                                .outline()
                                .xsmall()
                                .icon(IconName::FolderOpen)
                                .label(state.t("settings-btn-browse"))
                                .on_click(move |_, window, cx| {
                                    v_b_browse.update(cx, |app, cx| {
                                        app.browse_backup_directory(window, cx);
                                    });
                                }),
                        )
                        .when(s.backup_dir.is_some(), |r| {
                            r.child(
                                Button::new("bkp-reset-dir")
                                    .outline()
                                    .xsmall()
                                    .label(state.t("settings-btn-reset-default"))
                                    .on_click(move |_, _, cx| {
                                        v_b_reset.update(cx, |app, cx| {
                                            app.clear_backup_directory(cx);
                                        });
                                    }),
                            )
                        })
                        .child(
                            Button::new("bkp-open-dir")
                                .outline()
                                .xsmall()
                                .label(state.t("settings-btn-open-folder"))
                                .on_click(move |_, _, cx| {
                                    v_b_open.update(cx, |app, cx| {
                                        app.open_backup_directory(cx);
                                    });
                                }),
                        ),
                ),
        )
        .child(
            h_flex()
                .gap_2()
                .items_center()
                .child(field_label(&state.t("settings-file-prefix-label"), cx))
                .child(
                    div().flex_1().min_w(px(200.0)).child(
                        Input::new(&app_root.backup_prefix_input)
                            .small()
                            .cleanable(true),
                    ),
                )
                .child(
                    Button::new("bkp-save-prefix")
                        .outline()
                        .small()
                        .label(state.t("settings-btn-save-prefix"))
                        .on_click(move |_, _, cx| {
                            v_b_prefix.update(cx, |app, cx| {
                                app.save_backup_filename_prefix(cx);
                            });
                        }),
                ),
        )
        .into_any_element()
}
