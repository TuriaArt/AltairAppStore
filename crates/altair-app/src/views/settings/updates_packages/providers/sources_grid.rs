use super::{health_summary, source_dep_kind};
use crate::app::AltairApp;
use crate::components::badge_pill;
use crate::state::AltairState;
use crate::views::settings::settings_section;
use altair_core::PackageSourceKind;
use altair_pm::{PackageManagerKind, ProviderHealthState};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::Button;
use gpui_kit::component::switch::Switch;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{
    ActiveTheme as _, Disableable as _, Sizable as _, StyledExt as _, h_flex, v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

pub(super) fn render_sources_section(
    state: &AltairState,
    view: Entity<AltairApp>,
    pat_card: AnyElement,
    cx: &App,
) -> AnyElement {
    let s = &state.settings;
    let scan_providers = &state.scan_report.providers;

    let status_lbl = |w: ProviderHealthState| match w {
        ProviderHealthState::Ready => state.t("settings-src-ready"),
        ProviderHealthState::ScanFailed => state.t("settings-src-scan-failed"),
        ProviderHealthState::Unavailable => state.t("settings-src-unavailable"),
        ProviderHealthState::OfflineSkipped => state.t("settings-src-offline"),
        ProviderHealthState::Disabled => state.t("settings-src-disabled"),
        ProviderHealthState::NotScanned => state.t("settings-src-pending"),
    };

    let render_source_card = |source: PackageSourceKind, desc: String| {
        let enabled = s.is_source_enabled(source);
        let dep_kind = source_dep_kind(source);
        let dep_status = dep_kind.and_then(|k| state.pm_dependencies.iter().find(|d| d.kind == k));
        let runtime_installed = dep_status.map(|d| d.installed).unwrap_or(true);
        let runtime_ver = dep_status.and_then(|d| d.version.as_deref());
        let busy_this = dep_kind.is_some_and(|k| state.installing_pm_dep == Some(k));
        let busy_any = state.installing_pm_dep.is_some();
        let effective_enabled = enabled && runtime_installed;
        let health = scan_providers
            .iter()
            .find(|e| e.source == source)
            .map(|e| health_summary(state, e, cx));
        let is_scan_failed = health
            .as_ref()
            .is_some_and(|(w, _, _)| *w == ProviderHealthState::ScanFailed);
        let retrying_this = state.retrying_provider == Some(source);

        let (dot_color, status_label) = if !runtime_installed {
            (
                cx.theme().warning,
                state.t("settings-src-not-installed"),
            )
        } else if !effective_enabled {
            (cx.theme().muted_foreground, state.t("settings-src-disabled"))
        } else if let Some((worst, col, _)) = &health {
            (*col, status_lbl(*worst))
        } else {
            (cx.theme().success, state.t("settings-src-ready"))
        };

        let detail_text = if !runtime_installed {
            if dep_kind == Some(PackageManagerKind::Vcpkg) {
                state.t("settings-src-vcpkg-hint")
            } else {
                state.tf(
                    "settings-src-install-first",
                    &[(
                        "name",
                        altair_core::FluentValue::from(
                            dep_kind.map(|k| k.short_name()).unwrap_or("runtime"),
                        ),
                    )],
                )
            }
        } else {
            match &health {
                Some((_, _, d)) if effective_enabled => d.clone(),
                _ if effective_enabled => state.t("settings-src-ready-scan"),
                _ => state.t("settings-src-disabled-user"),
            }
        };
        let detail_tooltip = detail_text.clone();

        let v_src = view.clone();
        let v_inst = view.clone();
        let v_browse = view.clone();
        let v_retry = view.clone();

        div()
            .w_full()
            .h_full()
            .min_w_0()
            .p_3()
            .rounded(px(10.0))
            .bg(cx
                .theme()
                .secondary
                .opacity(if effective_enabled { 0.88 } else { 0.52 }))
            .border_1()
            .border_color(if is_scan_failed && effective_enabled {
                cx.theme().danger.opacity(0.45)
            } else if effective_enabled {
                cx.theme().primary.opacity(0.30)
            } else {
                cx.theme().border.opacity(0.75)
            })
            .child(
                v_flex()
                    .h_full()
                    .justify_between()
                    .gap_2()
                    .child(
                        h_flex()
                            .justify_between()
                            .items_start()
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
                                                    .size(px(7.0))
                                                    .rounded_full()
                                                    .flex_shrink_0()
                                                    .bg(dot_color),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .font_semibold()
                                                    .text_color(cx.theme().foreground)
                                                    .child(source.display_name()),
                                            )
                                            .child(badge_pill(
                                                &status_label,
                                                dot_color,
                                                dot_color.opacity(0.14),
                                            ))
                                            .when_some(
                                                runtime_ver.filter(|_| runtime_installed),
                                                |b, ver| {
                                                    b.child(badge_pill(
                                                        &format!("v{ver}"),
                                                        cx.theme().muted_foreground,
                                                        cx.theme().popover,
                                                    ))
                                                },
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
                                Switch::new(SharedString::from(format!("src-sw-{source:?}")))
                                    .checked(effective_enabled)
                                    .disabled(!runtime_installed)
                                    .on_change(move |val, _, cx| {
                                        let on = *val;
                                        v_src.update(cx, |app, cx| {
                                            app.set_package_source_enabled(source, on, cx);
                                        });
                                    }),
                            ),
                    )
                    .child(
                        h_flex()
                            .justify_between()
                            .items_center()
                            .gap_2()
                            .pt_1()
                            .border_t_1()
                            .border_color(cx.theme().border.opacity(0.4))
                            .child(
                                div()
                                    .id(SharedString::from(format!("src-detail-{source:?}")))
                                    .flex_1()
                                    .min_w_0()
                                    .text_xs()
                                    .text_color(if is_scan_failed && effective_enabled {
                                        cx.theme().danger
                                    } else {
                                        cx.theme().muted_foreground
                                    })
                                    .truncate()
                                    .tooltip(move |window, cx| {
                                        Tooltip::new(detail_tooltip.clone()).build(window, cx)
                                    })
                                    .child(detail_text),
                            )
                            .when(is_scan_failed && effective_enabled, |row| {
                                row.child(
                                    Button::new(SharedString::from(format!(
                                        "src-retry-{source:?}"
                                    )))
                                    .outline()
                                    .xsmall()
                                    .loading(retrying_this)
                                    .icon(IconName::RefreshCw)
                                    .label(state.t("settings-btn-retry"))
                                    .tooltip(state.tf(
                                        "settings-btn-retry-hint",
                                        &[(
                                            "source",
                                            altair_core::FluentValue::from(
                                                source.display_name(),
                                            ),
                                        )],
                                    ))
                                    .on_click(
                                        move |_, _, cx| {
                                            v_retry.update(cx, |app, cx| {
                                                app.retry_provider_scan(source, cx);
                                            });
                                        },
                                    ),
                                )
                            })
                            .when(!runtime_installed, |row| {
                                if let Some(k) = dep_kind {
                                    if k == PackageManagerKind::Vcpkg {
                                        row.child(
                                            Button::new(SharedString::from(format!(
                                                "src-setpath-{source:?}"
                                            )))
                                            .outline()
                                            .xsmall()
                                            .icon(IconName::FolderOpen)
                                            .label(state.t("settings-btn-set-path"))
                                            .tooltip(k.install_tooltip(false))
                                            .on_click(move |_, window, cx| {
                                                v_browse.update(cx, |app, cx| {
                                                    app.browse_custom_tool_path(k, window, cx);
                                                });
                                            }),
                                        )
                                    } else {
                                        row.child(
                                            Button::new(SharedString::from(format!(
                                                "src-inst-{source:?}"
                                            )))
                                            .outline()
                                            .xsmall()
                                            .loading(busy_this)
                                            .disabled(busy_any)
                                            .icon(IconName::Download)
                                            .label(if busy_this {
                                                state.t("settings-btn-installing")
                                            } else {
                                                state.t("settings-btn-install")
                                            })
                                            .tooltip(k.install_tooltip(false))
                                            .on_click(move |_, _, cx| {
                                                v_inst.update(cx, |app, cx| {
                                                    app.install_or_update_pm_dependency(
                                                        k, false, cx,
                                                    );
                                                });
                                            }),
                                        )
                                    }
                                } else {
                                    row
                                }
                            }),
                    ),
            )
    };

    let arp_entry = scan_providers
        .iter()
        .find(|e| e.source == PackageSourceKind::Unknown)
        .map(|e| health_summary(state, e, cx));

    settings_section(
        &state.t("settings-sources-section"),
        v_flex()
            .gap_3p5()
            .child(
                div()
                    .text_xs()
                    .text_color(cx.theme().muted_foreground)
                    .child(state.t("settings-sources-subtitle")),
            )
            .child(
                div()
                    .grid()
                    .grid_cols(2)
                    .gap_2p5()
                    .w_full()
                    .child(render_source_card(
                        PackageSourceKind::Winget,
                        state.t("settings-src-desc-winget"),
                    ))
                    .child(render_source_card(
                        PackageSourceKind::MsStore,
                        state.t("settings-src-desc-msstore"),
                    ))
                    .child(render_source_card(
                        PackageSourceKind::Scoop,
                        state.t("settings-src-desc-scoop"),
                    ))
                    .child(render_source_card(
                        PackageSourceKind::Chocolatey,
                        state.t("settings-src-desc-choco"),
                    ))
                    .child(render_source_card(
                        PackageSourceKind::GitHub,
                        state.t("settings-src-desc-github"),
                    ))
                    .child(
                        div()
                            .w_full()
                            .h_full()
                            .min_w_0()
                            .p_3()
                            .rounded(px(10.0))
                            .bg(cx.theme().secondary.opacity(0.75))
                            .border_1()
                            .border_color(cx.theme().border.opacity(0.75))
                            .child(
                                v_flex()
                                    .h_full()
                                    .justify_between()
                                    .gap_2()
                                    .child(
                                        v_flex()
                                            .gap_1()
                                            .child(
                                                h_flex()
                                                    .gap_1p5()
                                                    .items_center()
                                                    .flex_wrap()
                                                    .child(
                                                        div()
                                                            .size(px(7.0))
                                                            .rounded_full()
                                                            .bg(cx.theme().primary),
                                                    )
                                                    .child(
                                                        div()
                                                            .text_xs()
                                                            .font_semibold()
                                                            .text_color(cx.theme().foreground)
                                                            .child(
                                                                state.t("settings-src-arp-name"),
                                                            ),
                                                    )
                                                    .child(badge_pill(
                                                        &state.t("settings-src-arp-builtin"),
                                                        cx.theme().primary,
                                                        cx.theme().primary.opacity(0.14),
                                                    ))
                                                    .when_some(
                                                        arp_entry.as_ref(),
                                                        |b, (worst, hcolor, _)| {
                                                            b.child(badge_pill(
                                                                &status_lbl(*worst),
                                                                *hcolor,
                                                                hcolor.opacity(0.16),
                                                            ))
                                                        },
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(cx.theme().muted_foreground)
                                                    .child(
                                                        state.t("settings-src-arp-desc"),
                                                    ),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .pt_1()
                                            .border_t_1()
                                            .border_color(cx.theme().border.opacity(0.4))
                                            .text_xs()
                                            .text_color(cx.theme().muted_foreground)
                                            .truncate()
                                            .child(
                                                arp_entry
                                                    .map(|(_, _, d)| d)
                                                    .unwrap_or_else(|| {
                                                        state.t("settings-src-arp-auto")
                                                    }),
                                            ),
                                    ),
                            ),
                    ),
            )
            .child(
                v_flex()
                    .gap_2p5()
                    .pt_2p5()
                    .border_t_1()
                    .border_color(cx.theme().border.opacity(0.65))
                    .child(
                        v_flex()
                            .gap_0p5()
                            .child(
                                div()
                                    .text_xs()
                                    .font_semibold()
                                    .text_color(cx.theme().foreground)
                                    .child(state.t("settings-dev-tools-heading")),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(cx.theme().muted_foreground)
                                    .child(state.t("settings-dev-tools-scope-note")),
                            ),
                    )
                    .child(
                        div()
                            .grid()
                            .grid_cols(3)
                            .gap_2p5()
                            .w_full()
                    .child(render_source_card(
                        PackageSourceKind::Npm,
                        state.t("settings-src-desc-npm"),
                    ))
                    .child(render_source_card(
                        PackageSourceKind::Pipx,
                        state.t("settings-src-desc-pipx"),
                    ))
                    .child(render_source_card(
                        PackageSourceKind::UvTool,
                        state.t("settings-src-desc-uvtool"),
                    ))
                    .child(render_source_card(
                        PackageSourceKind::DotNet,
                        state.t("settings-src-desc-dotnet"),
                    ))
                    .child(render_source_card(
                        PackageSourceKind::Cargo,
                        state.t("settings-src-desc-cargo"),
                    ))
                    .child(render_source_card(
                        PackageSourceKind::PowerShellGallery,
                        state.t("settings-src-desc-pwsh"),
                    ))
                    .child(render_source_card(
                        PackageSourceKind::Bun,
                        state.t("settings-src-desc-bun"),
                    ))
                    .child(render_source_card(
                        PackageSourceKind::Pip,
                        state.t("settings-src-desc-pip"),
                    ))
                    .child(render_source_card(
                        PackageSourceKind::Vcpkg,
                        state.t("settings-src-desc-vcpkg"),
                    )),
                    ),
            )
            .child(pat_card),
        cx,
    )
    .into_any_element()
}
