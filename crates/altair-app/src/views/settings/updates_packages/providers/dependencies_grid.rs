use crate::app::AltairApp;
use crate::components::badge_pill;
use crate::state::AltairState;
use crate::views::settings::settings_section;
use altair_pm::PackageManagerKind;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{
    ActiveTheme as _, Disableable as _, Sizable as _, StyledExt as _, h_flex, v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

pub(super) fn render_dependencies_section(
    state: &AltairState,
    view: Entity<AltairApp>,
    cx: &App,
) -> AnyElement {
    let s = &state.settings;
    let expanded = state.show_all_runtime_paths;
    let deps_detected = state.pm_dependencies.iter().filter(|d| d.installed).count();
    let deps_total = state.pm_dependencies.len();
    let has_pwsh7 = state
        .pm_dependencies
        .iter()
        .any(|d| d.kind == PackageManagerKind::PowerShell7 && d.installed);

    let v_toggle = view.clone();
    let v_scan = view.clone();
    let v_repair = view.clone();
    let v_pins = view.clone();
    let v_check_deps = view.clone();
    let v_logs = view.clone();

    let drawer_label = if deps_total == 0 {
        state.t("settings-deps-drawer")
    } else {
        state.tf(
            "settings-deps-drawer-count",
            &[
                ("detected", altair_core::FluentValue::from(deps_detected as i64)),
                ("total", altair_core::FluentValue::from(deps_total as i64)),
            ],
        )
    };

    let deps_rows: AnyElement = if !expanded {
        div()
            .text_xs()
            .text_color(cx.theme().muted_foreground)
            .child(state.t("settings-deps-hidden"))
            .into_any_element()
    } else if state.pm_dependencies.is_empty() {
        div()
            .text_xs()
            .text_color(cx.theme().muted_foreground)
            .child(if state.checking_pm_deps {
                state.t("settings-deps-probing")
            } else {
                state.t("settings-deps-click-check")
            })
            .into_any_element()
    } else {
        div()
            .grid()
            .grid_cols(2)
            .gap_2p5()
            .w_full()
            .children(state.pm_dependencies.iter().map(|dep| {
                let kind = dep.kind;
                let installed = dep.installed;
                let busy_this = state.installing_pm_dep == Some(kind);
                let busy_any = state.installing_pm_dep.is_some();
                let v_act = view.clone();
                let v_browse = view.clone();
                let v_browse_vcpkg = view.clone();
                let v_clear = view.clone();
                let open_dir = dep.exe_path.as_ref().map(|p| {
                    p.parent()
                        .filter(|par| !par.as_os_str().is_empty())
                        .unwrap_or(p.as_path())
                        .to_path_buf()
                });
                let custom_override = match kind {
                    PackageManagerKind::Winget => s.tool_custom_paths.winget.clone(),
                    PackageManagerKind::PowerShell7 => s.tool_custom_paths.pwsh7.clone(),
                    PackageManagerKind::WindowsPowerShell => None,
                    PackageManagerKind::Scoop => s.tool_custom_paths.scoop.clone(),
                    PackageManagerKind::Chocolatey => s.tool_custom_paths.chocolatey.clone(),
                    PackageManagerKind::Git => s.tool_custom_paths.git.clone(),
                    PackageManagerKind::Node => s.tool_custom_paths.node.clone(),
                    PackageManagerKind::Pipx => s.tool_custom_paths.pipx.clone(),
                    PackageManagerKind::Uv => s.tool_custom_paths.uv.clone(),
                    PackageManagerKind::DotNet => s.tool_custom_paths.dotnet.clone(),
                    PackageManagerKind::Cargo => s.tool_custom_paths.cargo.clone(),
                    PackageManagerKind::Bun => s.tool_custom_paths.bun.clone(),
                    PackageManagerKind::Pip => s.tool_custom_paths.pip.clone(),
                    PackageManagerKind::Vcpkg => s.tool_custom_paths.vcpkg.clone(),
                };
                let has_custom = custom_override
                    .as_deref()
                    .is_some_and(|p| !p.trim().is_empty());
                let status_lbl = if installed {
                    dep.version
                        .as_deref()
                        .map(|v| format!("v{v}"))
                        .unwrap_or_else(|| state.t("settings-deps-installed"))
                } else if kind.is_core_dependency() {
                    state.t("settings-deps-missing-required")
                } else {
                    state.t("settings-src-not-installed")
                };
                let status_color = if installed {
                    cx.theme().success
                } else if kind.is_core_dependency() {
                    cx.theme().danger
                } else {
                    cx.theme().muted_foreground
                };
                let subtitle_text = if has_custom && dep.exe_path.is_none() {
                    state.tf(
                        "settings-deps-custom-not-runnable",
                        &[("note", altair_core::FluentValue::from(dep.note.as_str()))],
                    )
                } else if let Some(path) = dep.exe_path.as_ref() {
                    state.tf(
                        "settings-deps-note-path",
                        &[
                            ("note", altair_core::FluentValue::from(dep.note.as_str())),
                            (
                                "path",
                                altair_core::FluentValue::from(path.display().to_string().as_str()),
                            ),
                        ],
                    )
                } else {
                    dep.note.clone()
                };

                div()
                    .w_full()
                    .h_full()
                    .min_w_0()
                    .p_3()
                    .rounded(px(10.0))
                    .bg(cx.theme().secondary.opacity(0.75))
                    .border_1()
                    .border_color(if !installed && kind.is_core_dependency() {
                        cx.theme().danger.opacity(0.45)
                    } else {
                        cx.theme().border.opacity(0.75)
                    })
                    .child(
                        v_flex()
                            .h_full()
                            .justify_between()
                            .gap_2()
                            .child(
                                v_flex()
                                    .flex_1()
                                    .min_w_0()
                                    .gap_1()
                                    .child(
                                        h_flex()
                                            .gap_1p5()
                                            .items_center()
                                            .flex_wrap()
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .font_semibold()
                                                    .text_color(cx.theme().foreground)
                                                    .child(kind.display_name()),
                                            )
                                            .child(badge_pill(
                                                &status_lbl,
                                                status_color,
                                                status_color.opacity(0.16),
                                            ))
                                            .when_some(
                                                dep.available_version.as_deref(),
                                                |b, new_ver| {
                                                    b.child(badge_pill(
                                                        &state.tf(
                                                            "settings-deps-update-badge",
                                                            &[(
                                                                "version",
                                                                altair_core::FluentValue::from(
                                                                    new_ver,
                                                                ),
                                                            )],
                                                        ),
                                                        cx.theme().primary,
                                                        cx.theme().primary.opacity(0.16),
                                                    ))
                                                },
                                            )
                                            .when(kind.is_os_builtin() && installed, |b| {
                                                let (fb_lbl, fb_color) = if has_pwsh7 {
                                                    (
                                                        state.t("settings-deps-standby-fb"),
                                                        cx.theme().muted_foreground,
                                                    )
                                                } else {
                                                    (
                                                        state.t("settings-deps-active-fb"),
                                                        cx.theme().warning,
                                                    )
                                                };
                                                b.child(badge_pill(
                                                    &fb_lbl,
                                                    fb_color,
                                                    fb_color.opacity(0.16),
                                                ))
                                            })
                                            .when(has_custom, |b| {
                                                b.child(badge_pill(
                                                    &state.t("settings-deps-custom-path"),
                                                    cx.theme().accent,
                                                    cx.theme().accent.opacity(0.16),
                                                ))
                                            }),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(cx.theme().muted_foreground)
                                            .truncate()
                                            .child(subtitle_text),
                                    ),
                            )
                            .child(
                                h_flex()
                                    .pt_1()
                                    .border_t_1()
                                    .border_color(cx.theme().border.opacity(0.4))
                                    .gap_1p5()
                                    .flex_wrap()
                                    .items_center()
                                    .when_some(open_dir, |this, dir| {
                                        this.child(
                                            Button::new(SharedString::from(format!(
                                                "dep-open-{kind:?}"
                                            )))
                                            .outline()
                                            .xsmall()
                                            .icon(IconName::FolderOpen)
                                            .label(state.t("settings-btn-open-folder"))
                                            .tooltip(
                                                state.t("settings-btn-open-folder-tool-hint"),
                                            )
                                            .on_click(move |_, _, cx| {
                                                cx.open_with_system(&dir);
                                            }),
                                        )
                                    })
                                    .when(kind.tool_id().is_some(), |this| {
                                        this.child(
                                            Button::new(SharedString::from(format!(
                                                "dep-browse-{kind:?}"
                                            )))
                                            .outline()
                                            .xsmall()
                                            .icon(IconName::Settings)
                                            .label(state.t("settings-btn-set-path"))
                                            .tooltip(state.t("settings-btn-set-path-hint"))
                                            .on_click(move |_, window, cx| {
                                                v_browse.update(cx, |app, cx| {
                                                    app.browse_custom_tool_path(kind, window, cx);
                                                });
                                            }),
                                        )
                                    })
                                    .when(has_custom, |this| {
                                        this.child(
                                            Button::new(SharedString::from(format!(
                                                "dep-clear-{kind:?}"
                                            )))
                                            .danger()
                                            .outline()
                                            .xsmall()
                                            .icon(IconName::X)
                                            .label(state.t("settings-btn-clear-path"))
                                            .tooltip(state.t("settings-btn-clear-path-hint"))
                                            .on_click(move |_, _, cx| {
                                                v_clear.update(cx, |app, cx| {
                                                    app.clear_custom_tool_path(kind, cx);
                                                });
                                            }),
                                        )
                                    })
                                    .when(
                                        !kind.is_os_builtin()
                                            && (!installed
                                                || busy_this
                                                || dep.available_version.is_some()),
                                        |this| {
                                            if kind == PackageManagerKind::Vcpkg && !installed {
                                                this.child(
                                                    Button::new("dep-vcpkg-path")
                                                        .outline()
                                                        .xsmall()
                                                        .icon(IconName::FolderOpen)
                                                        .label(state.t("settings-btn-set-path"))
                                                        .tooltip(kind.install_tooltip(false))
                                                        .on_click(move |_, window, cx| {
                                                            v_browse_vcpkg.update(
                                                                cx,
                                                                |app, cx| {
                                                                    app.browse_custom_tool_path(
                                                                        kind, window, cx,
                                                                    );
                                                                },
                                                            );
                                                        }),
                                                )
                                            } else {
                                                let act_tip = if let Some(new_ver) =
                                                    dep.available_version.as_deref()
                                                {
                                                    state.tf(
                                                        "settings-deps-update-to",
                                                        &[
                                                            (
                                                                "name",
                                                                altair_core::FluentValue::from(
                                                                    kind.short_name(),
                                                                ),
                                                            ),
                                                            (
                                                                "version",
                                                                altair_core::FluentValue::from(
                                                                    new_ver,
                                                                ),
                                                            ),
                                                        ],
                                                    )
                                                } else {
                                                    kind.install_tooltip(installed).to_string()
                                                };
                                                this.child(
                                                    Button::new(SharedString::from(format!(
                                                        "dep-act-{kind:?}"
                                                    )))
                                                    .when(kind.is_core_dependency(), |b| {
                                                        b.primary()
                                                    })
                                                    .when(!kind.is_core_dependency(), |b| {
                                                        b.outline()
                                                    })
                                                    .xsmall()
                                                    .loading(busy_this)
                                                    .disabled(busy_any)
                                                    .icon(if installed {
                                                        IconName::RefreshCw
                                                    } else {
                                                        IconName::Download
                                                    })
                                                    .label(if busy_this {
                                                        if installed {
                                                            state.t("settings-btn-updating")
                                                        } else {
                                                            state.t("settings-btn-installing")
                                                        }
                                                    } else if installed {
                                                        state.t("settings-btn-update")
                                                    } else {
                                                        state.t("settings-btn-install")
                                                    })
                                                    .tooltip(act_tip)
                                                    .on_click(move |_, _, cx| {
                                                        v_act.update(cx, |app, cx| {
                                                            app.install_or_update_pm_dependency(
                                                                kind, installed, cx,
                                                            );
                                                        });
                                                    }),
                                                )
                                            }
                                        },
                                    ),
                            ),
                    )
            }))
            .into_any_element()
    };

    settings_section(
        &state.t("settings-providers-deps-section"),
        v_flex()
            .gap_3()
            .child(
                h_flex()
                    .justify_between()
                    .items_center()
                    .flex_wrap()
                    .gap_2()
                    .child(
                        Button::new("deps-drawer-toggle")
                            .outline()
                            .small()
                            .icon(if expanded {
                                IconName::ChevronUp
                            } else {
                                IconName::ChevronDown
                            })
                            .label(drawer_label)
                            .on_click(move |_, _, cx| {
                                v_toggle.update(cx, |app, cx| {
                                    app.state.show_all_runtime_paths =
                                        !app.state.show_all_runtime_paths;
                                    cx.notify();
                                });
                            }),
                    )
                    .child(
                        h_flex()
                            .gap_1p5()
                            .flex_wrap()
                            .child(
                                Button::new("health-recheck")
                                    .outline()
                                    .xsmall()
                                    .icon(IconName::RefreshCw)
                                    .disabled(state.scanning_inventory)
                                    .label(state.t("settings-btn-rescan-inventory"))
                                    .tooltip(state.t("settings-btn-rescan-inventory-hint"))
                                    .on_click(move |_, _, cx| {
                                        v_scan.update(cx, |app, cx| {
                                            app.refresh_installed_inventory(true, cx);
                                        });
                                    }),
                            )
                            .child(
                                Button::new("deps-repair-winget")
                                    .outline()
                                    .xsmall()
                                    .icon(IconName::RotateCcw)
                                    .loading(state.repairing_winget_sources)
                                    .label(if state.repairing_winget_sources {
                                        state.t("settings-btn-repairing")
                                    } else {
                                        state.t("settings-btn-repair-winget")
                                    })
                                    .tooltip(state.t("settings-btn-repair-winget-hint"))
                                    .on_click(move |_, _, cx| {
                                        v_repair.update(cx, |app, cx| {
                                            app.repair_winget_sources(cx);
                                        });
                                    }),
                            )
                            .child(
                                Button::new("deps-sync-pins")
                                    .outline()
                                    .xsmall()
                                    .icon(IconName::Bookmark)
                                    .loading(state.syncing_winget_pins)
                                    .label(if state.syncing_winget_pins {
                                        state.t("settings-btn-syncing")
                                    } else {
                                        state.t("settings-btn-sync-pins")
                                    })
                                    .tooltip(state.t("settings-btn-sync-pins-hint"))
                                    .on_click(move |_, _, cx| {
                                        v_pins.update(cx, |app, cx| {
                                            app.sync_winget_pins(cx);
                                        });
                                    }),
                            )
                            .child(
                                Button::new("deps-recheck")
                                    .outline()
                                    .xsmall()
                                    .icon(IconName::RefreshCw)
                                    .loading(state.checking_pm_deps)
                                    .label(if state.checking_pm_deps {
                                        state.t("settings-btn-checking")
                                    } else {
                                        state.t("settings-btn-check-deps")
                                    })
                                    .tooltip(state.t("settings-btn-check-deps-hint"))
                                    .on_click(move |_, _, cx| {
                                        v_check_deps.update(cx, |app, cx| {
                                            app.refresh_pm_dependencies(cx);
                                        });
                                    }),
                            )
                            .child(
                                Button::new("health-logs")
                                    .outline()
                                    .xsmall()
                                    .icon(IconName::ScrollText)
                                    .label(state.t("nav-logs"))
                                    .tooltip(state.t("settings-btn-logs-hint"))
                                    .on_click(move |_, _, cx| {
                                        v_logs.update(cx, |app, cx| {
                                            app.navigate(crate::state::Screen::Logs, cx);
                                        });
                                    }),
                            ),
                    ),
            )
            .child(deps_rows),
        cx,
    )
    .into_any_element()
}
