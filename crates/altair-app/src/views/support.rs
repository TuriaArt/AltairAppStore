use crate::app::AltairApp;
use crate::components::{altair_logo, badge_pill, hover_card_div, sticky_page};
use crate::state::{AltairState, Screen};
use crate::toasts::ToastLevel;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{ActiveTheme as _, Icon, Sizable as _, StyledExt as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

const BUG_REPORT_URL: &str =
    "https://github.com/dcryptoniun/AltairAppStore/issues/new?template=bug_report.yml";
const FEATURE_REQUEST_URL: &str =
    "https://github.com/dcryptoniun/AltairAppStore/issues/new?template=feature_request.yml";
const APP_SUBMISSION_URL: &str =
    "https://github.com/dcryptoniun/AltairAppStore/issues/new?template=app_submission.yml";
const ALL_ISSUES_URL: &str = "https://github.com/dcryptoniun/AltairAppStore/issues";

/// Dedicated Support, Bug Reporting & Feature Request Screen.
pub fn render_support(state: &AltairState, view: Entity<AltairApp>, cx: &App) -> impl IntoElement {
    let logs_dir = state.paths.logs_dir();
    let data_dir = state.paths.data_dir.clone();

    let header = div()
        .p_6()
        .rounded(px(16.0))
        .bg(cx.theme().popover)
        .border_1()
        .border_color(cx.theme().accent.opacity(0.35))
        .child(
            v_flex()
                .gap_3()
                .child(
                    h_flex()
                        .gap_4()
                        .items_center()
                        .child(altair_logo(52.0))
                        .child(
                            v_flex()
                                .gap_1p5()
                                .child(badge_pill(
                                    &state.t("support-header-badge"),
                                    cx.theme().accent,
                                    cx.theme().accent.opacity(0.16),
                                ))
                                .child(
                                    div()
                                        .text_2xl()
                                        .font_bold()
                                        .text_color(cx.theme().foreground)
                                        .child(state.t("support-title")),
                                ),
                        ),
                )
                .child(
                    div()
                        .text_sm()
                        .text_color(cx.theme().muted_foreground)
                        .max_w(px(720.0))
                        .child(state.t("support-subtitle")),
                ),
        );

    let body = v_flex()
        .gap_5()
        .w_full()
        .child(
            div()
                .grid()
                .grid_cols(2)
                .gap_4()
                .child(action_card(
                    "sup-card-bug",
                    &state.t("support-card-bug-title"),
                    &state.t("support-card-bug-desc"),
                    &state.t("support-card-bug-cta"),
                    IconName::Bug,
                    true,
                    BUG_REPORT_URL,
                    cx,
                ))
                .child(action_card(
                    "sup-card-feat",
                    &state.t("support-card-feat-title"),
                    &state.t("support-card-feat-desc"),
                    &state.t("support-card-feat-cta"),
                    IconName::Sparkles,
                    true,
                    FEATURE_REQUEST_URL,
                    cx,
                ))
                .child(action_card(
                    "sup-card-app",
                    &state.t("support-card-app-title"),
                    &state.t("support-card-app-desc"),
                    &state.t("support-card-app-cta"),
                    IconName::Package,
                    false,
                    APP_SUBMISSION_URL,
                    cx,
                ))
                .child(action_card(
                    "sup-card-all",
                    &state.t("support-card-all-title"),
                    &state.t("support-card-all-desc"),
                    &state.t("support-card-all-cta"),
                    IconName::Github,
                    false,
                    ALL_ISSUES_URL,
                    cx,
                )),
        )
        .child({
            let v_open_logs = view.clone();
            let v_exp_logs = view.clone();
            let v_clr_logs = view.clone();
            let event_count = state.audit_logs.len();
            div()
                .p_5()
                .rounded(px(12.0))
                .bg(cx.theme().popover)
                .border_1()
                .border_color(cx.theme().border)
                .child(
                    h_flex()
                        .justify_between()
                        .items_center()
                        .flex_wrap()
                        .gap_3()
                        .child(
                            v_flex()
                                .flex_1()
                                .min_w(px(260.0))
                                .gap_1()
                                .child(
                                    h_flex()
                                        .gap_2()
                                        .items_center()
                                        .child(
                                            div()
                                                .text_sm()
                                                .font_semibold()
                                                .text_color(cx.theme().foreground)
                                                .child(state.t("support-activity-logs-title")),
                                        )
                                        .child(badge_pill(
                                            &state.tf(
                                                "support-events",
                                                &[(
                                                    "count",
                                                    altair_core::FluentValue::from(
                                                        event_count as i64,
                                                    ),
                                                )],
                                            ),
                                            cx.theme().primary,
                                            cx.theme().primary.opacity(0.14),
                                        ))
                                        .child(badge_pill(
                                            &match state.settings.audit_log_retention_days {
                                                0 => state.t("support-retention-manual"),
                                                d => state.tf(
                                                    "support-autoprune",
                                                    &[(
                                                        "days",
                                                        altair_core::FluentValue::from(d as i64),
                                                    )],
                                                ),
                                            },
                                            cx.theme().muted_foreground,
                                            cx.theme().secondary,
                                        )),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(cx.theme().muted_foreground)
                                        .child(state.t("support-activity-logs-desc")),
                                ),
                        )
                        .child(
                            h_flex()
                                .gap_2()
                                .flex_wrap()
                                .child(
                                    Button::new("sup-activity-open")
                                        .primary()
                                        .small()
                                        .icon(IconName::ScrollText)
                                        .label(state.t("support-activity-logs-open"))
                                        .tooltip(state.t("support-logs-open-hint"))
                                        .on_click(move |_, _, cx| {
                                            v_open_logs.update(cx, |app, cx| {
                                                app.navigate(Screen::Logs, cx);
                                            });
                                        }),
                                )
                                .child(
                                    Button::new("sup-activity-export")
                                        .outline()
                                        .small()
                                        .icon(IconName::Download)
                                        .label(state.t("logs-export"))
                                        .tooltip(state.t("support-logs-export-hint"))
                                        .on_click(move |_, window, cx| {
                                            v_exp_logs.update(cx, |app, cx| {
                                                app.export_audit_logs(window, cx);
                                            });
                                        }),
                                )
                                .child(
                                    Button::new("sup-activity-clear")
                                        .danger()
                                        .outline()
                                        .small()
                                        .icon(IconName::Trash)
                                        .label(state.t("logs-clear"))
                                        .tooltip(state.t("support-logs-clear-hint"))
                                        .on_click(move |_, _, cx| {
                                            v_clr_logs.update(cx, |app, cx| {
                                                app.clear_audit_logs(cx);
                                            });
                                        }),
                                ),
                        ),
                )
        })
        .child(
            div()
                .p_5()
                .rounded(px(12.0))
                .bg(cx.theme().popover)
                .border_1()
                .border_color(cx.theme().border)
                .child(
                    h_flex()
                        .justify_between()
                        .items_center()
                        .flex_wrap()
                        .gap_3()
                        .child(
                            v_flex()
                                .flex_1()
                                .min_w(px(260.0))
                                .gap_0p5()
                                .child(
                                    div()
                                        .text_sm()
                                        .font_semibold()
                                        .text_color(cx.theme().foreground)
                                        .child(state.t("support-diag-title")),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(cx.theme().muted_foreground)
                                        .child(state.tf(
                                            "support-diag-version",
                                            &[
                                                (
                                                    "version",
                                                    altair_core::FluentValue::from(env!(
                                                        "CARGO_PKG_VERSION"
                                                    )),
                                                ),
                                                (
                                                    "dir",
                                                    altair_core::FluentValue::from(
                                                        data_dir.display().to_string(),
                                                    ),
                                                ),
                                            ],
                                        )),
                                ),
                        )
                        .child(
                            h_flex()
                                .gap_2()
                                .flex_wrap()
                                .child({
                                    let v_diag = view.clone();
                                    let copied_diag = state.t("support-copied-diag");
                                    Button::new("sup-copy-diag")
                                        .outline()
                                        .small()
                                        .icon(IconName::Copy)
                                        .label(state.t("support-copy-diag"))
                                        .tooltip(state.t("support-copy-diag-hint"))
                                        .on_click(move |_, _, cx| {
                                            v_diag.update(cx, |app, cx| {
                                                let diag = app.state.build_diagnostic_summary();
                                                cx.write_to_clipboard(ClipboardItem::new_string(
                                                    diag,
                                                ));
                                                app.push_toast(
                                                    None,
                                                    copied_diag.clone(),
                                                    Some(ToastLevel::Success),
                                                    cx,
                                                );
                                            });
                                        })
                                })
                                .child(
                                    Button::new("sup-open-logs")
                                        .outline()
                                        .small()
                                        .icon(IconName::FolderOpen)
                                        .label(state.t("support-open-logs"))
                                        .tooltip(state.t("support-open-logs-hint"))
                                        .on_click(move |_, _, cx| {
                                            cx.open_with_system(&logs_dir);
                                        }),
                                )
                                .child(
                                    Button::new("sup-open-website")
                                        .outline()
                                        .small()
                                        .icon(IconName::Globe)
                                        .label(state.t("support-website"))
                                        .tooltip(state.t("support-website-hint"))
                                        .on_click(|_, _, cx| {
                                            cx.open_url("https://altair.gerstudio.com");
                                        }),
                                )
                                .child(
                                    Button::new("sup-open-docs")
                                        .primary()
                                        .small()
                                        .icon(IconName::BookOpen)
                                        .label(state.t("support-docs"))
                                        .tooltip(state.t("support-docs-hint"))
                                        .on_click(|_, _, cx| {
                                            cx.open_url("https://altair.gerstudio.com/docs");
                                        }),
                                ),
                        ),
                ),
        )
        .child({
            let faqs: &[(&str, &str)] = &[
                ("support-faq-q1", "support-faq-a1"),
                ("support-faq-q2", "support-faq-a2"),
                ("support-faq-q3", "support-faq-a3"),
                ("support-faq-q4", "support-faq-a4"),
                ("support-faq-q5", "support-faq-a5"),
                ("support-faq-q6", "support-faq-a6"),
                ("support-faq-q7", "support-faq-a7"),
                ("support-faq-q8", "support-faq-a8"),
                ("support-faq-q9", "support-faq-a9"),
                ("support-faq-q10", "support-faq-a10"),
                ("support-faq-q11", "support-faq-a11"),
            ];

            div()
                .p_5()
                .rounded(px(12.0))
                .bg(cx.theme().popover)
                .border_1()
                .border_color(cx.theme().border)
                .child(
                    v_flex()
                        .gap_3()
                        .child(
                            v_flex()
                                .gap_0p5()
                                .child(
                                    h_flex()
                                        .gap_2()
                                        .items_center()
                                        .child(
                                            div()
                                                .text_base()
                                                .font_semibold()
                                                .text_color(cx.theme().foreground)
                                                .child(state.t("support-faq-title")),
                                        )
                                        .child(badge_pill(
                                            &state.tf(
                                                "support-faq-topics",
                                                &[(
                                                    "count",
                                                    altair_core::FluentValue::from(
                                                        faqs.len() as i64
                                                    ),
                                                )],
                                            ),
                                            cx.theme().accent,
                                            cx.theme().accent.opacity(0.14),
                                        )),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(cx.theme().muted_foreground)
                                        .child(state.t("support-faq-subtitle")),
                                ),
                        )
                        .children(faqs.iter().enumerate().map(|(idx, (q, a))| {
                            let expanded = state.support_faq_expanded == Some(idx);
                            let v_faq = view.clone();
                            let border = cx.theme().border;
                            let accent = cx.theme().accent;
                            div()
                                .id(SharedString::from(format!("sup-faq-{idx}")))
                                .p_3p5()
                                .rounded(px(10.0))
                                .bg(cx.theme().secondary)
                                .border_1()
                                .border_color(if expanded {
                                    accent.opacity(0.55)
                                } else {
                                    border.opacity(0.75)
                                })
                                .cursor_pointer()
                                .hover(move |s| s.border_color(accent.opacity(0.5)))
                                .on_click(move |_, _, cx| {
                                    v_faq.update(cx, |app, cx| {
                                        app.state.support_faq_expanded =
                                            if app.state.support_faq_expanded == Some(idx) {
                                                None
                                            } else {
                                                Some(idx)
                                            };
                                        cx.notify();
                                    });
                                })
                                .child(
                                    v_flex()
                                        .gap_2()
                                        .child(
                                            h_flex()
                                                .justify_between()
                                                .items_center()
                                                .gap_3()
                                                .child(
                                                    div()
                                                        .flex_1()
                                                        .text_sm()
                                                        .font_medium()
                                                        .text_color(cx.theme().foreground)
                                                        .child(state.t(q)),
                                                )
                                                .child(
                                                    Icon::new(if expanded {
                                                        IconName::ChevronUp
                                                    } else {
                                                        IconName::ChevronDown
                                                    })
                                                    .xsmall()
                                                    .text_color(cx.theme().muted_foreground),
                                                ),
                                        )
                                        .when(expanded, |this| {
                                            this.child(
                                                div()
                                                    .pt_1()
                                                    .border_t_1()
                                                    .border_color(border.opacity(0.5))
                                                    .text_xs()
                                                    .text_color(cx.theme().muted_foreground)
                                                    .child(state.t(a)),
                                            )
                                        }),
                                )
                        })),
                )
        });

    sticky_page(
        "scroll-support",
        state.effective_reduced_motion(),
        header,
        body,
        cx,
    )
}

#[allow(clippy::too_many_arguments)]
fn action_card(
    id: &'static str,
    title: &str,
    desc: &str,
    btn_label: &str,
    icon: IconName,
    primary_style: bool,
    target_url: &'static str,
    cx: &App,
) -> Stateful<Div> {
    let btn = Button::new(SharedString::from(format!("{id}-btn")))
        .icon(icon)
        .label(btn_label.to_string());
    let btn = if primary_style {
        btn.primary()
    } else {
        btn.outline()
    };

    hover_card_div(id, cx)
        .p_5()
        .rounded(px(12.0))
        .cursor_pointer()
        .on_click(move |_, _, cx| cx.open_url(target_url))
        .child(
            v_flex()
                .gap_3()
                .justify_between()
                .child(
                    v_flex()
                        .gap_1p5()
                        .child(
                            div()
                                .text_base()
                                .font_semibold()
                                .text_color(cx.theme().foreground)
                                .child(title.to_string()),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(cx.theme().muted_foreground)
                                .child(desc.to_string()),
                        ),
                )
                .child(
                    h_flex()
                        .justify_start()
                        .child(btn.on_click(move |_, _, cx| {
                            cx.stop_propagation();
                            cx.open_url(target_url);
                        })),
                ),
        )
}
