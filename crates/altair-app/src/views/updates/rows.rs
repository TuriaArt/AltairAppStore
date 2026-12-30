use crate::app::AltairApp;
use crate::components::{
    badge_pill, installed_app_icon_with_cache, overflow_menu_button, selectable_hover_row,
};
use crate::state::AltairState;
use altair_core::{CardDensity, InstallScope, InstalledApp, PackageSourceKind};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::menu::{ContextMenuExt as _, PopupMenu, PopupMenuItem};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme as _, Sizable as _, StyledExt as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

#[allow(clippy::too_many_arguments)]
fn build_update_row_menu(
    menu: PopupMenu,
    app: &InstalledApp,
    pkg_id: &str,
    avail: &str,
    eff_src: PackageSourceKind,
    is_self_altair: bool,
    expanded_notes: bool,
    is_location_locked: bool,
    view: &Entity<AltairApp>,
    lbl_update: String,
    lbl_notes: String,
    lbl_details: String,
    lbl_skip: String,
    lbl_ignore: String,
) -> PopupMenu {
    let mut menu = menu.min_w(px(210.0));

    // Primary update action also accessible via context menu
    {
        let p = pkg_id.to_string();
        let n = app.name.clone();
        let v = view.clone();
        menu = menu.item(
            PopupMenuItem::new(lbl_update)
                .icon(IconName::ArrowUp)
                .on_click(move |_, window, cx| {
                    let p = p.clone();
                    let n = n.clone();
                    v.update(cx, |this, cx| {
                        this.enqueue_upgrade_raw(&n, &p, eff_src, window, cx);
                    });
                }),
        );
    }

    // Release Notes
    {
        let p = pkg_id.to_string();
        let v = view.clone();
        menu = menu.item(
            PopupMenuItem::new(lbl_notes)
                .icon(IconName::FileText)
                .on_click(move |_, _, cx| {
                    let p = p.clone();
                    v.update(cx, |this, cx| {
                        this.toggle_update_notes(&p, cx);
                    });
                }),
        );
    }

    // Details
    {
        let inst = app.clone();
        let v = view.clone();
        menu = menu.item(
            PopupMenuItem::new(lbl_details)
                .icon(IconName::Info)
                .on_click(move |_, _, cx| {
                    let inst = inst.clone();
                    v.update(cx, |this, cx| {
                        this.open_installed_app_detail(&inst, cx);
                    });
                }),
        );
    }

    if let Some(loc) = app.install_location.clone() {
        let loc_lock = loc.clone();
        let pkg_lock = pkg_id.to_string();
        let v_lock = view.clone();
        menu = menu
            .item(
                PopupMenuItem::new("Open Install Folder")
                    .icon(IconName::FolderOpen)
                    .on_click(move |_, _, cx| {
                        cx.open_with_system(std::path::Path::new(&loc));
                    }),
            )
            .item(
                PopupMenuItem::new(if is_location_locked {
                    "Unlock Install Location"
                } else {
                    "Lock Install Location"
                })
                .icon(IconName::Lock)
                .on_click(move |_, _, cx| {
                    let p = pkg_lock.clone();
                    let l = loc_lock.clone();
                    v_lock.update(cx, |this, cx| {
                        this.toggle_lock_app_location(&p, Some(l.as_str()), cx);
                    });
                }),
            );
    }

    menu = menu.separator();

    // Skip this version
    {
        let p = pkg_id.to_string();
        let av = avail.to_string();
        let v = view.clone();
        menu = menu.item(PopupMenuItem::new(lbl_skip).icon(IconName::Ban).on_click(
            move |_, _, cx| {
                let p = p.clone();
                let av = av.clone();
                v.update(cx, |this, cx| {
                    this.skip_version(&p, &av, cx);
                });
            },
        ));
    }

    // Ignore application
    {
        let p = pkg_id.to_string();
        let v = view.clone();
        menu = menu.item(
            PopupMenuItem::new(lbl_ignore)
                .icon(IconName::EyeOff)
                .on_click(move |_, _, cx| {
                    let p = p.clone();
                    v.update(cx, |this, cx| {
                        this.ignore_package(&p, cx);
                    });
                }),
        );
    }

    menu
}

pub(super) fn render_update_rows(
    state: &AltairState,
    updates: &[&InstalledApp],
    view: Entity<AltairApp>,
    cx: &App,
) -> AnyElement {
    let can_elevate = !altair_pm::is_running_elevated();
    v_flex()
        .gap_2()
        .children(updates.iter().map(|&app| {
            let pkg_id = app.effective_package_id().to_string();
            let is_self_altair = app.is_altair_app();
            let avail = app.available_version.clone().unwrap_or_default();
            let inst_v = altair_core::normalize_display_version(&app.installed_version);
            let inst_disp = if inst_v.is_empty() { "?" } else { &inst_v };
            let avail_v = altair_core::normalize_display_version(&avail);
            let avail_disp = if avail_v.is_empty() { "?" } else { &avail_v };
            let name = app.name.clone();
            let src = app.source;
            let eff_src = app.effective_update_source();
            let dual_source = eff_src != src;
            let icon_path = app
                .catalog_slug
                .as_deref()
                .and_then(|slug| state.icon_paths.get(slug))
                .map(|p| p.as_path());
            let failed_task_id = state.latest_failed_task_for_installed(app).map(|t| t.id);
            let is_running = !is_self_altair && state.is_installed_app_running(app);
            let v_upd = view.clone();
            let v_admin = view.clone();
            let pkg1 = pkg_id.clone();
            let expanded_notes = state.expanded_update_notes.contains(&pkg_id);
            let notes_text = state.update_release_notes.get(&pkg_id).cloned();
            let loading_notes = state.loading_update_notes.as_deref() == Some(&pkg_id);
            let host_change = state.installer_host_change_for(&pkg_id).cloned();
            let is_location_locked = state
                .settings
                .package_options_for(&pkg_id)
                .or_else(|| {
                    app.catalog_slug
                        .as_deref()
                        .and_then(|s| state.settings.package_options_for(s))
                })
                .is_some_and(|o| o.lock_location);
            let is_selected = state.selected_update_ids.contains(&pkg_id);
            let pkg_chk = pkg_id.clone();
            let v_chk = view.clone();

            let scope_part = match app.install_scope {
                Some(InstallScope::Machine) => state.t("upd-scope-all-users"),
                Some(InstallScope::User) => state.t("upd-scope-user"),
                None => state.t("upd-scope-default"),
            };
            let source_label = if dual_source {
                format!("{} → {}", src.display_name(), eff_src.display_name())
            } else {
                src.display_name().to_string()
            };

            let app_menu_overflow = app.clone();
            let pkg_menu_overflow = pkg_id.clone();
            let avail_menu_overflow = avail.clone();
            let view_menu_overflow = view.clone();

            let app_menu_ctx = app.clone();
            let pkg_menu_ctx = pkg_id.clone();
            let avail_menu_ctx = avail.clone();
            let view_menu_ctx = view.clone();

            let lbl_upd_menu = if is_self_altair {
                state.t("upd-menu-self-update")
            } else if avail_disp == "?" {
                state.t("upd-menu-update-now")
            } else {
                state.tf(
                    "upd-menu-update-to",
                    &[(
                        "version",
                        altair_core::FluentValue::from(avail_disp),
                    )],
                )
            };
            let lbl_notes_menu = if expanded_notes {
                state.t("upd-menu-hide-notes")
            } else {
                state.t("upd-menu-notes")
            };
            let lbl_details_menu = state.t("upd-menu-details");
            let lbl_skip_menu = if avail_disp == "?" {
                state.t("upd-menu-skip-this")
            } else {
                state.tf(
                    "upd-menu-skip-v",
                    &[(
                        "version",
                        altair_core::FluentValue::from(avail_disp),
                    )],
                )
            };
            let lbl_ignore_menu = state.t("upd-menu-ignore-app");
            let menu_lbls_overflow = (
                lbl_upd_menu.clone(),
                lbl_notes_menu.clone(),
                lbl_details_menu.clone(),
                lbl_skip_menu.clone(),
                lbl_ignore_menu.clone(),
            );
            let menu_lbls_ctx = (
                lbl_upd_menu,
                lbl_notes_menu,
                lbl_details_menu,
                lbl_skip_menu,
                lbl_ignore_menu,
            );

            let row_py = match state.settings.card_density {
                CardDensity::Compact => px(6.0),
                CardDensity::Comfortable => px(12.0),
                CardDensity::Spacious => px(16.0),
            };
            selectable_hover_row(SharedString::from(format!("upd-row-{pkg_id}")), is_selected, cx)
                .px_4()
                .py(row_py)
                .rounded(px(10.0))
                .child(
                    v_flex()
                        .gap_2()
                        .child(
                            h_flex()
                                .justify_between()
                                .items_center()
                                .gap_3()
                                .child(
                                    Button::new(SharedString::from(format!(
                                        "upd-chk-{pkg_id}"
                                    )))
                                    .ghost()
                                    .xsmall()
                                    .icon(if is_selected {
                                        IconName::Check
                                    } else {
                                        IconName::Square
                                    })
                                    .tooltip(if is_selected {
                                        state.t("upd-deselect-hint")
                                    } else {
                                        state.t("upd-select-hint")
                                    })
                                    .on_click(
                                        move |_, _, cx| {
                                            let k = pkg_chk.clone();
                                            v_chk.update(cx, |app, cx| {
                                                if !app.state.selected_update_ids.remove(&k) {
                                                    app.state.selected_update_ids.insert(k);
                                                }
                                                cx.notify();
                                            });
                                        },
                                    ),
                                )
                                .child(installed_app_icon_with_cache(
                                    &app.name, icon_path, 32.0,
                                ))
                                .child({
                                    let v_title = view.clone();
                                    let inst_title = app.clone();
                                    v_flex()
                                        .id(SharedString::from(format!("upd-info-{pkg_id}")))
                                        .flex_1()
                                        .min_w_0()
                                        .gap_0p5()
                                        .cursor_pointer()
                                        .on_click(move |_, _, cx| {
                                            let inst = inst_title.clone();
                                            v_title.update(cx, |this, cx| {
                                                this.open_installed_app_detail(&inst, cx);
                                            });
                                        })
                                        .child(
                                            h_flex()
                                                .gap_1p5()
                                                .items_center()
                                                .flex_wrap()
                                                .min_w_0()
                                                .child(
                                                    div()
                                                        .text_sm()
                                                        .font_semibold()
                                                        .text_color(cx.theme().foreground)
                                                        .truncate()
                                                        .child(app.name.clone()),
                                                )
                                                .child(badge_pill(
                                                    &format!("v{inst_disp} → v{avail_disp}"),
                                                    cx.theme().accent,
                                                    cx.theme().accent.opacity(0.16),
                                                ))
                                                .child(badge_pill(
                                                    &source_label,
                                                    if dual_source {
                                                        cx.theme().primary
                                                    } else {
                                                        cx.theme().muted_foreground
                                                    },
                                                    if dual_source {
                                                        cx.theme().primary.opacity(0.14)
                                                    } else {
                                                        cx.theme().secondary
                                                    },
                                                ))
                                                .when_some(host_change, |this, hc| {
                                                    let warn_color = cx.theme().warning;
                                                    let tip = SharedString::from(state.tf(
                                                        "upd-host-changed",
                                                        &[
                                                            (
                                                                "old",
                                                                altair_core::FluentValue::from(
                                                                    hc.old_host.clone(),
                                                                ),
                                                            ),
                                                            (
                                                                "new",
                                                                altair_core::FluentValue::from(
                                                                    hc.new_host.clone(),
                                                                ),
                                                            ),
                                                        ],
                                                    ));
                                                    this.child(
                                                        div()
                                                            .id(SharedString::from(format!(
                                                                "upd-host-warn-{pkg_id}"
                                                            )))
                                                            .px_1p5()
                                                            .py(px(2.0))
                                                            .rounded(px(6.0))
                                                            .bg(warn_color.opacity(0.22))
                                                            .border_1()
                                                            .border_color(warn_color.opacity(0.65))
                                                            .text_color(warn_color)
                                                            .text_xs()
                                                            .font_bold()
                                                            .tooltip(move |window, cx| {
                                                                Tooltip::new(tip.clone())
                                                                    .build(window, cx)
                                                            })
                                                            .child(state.t("upd-host-badge")),
                                                    )
                                                })
                                                .when(is_running, |this| {
                                                    this.child(badge_pill(
                                                        &state.t("upd-running"),
                                                        cx.theme().danger,
                                                        cx.theme().danger.opacity(0.16),
                                                    ))
                                                })
                                                .when(
                                                    can_elevate && app.likely_requires_admin(),
                                                    |this| {
                                                        this.child(badge_pill(
                                                            &state.t("upd-needs-admin"),
                                                            cx.theme().warning,
                                                            cx.theme().warning.opacity(0.16),
                                                        ))
                                                    },
                                                )
                                                .when(is_self_altair, |this| {
                                                    this.child(badge_pill(
                                                        &state.t("upd-handoff"),
                                                        cx.theme().primary,
                                                        cx.theme().primary.opacity(0.16),
                                                    ))
                                                })
                                                .when(app.is_self_updating && !is_self_altair, |this| {
                                                    this.child(badge_pill(
                                                        &state.t("upd-self-updater-badge"),
                                                        cx.theme().warning,
                                                        cx.theme().warning.opacity(0.16),
                                                    ))
                                                })
                                                .when_some(
                                                    app.is_non_system_drive()
                                                        .then(|| app.drive_letter())
                                                        .flatten(),
                                                    |this, drv| {
                                                        this.child(badge_pill(
                                                            &format!("{drv}\\"),
                                                            cx.theme().accent,
                                                            cx.theme().accent.opacity(0.14),
                                                        ))
                                                    },
                                                )
                                                .when(is_location_locked, |this| {
                                                    this.child(badge_pill(
                                                        "Locked",
                                                        cx.theme().success,
                                                        cx.theme().success.opacity(0.16),
                                                    ))
                                                }),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(cx.theme().muted_foreground)
                                                .truncate()
                                                .child(format!(
                                                    "{pkg_id} • {} • {scope_part}",
                                                    app.installer_tech().display_label()
                                                )),
                                        )
                                })
                                .child(
                                    h_flex()
                                        .gap_1p5()
                                        .items_center()
                                        .flex_shrink_0()
                                        .when_some(
                                            failed_task_id.filter(|_| can_elevate),
                                            |this, ftid| {
                                                this.child(
                                                    Button::new(SharedString::from(format!(
                                                        "upd-admin-{pkg_id}"
                                                    )))
                                                    .outline()
                                                    .small()
                                                    .icon(IconName::ShieldCheck)
                                                    .label(state.t("upd-retry-admin"))
                                                    .tooltip(state.t("upd-retry-admin-hint"))
                                                    .on_click(move |_, window, cx| {
                                                        v_admin.update(cx, |app, cx| {
                                                            app.retry_task_as_admin(
                                                                ftid, window, cx,
                                                            );
                                                        });
                                                    }),
                                                )
                                            },
                                        )
                                        .child(
                                            Button::new(SharedString::from(format!(
                                                "upd-go-{pkg_id}"
                                            )))
                                            .primary()
                                            .small()
                                            .icon(IconName::ArrowUp)
                                            .label(if is_self_altair {
                                                state.t("upd-self-update")
                                            } else {
                                                state.t("upd-update")
                                            })
                                            .tooltip(if is_self_altair {
                                                state.t("upd-self-update-hint")
                                            } else {
                                                state.t("upd-update-hint")
                                            })
                                            .on_click(move |_, window, cx| {
                                                let p = pkg1.clone();
                                                let n = name.clone();
                                                v_upd.update(cx, |this, cx| {
                                                    this.enqueue_upgrade_raw(
                                                        &n, &p, eff_src, window, cx,
                                                    )
                                                });
                                            }),
                                        )
                                        .child(overflow_menu_button(
                                            SharedString::from(format!("upd-more-{pkg_id}")),
                                            "More actions (Release Notes, Details, Skip Version, Ignore)",
                                            move |menu, _, _| {
                                                build_update_row_menu(
                                                    menu,
                                                    &app_menu_overflow,
                                                    &pkg_menu_overflow,
                                                    &avail_menu_overflow,
                                                    eff_src,
                                                    is_self_altair,
                                                    expanded_notes,
                                                    is_location_locked,
                                                    &view_menu_overflow,
                                                    menu_lbls_overflow.0.clone(),
                                                    menu_lbls_overflow.1.clone(),
                                                    menu_lbls_overflow.2.clone(),
                                                    menu_lbls_overflow.3.clone(),
                                                    menu_lbls_overflow.4.clone(),
                                                )
                                            },
                                        )),
                                ),
                        )
                        .when(expanded_notes, |this| {
                            this.child(
                                div()
                                    .p_3()
                                    .rounded(px(8.0))
                                    .bg(cx.theme().secondary)
                                    .text_xs()
                                    .text_color(cx.theme().muted_foreground)
                                    .child(if loading_notes {
                                        state.t("upd-notes-loading")
                                    } else {
                                        notes_text.unwrap_or_else(|| {
                                            state.t("upd-notes-empty")
                                        })
                                    }),
                            )
                        }),
                )
                .context_menu(move |menu, _, _| {
                    build_update_row_menu(
                        menu,
                        &app_menu_ctx,
                        &pkg_menu_ctx,
                        &avail_menu_ctx,
                        eff_src,
                        is_self_altair,
                        expanded_notes,
                        is_location_locked,
                        &view_menu_ctx,
                        menu_lbls_ctx.0.clone(),
                        menu_lbls_ctx.1.clone(),
                        menu_lbls_ctx.2.clone(),
                        menu_lbls_ctx.3.clone(),
                        menu_lbls_ctx.4.clone(),
                    )
                })
        }))
        .into_any_element()
}
