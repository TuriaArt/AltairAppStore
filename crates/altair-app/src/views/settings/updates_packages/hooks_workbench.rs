use crate::app::AltairApp;
use crate::components::{badge_pill, filter_chip_with_hint};
use crate::views::settings::{field_label, settings_section, toggle_row};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::Input;
use gpui_kit::component::{
    ActiveTheme as _, Disableable as _, Sizable as _, StyledExt as _, h_flex, v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

const HOOK_ENV_VARS: [(&str, &str); 5] = [
    ("$env:ALTAIR_APP_NAME", "Display name of the target app"),
    (
        "$env:ALTAIR_APP_ID",
        "Package identifier (WinGet/Scoop/Choco/GitHub)",
    ),
    (
        "$env:ALTAIR_SOURCE",
        "Provider name (winget, scoop, choco, github, etc.)",
    ),
    (
        "$env:ALTAIR_ACTION",
        "Operation type: install, update, or uninstall",
    ),
    ("$env:ALTAIR_HOOK_PHASE", "Hook phase: pre or post"),
];

pub(super) fn render_hooks_workbench_section(
    app_root: &AltairApp,
    view: Entity<AltairApp>,
    cx: &App,
) -> AnyElement {
    let state = &app_root.state;
    let s = &state.settings;

    let pre_buf = app_root.pre_hook_input.read(cx).value().trim().to_string();
    let post_buf = app_root.post_hook_input.read(cx).value().trim().to_string();
    let pre_saved = s.pre_install_hook.as_deref().unwrap_or("").trim();
    let post_saved = s.post_install_hook.as_deref().unwrap_or("").trim();
    let hooks_dirty = pre_buf != pre_saved || post_buf != post_saved;

    let v_pwsh = view.clone();
    let v_enable = view.clone();
    let v_save = view.clone();
    let v_test_pre = view.clone();
    let v_test_post = view.clone();
    let v_on_install = view.clone();
    let v_on_update = view.clone();
    let v_on_uninstall = view.clone();
    let v_abort = view.clone();

    settings_section(
        &state.t("settings-hooks-workbench-section"),
        v_flex()
            .gap_3()
            .child(toggle_row(
                "inst-pwsh7",
                &state.t("settings-prefer-pwsh7"),
                s.prefer_pwsh7,
                Some(&state.t("settings-prefer-pwsh7-hint")),
                cx,
                move |c, cx| {
                    v_pwsh.update(cx, |app, cx| {
                        app.state.settings.prefer_pwsh7 = c;
                        app.state.save_settings();
                        app.audit_setting_change(
                            "Prefer PowerShell 7",
                            if c { "Enabled" } else { "Disabled" },
                        );
                        cx.notify();
                    })
                },
            ))
            .child(toggle_row(
                "inst-hooks-enable",
                &state.t("settings-enable-hooks"),
                s.enable_install_hooks,
                Some(&state.t("settings-enable-hooks-hint")),
                cx,
                move |c, cx| {
                    v_enable.update(cx, |app, cx| {
                        app.state.settings.enable_install_hooks = c;
                        app.state.save_settings();
                        app.audit_setting_change(
                            "PowerShell Install Hooks",
                            if c { "Enabled" } else { "Disabled" },
                        );
                        cx.notify();
                    })
                },
            ))
            .when(s.enable_install_hooks, |this| {
                this.child(
                    v_flex()
                        .gap_3()
                        .p_3()
                        .rounded(px(10.0))
                        .bg(cx.theme().secondary.opacity(0.65))
                        .border_1()
                        .border_color(cx.theme().border)
                        // Available environment variables bar (click to copy)
                                        .child(
                                            v_flex()
                                                .gap_1p5()
                                                .child(
                                                    div()
                                                        .text_xs()
                                                        .font_medium()
                                                        .text_color(cx.theme().muted_foreground)
                                                        .child(
                                                            state.t("settings-hk-vars-heading"),
                                                        ),
                                                )
                                                .child(
                                                    h_flex()
                                                        .gap_1p5()
                                                        .flex_wrap()
                                                        .children(HOOK_ENV_VARS.into_iter().map(|(var, _)| {
                                                            let v_copy = view.clone();
                                                            let hint_t = match var {
                                                                "$env:ALTAIR_APP_NAME" => state.t("settings-hk-var-app-name"),
                                                                "$env:ALTAIR_APP_ID" => state.t("settings-hk-var-app-id"),
                                                                "$env:ALTAIR_SOURCE" => state.t("settings-hk-var-source"),
                                                                "$env:ALTAIR_ACTION" => state.t("settings-hk-var-action"),
                                                                _ => state.t("settings-hk-var-phase"),
                                                            };
                                                            Button::new(SharedString::from(format!("hk-var-{var}")))
                                                                .outline()
                                                                .xsmall()
                                                                .label(var)
                                                                .tooltip(state.tf(
                                                                    "settings-hk-copy-hint",
                                                                    &[("hint", altair_core::FluentValue::from(hint_t.as_str()))],
                                                                ))
                                                                .on_click(move |_, _, cx| {
                                                                    cx.write_to_clipboard(ClipboardItem::new_string(
                                                                        var.to_string(),
                                                                    ));
                                                                    v_copy.update(cx, |app, cx| {
                                                                        app.push_toast(
                                                                            None,
                                                                            state.tf(
                                                                                "settings-hk-copied",
                                                                                &[("var", altair_core::FluentValue::from(var))],
                                                                            ),
                                                                            Some(crate::toasts::ToastLevel::Info),
                                                                            cx,
                                                                        );
                                                                    });
                                                                })
                                                        })),
                                                ),
                                        )
                        // Operation scope toggles
                        .child(
                            h_flex()
                                .gap_2()
                                .items_center()
                                .flex_wrap()
                                .child(field_label(&state.t("settings-hk-run-on"), cx))
                                .child(filter_chip_with_hint(
                                    "hk-scope-install",
                                    &state.t("settings-hk-install"),
                                    s.hook_on_install,
                                    None,
                                    Some(&state.t("settings-hk-install-hint")),
                                    cx,
                                    move |_, cx| {
                                        v_on_install.update(cx, |app, cx| {
                                            app.state.settings.hook_on_install =
                                                !app.state.settings.hook_on_install;
                                            app.state.save_settings();
                                            cx.notify();
                                        });
                                    },
                                ))
                                .child(filter_chip_with_hint(
                                    "hk-scope-update",
                                    &state.t("settings-hk-update"),
                                    s.hook_on_update,
                                    None,
                                    Some(&state.t("settings-hk-update-hint")),
                                    cx,
                                    move |_, cx| {
                                        v_on_update.update(cx, |app, cx| {
                                            app.state.settings.hook_on_update =
                                                !app.state.settings.hook_on_update;
                                            app.state.save_settings();
                                            cx.notify();
                                        });
                                    },
                                ))
                                .child(filter_chip_with_hint(
                                    "hk-scope-uninstall",
                                    &state.t("settings-hk-uninstall"),
                                    s.hook_on_uninstall,
                                    None,
                                    Some(&state.t("settings-hk-uninstall-hint")),
                                    cx,
                                    move |_, cx| {
                                        v_on_uninstall.update(cx, |app, cx| {
                                            app.state.settings.hook_on_uninstall =
                                                !app.state.settings.hook_on_uninstall;
                                            app.state.save_settings();
                                            cx.notify();
                                        });
                                    },
                                )),
                        )
                        // Timeout selector
                        .child(
                            h_flex()
                                .gap_2()
                                .items_center()
                                .flex_wrap()
                                .child(field_label(&state.t("settings-hk-timeout-label"), cx))
                                .children([30u64, 60, 120].into_iter().map(|secs| {
                                    let v_to = view.clone();
                                    filter_chip_with_hint(
                                        &format!("hk-timeout-{secs}"),
                                        &format!("{secs}s"),
                                        s.sanitized_hook_timeout_secs() == secs,
                                        None,
                                        Some(&state.t("settings-hk-timeout-hint")),
                                        cx,
                                        move |_, cx| {
                                            v_to.update(cx, |app, cx| {
                                                app.state.settings.hook_timeout_secs = secs;
                                                app.state.save_settings();
                                                cx.notify();
                                            });
                                        },
                                    )
                                })),
                        )
                        // Fail-fast toggle
                        .child(toggle_row(
                            "hk-abort-pre",
                            &state.t("settings-hk-abort"),
                            s.hook_abort_on_pre_failure,
                            Some(&state.t("settings-hk-abort-hint")),
                            cx,
                            move |c, cx| {
                                v_abort.update(cx, |app, cx| {
                                    app.state.settings.hook_abort_on_pre_failure = c;
                                    app.state.save_settings();
                                    cx.notify();
                                });
                            },
                        ))
                        // Pre-Operation Hook (stacked full-width with persistent label)
                        .child(
                            v_flex()
                                .gap_1()
                                .child(
                                    h_flex()
                                        .justify_between()
                                        .items_center()
                                        .child(
                                            div()
                                                .text_xs()
                                                .font_semibold()
                                                .text_color(cx.theme().foreground)
                                                .child(state.t("settings-hk-pre-label")),
                                        )
                                        .child(
                                            Button::new("hk-test-pre")
                                                .outline()
                                                .xsmall()
                                                .icon(IconName::Play)
                                                .loading(state.testing_hook)
                                                .disabled(state.testing_hook)
                                                .label(state.t("settings-btn-dry-run"))
                                                .tooltip(state.t("settings-hk-test-pre-hint"))
                                                .on_click(move |_, _, cx| {
                                                    v_test_pre.update(cx, |app, cx| {
                                                        app.test_install_hook("pre", cx);
                                                    });
                                                }),
                                        ),
                                )
                                .child(
                                    Input::new(&app_root.pre_hook_input)
                                        .cleanable(true),
                                ),
                        )
                        // Post-Operation Hook (stacked full-width with persistent label)
                        .child(
                            v_flex()
                                .gap_1()
                                .child(
                                    h_flex()
                                        .justify_between()
                                        .items_center()
                                        .child(
                                            div()
                                                .text_xs()
                                                .font_semibold()
                                                .text_color(cx.theme().foreground)
                                                .child(state.t("settings-hk-post-label")),
                                        )
                                        .child(
                                            Button::new("hk-test-post")
                                                .outline()
                                                .xsmall()
                                                .icon(IconName::Play)
                                                .loading(state.testing_hook)
                                                .disabled(state.testing_hook)
                                                .label(state.t("settings-btn-dry-run"))
                                                .tooltip(state.t("settings-hk-test-post-hint"))
                                                .on_click(move |_, _, cx| {
                                                    v_test_post.update(cx, |app, cx| {
                                                        app.test_install_hook("post", cx);
                                                    });
                                                }),
                                        ),
                                )
                                .child(
                                    Input::new(&app_root.post_hook_input)
                                        .cleanable(true),
                                ),
                        )
                        // Inline Dry-Run preview
                        .when_some(state.hook_test_output.as_ref(), |box_el, (ok, msg)| {
                            let color = if *ok {
                                cx.theme().success
                            } else {
                                cx.theme().danger
                            };
                            box_el.child(
                                div()
                                    .p_2p5()
                                    .rounded(px(8.0))
                                    .bg(color.opacity(0.10))
                                    .border_1()
                                    .border_color(color.opacity(0.35))
                                    .text_xs()
                                    .text_color(cx.theme().foreground)
                                    .child(msg.clone()),
                            )
                        })
                        // Save bar with dirty state indicator
                        .child(
                            h_flex()
                                .justify_between()
                                .items_center()
                                .gap_2()
                                .child(if hooks_dirty {
                                    badge_pill(
                                        &state.t("settings-hk-unsaved"),
                                        cx.theme().warning,
                                        cx.theme().warning.opacity(0.16),
                                    )
                                    .into_any_element()
                                } else {
                                    div().into_any_element()
                                })
                                .child(
                                    Button::new("set-save-hooks")
                                        .when(hooks_dirty, |b| b.primary())
                                        .when(!hooks_dirty, |b| b.outline())
                                        .small()
                                        .label(if hooks_dirty {
                                            format!("{} *", state.t("settings-btn-save-hooks"))
                                        } else {
                                            state.t("settings-btn-save-hooks")
                                        })
                                        .tooltip(state.t("settings-btn-save-hooks-hint"))
                                        .on_click(move |_, window, cx| {
                                            v_save.update(cx, |app, cx| {
                                                app.save_install_hooks(window, cx);
                                            });
                                        }),
                                ),
                        ),
                )
            }),
        cx,
    )
    .into_any_element()
}
