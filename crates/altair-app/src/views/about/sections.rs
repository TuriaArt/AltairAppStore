use crate::app::AltairApp;
use crate::components::badge_pill;
use crate::state::AltairState;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme as _, Icon, Sizable as _, StyledExt as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

struct LibraryCredit {
    name: &'static str,
    license: &'static str,
    purpose: &'static str,
}

struct LibraryCategory {
    key: &'static str,
    title: &'static str,
    items: &'static [LibraryCredit],
}

const THIRD_PARTY_LIBRARIES: &[LibraryCategory] = &[
    LibraryCategory {
        key: "ui",
        title: "about-lib-title-1",
        items: &[
            LibraryCredit {
                name: "gpui-kit",
                license: "Apache-2.0",
                purpose: "about-lib-purpose-1",
            },
            LibraryCredit {
                name: "gpui-component / gpui-base",
                license: "Apache-2.0",
                purpose: "about-lib-purpose-2",
            },
            LibraryCredit {
                name: "gpui-kit-assets",
                license: "Apache-2.0",
                purpose: "about-lib-purpose-3",
            },
            LibraryCredit {
                name: "image",
                license: "MIT / Apache-2.0",
                purpose: "about-lib-purpose-4",
            },
            LibraryCredit {
                name: "raw-window-handle",
                license: "MIT / Apache-2.0 / Zlib",
                purpose: "about-lib-purpose-5",
            },
        ],
    },
    LibraryCategory {
        key: "async-net",
        title: "about-lib-title-2",
        items: &[
            LibraryCredit {
                name: "tokio",
                license: "MIT",
                purpose: "about-lib-purpose-6",
            },
            LibraryCredit {
                name: "reqwest (rustls)",
                license: "MIT / Apache-2.0",
                purpose: "about-lib-purpose-7",
            },
        ],
    },
    LibraryCategory {
        key: "storage-crypto",
        title: "about-lib-title-3",
        items: &[
            LibraryCredit {
                name: "rusqlite (SQLite + FTS5)",
                license: "MIT",
                purpose: "about-lib-purpose-8",
            },
            LibraryCredit {
                name: "zstd",
                license: "BSD-3-Clause",
                purpose: "about-lib-purpose-9",
            },
            LibraryCredit {
                name: "zip",
                license: "MIT",
                purpose: "about-lib-purpose-10",
            },
            LibraryCredit {
                name: "sha2 & hex",
                license: "MIT / Apache-2.0",
                purpose: "about-lib-purpose-11",
            },
        ],
    },
    LibraryCategory {
        key: "windows-tools",
        title: "about-lib-title-4",
        items: &[
            LibraryCredit {
                name: "windows",
                license: "MIT / Apache-2.0",
                purpose: "about-lib-purpose-12",
            },
            LibraryCredit {
                name: "winreg & winresource",
                license: "MIT",
                purpose: "about-lib-purpose-13",
            },
            LibraryCredit {
                name: "Inno Setup",
                license: "Inno Setup License",
                purpose: "about-lib-purpose-14",
            },
            LibraryCredit {
                name: "WinGet / Scoop / Chocolatey",
                license: "MIT / Apache-2.0",
                purpose: "about-lib-purpose-15",
            },
        ],
    },
    LibraryCategory {
        key: "core-i18n",
        title: "about-lib-title-5",
        items: &[
            LibraryCredit {
                name: "fluent-bundle & unic-langid",
                license: "MIT / Apache-2.0",
                purpose: "about-lib-purpose-16",
            },
            LibraryCredit {
                name: "serde / serde_json / toml",
                license: "MIT / Apache-2.0",
                purpose: "about-lib-purpose-17",
            },
            LibraryCredit {
                name: "chrono & semver",
                license: "MIT / Apache-2.0",
                purpose: "about-lib-purpose-18",
            },
            LibraryCredit {
                name: "anyhow & thiserror",
                license: "MIT / Apache-2.0",
                purpose: "about-lib-purpose-19",
            },
            LibraryCredit {
                name: "tracing & tracing-subscriber",
                license: "MIT",
                purpose: "about-lib-purpose-20",
            },
            LibraryCredit {
                name: "directories",
                license: "MIT / Apache-2.0",
                purpose: "about-lib-purpose-21",
            },
            LibraryCredit {
                name: "rust-embed",
                license: "MIT",
                purpose: "about-lib-purpose-22",
            },
        ],
    },
];

pub(super) fn render_third_party_libraries_section(
    state: &AltairState,
    view: Entity<AltairApp>,
    border: Hsla,
    cx: &App,
) -> Div {
    let total_libs: usize = THIRD_PARTY_LIBRARIES.iter().map(|c| c.items.len()).sum();
    let v_toggle_libs = view.clone();
    div()
        .p_4()
        .rounded(px(14.0))
        .bg(cx.theme().popover)
        .border_1()
        .border_color(border)
        .child(
            v_flex()
                .gap_3()
                .child(
                    div()
                        .id("about-libs-trigger")
                        .w_full()
                        .p_1p5()
                        .rounded(px(10.0))
                        .cursor_pointer()
                        .hover(move |s| s.bg(cx.theme().secondary.opacity(0.65)))
                        .on_click(move |_, _, cx| {
                            v_toggle_libs.update(cx, |app, cx| {
                                app.state.about_libraries_expanded =
                                    !app.state.about_libraries_expanded;
                                cx.notify();
                            });
                        })
                        .child(
                            v_flex()
                                .gap_1p5()
                                .child(
                                    h_flex()
                                        .justify_between()
                                        .items_center()
                                        .gap_2()
                                        .child(
                                            h_flex()
                                                .gap_2()
                                                .items_center()
                                                .child(
                                                    Icon::new(IconName::Package)
                                                        .small()
                                                        .text_color(cx.theme().accent),
                                                )
                                                .child(
                                                    div()
                                                        .text_base()
                                                        .font_semibold()
                                                        .text_color(cx.theme().foreground)
                                                        .child(state.t("about-libs-heading")),
                                                )
                                                .child(badge_pill(
                                                    &state.tf(
                                                        "about-crates-sdks",
                                                        &[(
                                                            "count",
                                                            altair_core::FluentValue::from(
                                                                total_libs as i64,
                                                            ),
                                                        )],
                                                    ),
                                                    cx.theme().accent,
                                                    cx.theme().accent.opacity(0.14),
                                                )),
                                        )
                                        .child(
                                            h_flex()
                                                .gap_1()
                                                .items_center()
                                                .text_xs()
                                                .text_color(cx.theme().muted_foreground)
                                                .child(if state.about_libraries_expanded {
                                                    state.t("about-collapse")
                                                } else {
                                                    state.t("about-expand")
                                                })
                                                .child(
                                                    Icon::new(if state.about_libraries_expanded {
                                                        IconName::ChevronUp
                                                    } else {
                                                        IconName::ChevronDown
                                                    })
                                                    .xsmall(),
                                                ),
                                        ),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(cx.theme().muted_foreground)
                                        .child(state.t("about-libs-subtitle")),
                                ),
                        ),
                )
                .when(state.about_libraries_expanded, |this| {
                    let libs_list =
                        v_flex()
                            .gap_3()
                            .children(THIRD_PARTY_LIBRARIES.iter().map(|cat| {
                                v_flex()
                                    .gap_1p5()
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_semibold()
                                            .text_color(cx.theme().foreground)
                                            .child(state.t(cat.title)),
                                    )
                                    .child(div().grid().grid_cols(2).gap_2().children(
                                        cat.items.iter().map(|lib| {
                                            div()
                                                .id(SharedString::from(format!(
                                                    "lib-{}-{}",
                                                    cat.key, lib.name
                                                )))
                                                .p_2p5()
                                                .rounded(px(8.0))
                                                .bg(cx.theme().secondary)
                                                .border_1()
                                                .border_color(border.opacity(0.6))
                                                .child(
                                                    v_flex()
                                                        .gap_0p5()
                                                        .child(
                                                            h_flex()
                                                                .justify_between()
                                                                .items_center()
                                                                .gap_2()
                                                                .child(
                                                                    div()
                                                                        .text_xs()
                                                                        .font_semibold()
                                                                        .text_color(
                                                                            cx.theme().foreground,
                                                                        )
                                                                        .child(lib.name),
                                                                )
                                                                .child(badge_pill(
                                                                    lib.license,
                                                                    cx.theme().muted_foreground,
                                                                    cx.theme().popover,
                                                                )),
                                                        )
                                                        .child(
                                                            div()
                                                                .text_xs()
                                                                .text_color(
                                                                    cx.theme().muted_foreground,
                                                                )
                                                                .child(state.t(lib.purpose)),
                                                        ),
                                                )
                                        }),
                                    ))
                            }));

                    this.child(libs_list)
                }),
        )
}

pub(super) fn info_tile(label: &str, value: &str, sub: &str, cx: &App) -> Div {
    div()
        .p_3()
        .rounded(px(12.0))
        .bg(cx.theme().popover)
        .border_1()
        .border_color(cx.theme().border)
        .child(
            v_flex()
                .gap_0p5()
                .child(
                    div()
                        .text_xs()
                        .text_color(cx.theme().muted_foreground)
                        .child(label.to_string()),
                )
                .child(
                    div()
                        .text_xs()
                        .font_semibold()
                        .text_color(cx.theme().foreground)
                        .child(value.to_string()),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(cx.theme().muted_foreground)
                        .child(sub.to_string()),
                ),
        )
}

#[allow(clippy::too_many_arguments)]
pub(super) fn related_repo_card(
    id: &'static str,
    icon: IconName,
    title: &str,
    slug: &'static str,
    description: &str,
    open_label: &str,
    url: &'static str,
    cx: &App,
) -> Div {
    let primary = cx.theme().primary;
    div()
        .p_3p5()
        .rounded(px(12.0))
        .bg(cx.theme().secondary)
        .border_1()
        .border_color(cx.theme().border.opacity(0.75))
        .child(
            v_flex()
                .gap_2()
                .justify_between()
                .child(
                    v_flex()
                        .gap_1()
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
                                        .child(Icon::new(icon).xsmall().text_color(primary))
                                        .child(
                                            div()
                                                .text_sm()
                                                .font_semibold()
                                                .text_color(cx.theme().foreground)
                                                .child(title.to_string()),
                                        ),
                                )
                                .child(badge_pill(
                                    slug,
                                    cx.theme().muted_foreground,
                                    cx.theme().popover,
                                )),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(cx.theme().muted_foreground)
                                .child(description.to_string()),
                        ),
                )
                .child(
                    h_flex().justify_end().child(
                        Button::new(SharedString::from(format!("{id}-btn")))
                            .outline()
                            .xsmall()
                            .icon(IconName::Github)
                            .label(open_label.to_string())
                            .tooltip(url)
                            .on_click(move |_, _, cx| cx.open_url(url)),
                    ),
                ),
        )
}
