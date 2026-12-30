mod quarantine;
mod schedule;

use crate::app::AltairApp;
use crate::components::badge_pill;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{ActiveTheme as _, Sizable as _, h_flex, v_flex};
use gpui_kit::*;

use super::settings_section;
use quarantine::render_uninstall_quarantine_section;
use schedule::render_backup_section;

pub(super) fn render_backup_tab(app_root: &AltairApp, view: Entity<AltairApp>, cx: &App) -> Div {
    v_flex()
        .gap_4()
        .w_full()
        .child(render_app_settings_backup_section(
            app_root,
            view.clone(),
            cx,
        ))
        .child(render_uninstall_quarantine_section(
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
                        &format!("Config: {cfg_path}"),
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
