use crate::app::AltairApp;
use crate::components::{badge_pill, loading_banner};
use crate::state::{AppDetailTab, MediaSource};
use crate::toasts::ToastLevel;
use altair_core::{CatalogApp, InstalledApp, PackageSourceKind};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::Input;
use gpui_kit::component::{
    ActiveTheme as _, Disableable as _, Sizable as _, StyledExt as _, h_flex, v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

/// Screen 3: Detailed App View with Split Install options, Release Notes, Version Picker, and Gallery.
pub(super) fn render_detail_tab_body(
    app_root: &AltairApp,
    app: &CatalogApp,
    view: Entity<AltairApp>,
    cx: &App,
) -> AnyElement {
    let state = &app_root.state;
    let card = div()
        .p_5()
        .rounded(px(12.0))
        .bg(cx.theme().popover)
        .border_1()
        .border_color(cx.theme().border);

    let fetched_desc = state.fetched_descriptions.get(&app.slug);
    let readme_desc = state.readme_descriptions.get(&app.slug);
    let discovered_repo = app
        .sources
        .github_repo
        .as_ref()
        .or_else(|| state.discovered_github_repos.get(&app.slug));
    let is_sparse_builtin = app.description.is_empty()
        || app.description == app.summary
        || app.description.starts_with("Version ");
    let primary_desc = if !is_sparse_builtin {
        app.description.clone()
    } else if let Some(d) = fetched_desc {
        d.clone()
    } else if !app.description.is_empty() {
        app.description.clone()
    } else {
        app.summary.clone()
    };

    let tab_body = match state.detail_tab {
        AppDetailTab::Overview => card.child(
            v_flex()
                .gap_3()
                .child(div().text_sm().text_color(cx.theme().foreground).child(primary_desc.clone()))
                .when(
                    state.loading_descriptions.contains(&app.slug)
                        && readme_desc.is_none()
                        && (is_sparse_builtin || fetched_desc.is_none()),
                    |this| this.child(loading_banner(&state.t("det-fetch-desc"), cx)),
                )
                .when_some(
                    readme_desc.or_else(|| {
                        fetched_desc.filter(|d| d.as_str() != primary_desc.as_str())
                    }),
                    |this, extra_desc| {
                        let from_readme = readme_desc.is_some();
                        let repo_link = discovered_repo.cloned();
                        this.child(
                            div()
                                .p_3()
                                .rounded(px(8.0))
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
                                                .gap_2()
                                                .child(badge_pill(
                                                    &(if from_readme {
                                                        state.t("det-from-readme")
                                                    } else {
                                                        state.t("det-pkg-desc")
                                                    }),
                                                    cx.theme().accent,
                                                    cx.theme().accent.opacity(0.14),
                                                ))
                                                .when_some(repo_link, |row, repo| {
                                                    let url = format!("https://github.com/{repo}");
                                                    row.child(
                                                        Button::new("detail-readme-open-gh")
                                                            .outline()
                                                            .xsmall()
                                                            .icon(IconName::ExternalLink)
                                                            .label(repo)
                                                            .on_click(move |_, _, cx| {
                                                                cx.open_url(&url);
                                                            }),
                                                    )
                                                }),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(cx.theme().foreground)
                                                .child(extra_desc.clone()),
                                        ),
                                ),
                        )
                    },
                )
                                .when(!app.tags.is_empty(), |this| {
                    this.child(
                        h_flex()
                            .gap_1p5()
                            .flex_wrap()
                            .children(app.tags.iter().map(|t| {
                                badge_pill(
                                    &format!("#{t}"),
                                    cx.theme().muted_foreground,
                                    cx.theme().secondary,
                                )
                            })),
                    )
                })
                .when_some(
                    state
                        .find_installed_for_app(app)
                        .map(|inst| (inst.source, inst.effective_package_id().to_string(), true))
                        .or_else(|| {
                            state
                                .resolve_install_source_for_app(app, false)
                                .map(|(src, id)| (src, id, false))
                        }),
                    |this, (src, id, is_installed)| {
                        let action = if is_installed {
                            match src {
                                PackageSourceKind::Winget => format!(
                                    "winget upgrade --id {id} --exact --silent --scope {}",
                                    state.settings.install_scope.as_winget_arg()
                                ),
                                PackageSourceKind::MsStore => {
                                    if altair_pm::is_msix_package_id(&id) {
                                        format!("winget upgrade --id {id} --exact --silent")
                                    } else {
                                        format!(
                                            "winget upgrade --id {id} --exact --source msstore --silent"
                                        )
                                    }
                                }
                                PackageSourceKind::Scoop => format!("scoop update {id}"),
                                PackageSourceKind::Chocolatey => format!("choco upgrade {id} -y"),
                                PackageSourceKind::GitHub => state.tf(
                                    "det-dl-update",
                                    &[(
                                        "id",
                                        altair_core::FluentValue::from(id.as_str()),
                                    )],
                                ),
                                PackageSourceKind::Cargo => format!("cargo install {id} --locked"),
                                PackageSourceKind::PowerShellGallery => {
                                    format!("Update-PSResource -Name {id}")
                                }
                                PackageSourceKind::Bun => format!("bun update -g {id}"),
                                PackageSourceKind::Pip => format!("pip install --upgrade {id}"),
                                PackageSourceKind::Vcpkg => {
                                    format!("vcpkg upgrade {id} --no-dry-run")
                                }
                                _ => format!("{src}: {id}"),
                            }
                        } else {
                            match src {
                                PackageSourceKind::Winget => format!(
                                    "winget install --id {id} --exact --silent --scope {}",
                                    state.settings.install_scope.as_winget_arg()
                                ),
                                PackageSourceKind::MsStore => format!(
                                    "winget install --id {id} --exact --source msstore --silent"
                                ),
                                PackageSourceKind::Scoop => format!("scoop install {id}"),
                                PackageSourceKind::Chocolatey => format!("choco install {id} -y"),
                                PackageSourceKind::GitHub => state.tf(
                                    "det-dl-asset",
                                    &[(
                                        "id",
                                        altair_core::FluentValue::from(id.as_str()),
                                    )],
                                ),
                                PackageSourceKind::Npm => format!("npm install -g {id}"),
                                PackageSourceKind::Pipx => format!("pipx install {id}"),
                                PackageSourceKind::UvTool => format!("uv tool install {id}"),
                                PackageSourceKind::DotNet => {
                                    format!("dotnet tool install --global {id}")
                                }
                                PackageSourceKind::Cargo => format!("cargo install {id} --locked"),
                                PackageSourceKind::PowerShellGallery => {
                                    format!("Install-PSResource -Name {id} -Scope CurrentUser")
                                }
                                PackageSourceKind::Bun => format!("bun add -g {id}"),
                                PackageSourceKind::Pip => format!("pip install {id}"),
                                PackageSourceKind::Vcpkg => format!("vcpkg install {id}"),
                                _ => format!("{src}: {id}"),
                            }
                        };
                        let cmd_copy = action.clone();
                        let cli_copied = state.t("det-cli-copied");
                        let v_cli = view.clone();
                        this.child(
                            div()
                                .p_3()
                                .rounded(px(8.0))
                                .bg(cx.theme().secondary)
                                .child(
                                    h_flex()
                                        .justify_between()
                                        .items_center()
                                        .gap_2()
                                        .child(
                                            v_flex()
                                                .flex_1()
                                                .min_w_0()
                                                .gap_0p5()
                                                .child(
                                                    div()
                                                        .text_xs()
                                                        .font_semibold()
                                                        .text_color(cx.theme().muted_foreground)
                                                        .child(state.t("det-cli-preview")),
                                                )
                                                .child(
                                                    div()
                                                        .text_xs()
                                                        .font_semibold()
                                                        .text_color(cx.theme().foreground)
                                                        .truncate()
                                                        .child(action),
                                                ),
                                        )
                                        .child(
                                            Button::new("detail-copy-cli")
                                                .outline()
                                                .xsmall()
                                                .icon(IconName::Copy)
                                                .label(state.t("det-copy-cli"))
                                                .tooltip(state.t("det-copy-cli-hint"))
                                                .on_click(move |_, _, cx| {
                                                    cx.write_to_clipboard(ClipboardItem::new_string(
                                                        cmd_copy.clone(),
                                                    ));
                                                    v_cli.update(cx, |app, cx| {
                                                        app.push_toast(
                                                            None,
                                                            cli_copied.clone(),
                                                            Some(ToastLevel::Success),
                                                            cx,
                                                        );
                                                    });
                                                }),
                                        ),
                                ),
                        )
                    },
                )
                .when(
                    state.loading_screenshots.as_deref() == Some(&app.slug),
                    |this| this.child(loading_banner(&state.t("det-fetch-shots"), cx)),
                )
                .when(
                    state.settings.auto_fetch_screenshots
                        || state.cached_screenshots.contains_key(&app.slug)
                        || !app.media.screenshots.is_empty(),
                    |this| {
                        let shots: Vec<MediaSource> = state
                            .cached_screenshots
                            .get(&app.slug)
                            .map(|paths| {
                                paths
                                    .iter()
                                    .filter(|p| p.is_file())
                                    .cloned()
                                    .map(MediaSource::File)
                                    .collect()
                            })
                            .filter(|v: &Vec<MediaSource>| !v.is_empty())
                            .unwrap_or_else(|| {
                                app.media
                                    .screenshots
                                    .iter()
                                    .cloned()
                                    .map(MediaSource::Url)
                                    .collect()
                            });
                        let app_for_refresh = app.clone();
                        let v_ref_shots = view.clone();
                        this.when(!shots.is_empty(), |inner| {
                            inner.child(
                                v_flex()
                                    .gap_2()
                                    .pt_2()
                                    .child(
                                        h_flex()
                                            .justify_between()
                                            .items_center()
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .font_semibold()
                                                    .text_color(cx.theme().muted_foreground)
                                                    .child(state.t("det-screenshots-hint")),
                                            )
                                            .child(
                                                Button::new("detail-refresh-shots")
                                                    .outline()
                                                    .xsmall()
                                                    .icon(IconName::RefreshCw)
                                                    .label(state.t("det-refresh"))
                                                    .on_click(move |_, _, cx| {
                                                        let a = app_for_refresh.clone();
                                                        v_ref_shots.update(cx, |this, cx| {
                                                            this.fetch_app_screenshots(&a, true, cx);
                                                        });
                                                    }),
                                            ),
                                    )
                                    .child(h_flex().gap_3().flex_wrap().children(
                                        shots.iter().enumerate().map(|(idx, src)| {
                                            let all_shots = shots.clone();
                                            let v_lb = view.clone();
                                            let thumb = match src {
                                                MediaSource::File(p) => img(p.clone()).size_full(),
                                                MediaSource::Url(u) => img(u.clone()).size_full(),
                                            };
                                            let primary = cx.theme().primary;
                                            div()
                                                .id(SharedString::from(format!("shot-{idx}")))
                                                .w(px(240.0))
                                                .h(px(148.0))
                                                .rounded(px(8.0))
                                                .overflow_hidden()
                                                .bg(rgba(0x0B0B_10FF))
                                                .border_1()
                                                .border_color(cx.theme().border)
                                                .cursor_pointer()
                                                .hover(move |s| {
                                                    s.border_color(primary.opacity(0.65))
                                                        .shadow_md()
                                                })
                                                .on_click(move |_, _, cx| {
                                                    let s = all_shots.clone();
                                                    v_lb.update(cx, |this, cx| {
                                                        this.state.lightbox_media = Some((s, idx));
                                                        cx.notify();
                                                    });
                                                })
                                                .child(thumb)
                                        }),
                                    )),
                            )
                        })
                    },
                ),
        ),
        AppDetailTab::WhatsNew => {
            if let Some(rel) = state.release_notes.get(&app.slug) {
                card.child(
                    v_flex()
                        .gap_3()
                        .child(
                            h_flex()
                                .justify_between()
                                .child(
                                    div()
                                        .text_base()
                                        .font_semibold()
                                        .text_color(cx.theme().foreground)
                                        .child(format!(
                                            "{} ({})",
                                            rel.name.as_deref().unwrap_or(&rel.tag_name),
                                            rel.tag_name
                                        )),
                                )
                                .child(
                                    Button::new("rel-open")
                                        .outline()
                                        .small()
                                        .icon(IconName::ExternalLink)
                                        .label(state.t("det-view-gh"))
                                        .on_click({
                                            let url = rel.html_url.clone();
                                            move |_, _, cx| {
                                                if let Some(safe) =
                                                    crate::media::validate_external_open_url(&url)
                                                {
                                                    cx.open_url(&safe);
                                                }
                                            }
                                        }),
                                ),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(cx.theme().muted_foreground)
                                .child(
                                    rel.body
                                        .clone()
                                        .unwrap_or_else(|| state.t("det-no-relnotes")),
                                ),
                        ),
                )
            } else if state.loading_release.as_deref() == Some(&app.slug) {
                card.child(loading_banner(
                    &state.t("det-fetching-notes"),
                    cx,
                ))
            } else if let Some(repo) = &app.sources.github_repo {
                let slug = app.slug.clone();
                let r = repo.clone();
                card.child(
                    h_flex()
                        .justify_between()
                        .child(state.t("det-notes-available"))
                        .child(
                            Button::new("fetch-rel")
                                .primary()
                                .small()
                                .label(state.t("det-load-notes"))
                                .on_click(move |_, _, cx| {
                                    let s = slug.clone();
                                    let repo = r.clone();
                                    view.update(cx, |this, cx| {
                                        this.fetch_release_notes_if_needed(&s, &repo, cx)
                                    });
                                }),
                        ),
                )
            } else {
                card.child(state.t("det-no-gh-repo"))
            }
        }
        AppDetailTab::Sources => {
            let installed_entries = state.find_all_installed_for_app(app);
            let primary_inst = installed_entries.first().copied();
            let pkg_key = primary_inst
                .map(|i| i.effective_package_id().to_string())
                .or_else(|| app.sources.preferred(&state.settings.source_priority).map(|(_, id)| id.to_string()))
                .unwrap_or_else(|| app.slug.clone());
            let installed_ver = primary_inst
                .map(|i| i.installed_version.clone())
                .unwrap_or_default();
            let current_linked_repo = primary_inst
                .and_then(|i| state.custom_or_catalog_github_repo(i))
                .or_else(|| app.sources.github_repo.clone());
            let suggested_hint = primary_inst
                .and_then(|i| state.suggested_github_hint_for(i))
                .map(str::to_string);
            let status_note = state.github_repo_statuses.get(&pkg_key).cloned();
            let is_checking_gh = state.checking_github_repo.as_deref() == Some(pkg_key.as_str());
            let slug_for_save = app.slug.clone();
            let slug_for_unlink = app.slug.clone();
            let slug_for_chk = app.slug.clone();
            let slug_for_hint = app.slug.clone();
            let app_name_search = app.name.clone();
            let key_save = pkg_key.clone();
            let key_unlink = pkg_key.clone();
            let key_chk = pkg_key.clone();
            let key_hint = pkg_key.clone();
            let ver_save = installed_ver.clone();
            let ver_unlink = installed_ver.clone();
            let ver_chk = installed_ver.clone();
            let ver_hint = installed_ver;
            let repo_for_chk = current_linked_repo.clone();

            let v_save = view.clone();
            let v_unlink = view.clone();
            let v_chk = view.clone();
            let v_hint = view.clone();
            let v_find = view.clone();
            let v_enable_gh = view.clone();

            let dev_tool_entry = crate::state::dev_tool_source_and_id(app);
            let v_dev = view.clone();
            let app_busy = state.active_task_for_app(app).is_some();

            card.child(
                v_flex()
                    .gap_3()
                    .when_some(dev_tool_entry, |this, (dev_src, dev_id)| {
                        this.child(source_row(
                            app,
                            state,
                            dev_src,
                            Some(dev_id),
                            &installed_entries,
                            app_busy,
                            v_dev,
                            cx,
                        ))
                    })
                    .child(source_row(
                        app,
                        state,
                        PackageSourceKind::Winget,
                        app.sources.winget.as_deref(),
                        &installed_entries,
                        app_busy,
                        view.clone(),
                        cx,
                    ))
                    .child(source_row(
                        app,
                        state,
                        PackageSourceKind::Scoop,
                        app.sources.scoop.as_deref(),
                        &installed_entries,
                        app_busy,
                        view.clone(),
                        cx,
                    ))
                    .child(source_row(
                        app,
                        state,
                        PackageSourceKind::Chocolatey,
                        app.sources.choco.as_deref(),
                        &installed_entries,
                        app_busy,
                        view.clone(),
                        cx,
                    ))
                    .child(source_row(
                        app,
                        state,
                        PackageSourceKind::GitHub,
                        current_linked_repo.as_deref(),
                        &installed_entries,
                        app_busy,
                        view,
                        cx,
                    ))
                    .child(
                        div()
                            .p_3()
                            .rounded(px(10.0))
                            .bg(cx.theme().secondary)
                            .border_1()
                            .border_color(cx.theme().border.opacity(0.8))
                            .child(
                                v_flex()
                                    .gap_2p5()
                                    .child(
                                        h_flex()
                                            .justify_between()
                                            .items_center()
                                            .flex_wrap()
                                            .gap_2()
                                            .child(
                                                v_flex()
                                                    .gap_0p5()
                                                    .child(
                                                        h_flex()
                                                            .gap_2()
                                                            .items_center()
                                                            .child(
                                                                div()
                                                                    .text_xs()
                                                                    .font_semibold()
                                                                    .text_color(cx.theme().foreground)
                                                                    .child(state.t("det-track-gh-releases")),
                                                            )
                                                            .child(badge_pill(
                                                                &state.t("det-https-badge"),
                                                                cx.theme().accent,
                                                                cx.theme().accent.opacity(0.14),
                                                            )),
                                                    )
                                                    .child(
                                                        div()
                                                            .text_xs()
                                                            .text_color(cx.theme().muted_foreground)
                                                            .child(state.t("det-link-gh-hint")),
                                                    ),
                                            ),
                                    )
                                    .when(!state.settings.enable_github_releases, |this| {
                                        this.child(
                                            h_flex()
                                                .justify_between()
                                                .items_center()
                                                .px_3()
                                                .py_2()
                                                .rounded(px(8.0))
                                                .bg(cx.theme().warning.opacity(0.14))
                                                .border_1()
                                                .border_color(cx.theme().warning.opacity(0.4))
                                                .child(
                                                    div()
                                                        .text_xs()
                                                        .text_color(cx.theme().foreground)
                                                        .child(state.t("det-gh-disabled")),
                                                )
                                                .child(
                                                    Button::new("det-gh-enable")
                                                        .primary()
                                                        .xsmall()
                                                        .label(state.t("det-enable-gh"))
                                                        .on_click(move |_, _, cx| {
                                                            v_enable_gh.update(cx, |app, cx| {
                                                                app.set_package_source_enabled(
                                                                    PackageSourceKind::GitHub,
                                                                    true,
                                                                    cx,
                                                                );
                                                            });
                                                        }),
                                                ),
                                        )
                                    })
                                    .child(
                                        h_flex()
                                            .gap_2()
                                            .items_center()
                                            .flex_wrap()
                                            .child(
                                                div()
                                                    .flex_1()
                                                    .min_w(px(240.0))
                                                    .child(Input::new(&app_root.detail_github_repo_input).small()),
                                            )
                                            .child(
                                                Button::new("det-gh-save")
                                                    .primary()
                                                    .xsmall()
                                                    .icon(IconName::Check)
                                                    .label(state.t("det-save-repo"))
                                                    .on_click(move |_, window, cx| {
                                                        let k = key_save.clone();
                                                        let s = slug_for_save.clone();
                                                        let v = ver_save.clone();
                                                        v_save.update(cx, |app, cx| {
                                                            app.set_custom_github_repo_link(
                                                                &k,
                                                                &s,
                                                                &v,
                                                                None,
                                                                Some(window),
                                                                cx,
                                                            );
                                                        });
                                                    }),
                                            )
                                            .when_some(repo_for_chk, |this, repo| {
                                                this.child(
                                                    Button::new("det-gh-check")
                                                        .outline()
                                                        .xsmall()
                                                        .icon(IconName::RefreshCw)
                                                        .loading(is_checking_gh)
                                                        .label(state.t("det-check-releases"))
                                                        .on_click(move |_, _, cx| {
                                                            let k = key_chk.clone();
                                                            let s = slug_for_chk.clone();
                                                            let v = ver_chk.clone();
                                                            let r = repo.clone();
                                                            v_chk.update(cx, |app, cx| {
                                                                app.check_single_github_repo_update(
                                                                    &k, &r, &v, &s, cx,
                                                                );
                                                            });
                                                        }),
                                                )
                                            })
                                            .child(
                                                Button::new("det-gh-find")
                                                    .outline()
                                                    .xsmall()
                                                    .icon(IconName::Search)
                                                    .label(state.t("det-find-gh"))
                                                    .on_click(move |_, window, cx| {
                                                        let q = app_name_search.clone();
                                                        v_find.update(cx, |app, cx| {
                                                            app.search_github_for_app_name(&q, window, cx);
                                                        });
                                                    }),
                                            )
                                            .when(
                                                state
                                                    .settings
                                                    .custom_github_repo_for(&pkg_key)
                                                    .is_some(),
                                                |this| {
                                                    this.child(
                                                        Button::new("det-gh-unlink")
                                                            .danger()
                                                            .outline()
                                                            .xsmall()
                                                            .icon(IconName::Trash)
                                                            .label(state.t("det-unlink"))
                                                            .on_click(move |_, window, cx| {
                                                                let k = key_unlink.clone();
                                                                let s = slug_for_unlink.clone();
                                                                let v = ver_unlink.clone();
                                                                v_unlink.update(cx, |app, cx| {
                                                                    app.set_custom_github_repo_link(
                                                                        &k,
                                                                        &s,
                                                                        &v,
                                                                        Some(""),
                                                                        Some(window),
                                                                        cx,
                                                                    );
                                                                });
                                                            }),
                                                    )
                                                },
                                            ),
                                    )
                                    .when_some(suggested_hint, |this, hint| {
                                        if current_linked_repo.is_none() {
                                            let hint_use = hint.clone();
                                            this.child(
                                                h_flex()
                                                    .gap_2()
                                                    .items_center()
                                                    .child(
                                                        div()
                                                            .text_xs()
                                                            .text_color(cx.theme().muted_foreground)
                                                            .child(state.tf(
                                                        "det-reg-hint",
                                                        &[(
                                                            "hint",
                                                            altair_core::FluentValue::from(hint),
                                                        )],
                                                    )),
                                                    )
                                                    .child(
                                                        Button::new("det-gh-use-hint")
                                                            .outline()
                                                            .xsmall()
                                                            .icon(IconName::Link2)
                                                            .label(state.tf(
                                                            "det-track-hint",
                                                            &[(
                                                                "hint",
                                                                altair_core::FluentValue::from(hint_use.as_str()),
                                                            )],
                                                        ))
                                                            .on_click(move |_, window, cx| {
                                                                let k = key_hint.clone();
                                                                let s = slug_for_hint.clone();
                                                                let v = ver_hint.clone();
                                                                let h = hint_use.clone();
                                                                v_hint.update(cx, |app, cx| {
                                                                    app.set_custom_github_repo_link(
                                                                        &k,
                                                                        &s,
                                                                        &v,
                                                                        Some(&h),
                                                                        Some(window),
                                                                        cx,
                                                                    );
                                                                });
                                                            }),
                                                    ),
                                            )
                                        } else {
                                            this
                                        }
                                    })
                                    .when_some(status_note, |this, note| {
                                        this.child(
                                            div()
                                                .text_xs()
                                                .text_color(cx.theme().primary)
                                                .child(state.tf(
                                                "det-status-note",
                                                &[(
                                                    "note",
                                                    altair_core::FluentValue::from(note.as_str()),
                                                )],
                                            )),
                                        )
                                    }),
                            ),
                    ),
            )
        }
        AppDetailTab::Specs => {
            let inst_match = state.find_installed_for_app(app);
            let installed_ver = inst_match
                .map(|i| {
                    let clean = altair_core::normalize_display_version(&i.installed_version);
                    if clean.is_empty() {
                        state.t("det-installed-unknown")
                    } else {
                        format!("v{clean}")
                    }
                })
                .unwrap_or_else(|| state.t("det-not-installed"));
            let pending_ver = inst_match
                .and_then(|i| i.available_version.as_deref())
                .map(altair_core::normalize_display_version)
                .filter(|v| !v.is_empty())
                .map(|v| format!("v{v}"))
                .unwrap_or_else(|| state.t("det-no-pending"));
            let catalog_ver = {
                let clean = altair_core::normalize_display_version(&app.version);
                if clean.is_empty() {
                    state.t("det-live-upstream")
                } else {
                    format!("v{clean}")
                }
            };
            card.child(
                v_flex()
                    .gap_2()
                    .child(spec_line(&state.t("det-spec-slug"), &app.slug, cx))
                    .child(spec_line(&state.t("det-spec-installed"), &installed_ver, cx))
                    .child(spec_line(&state.t("det-spec-pending"), &pending_ver, cx))
                    .child(spec_line(&state.t("det-spec-catalog"), &catalog_ver, cx))
                    .child(spec_line(&state.t("det-spec-insttype"), &app.installer_type, cx))
                .child(spec_line(
                    &state.t("det-spec-selfupd"),
                    &(if app.self_updating {
                        state.t("det-selfupd-yes")
                    } else {
                        state.t("det-no")
                    }),
                    cx,
                ))
                .child(spec_line(
                    &state.t("det-spec-requires-admin"),
                    &(if app.no_admin_required {
                        state.t("det-admin-no-user")
                    } else {
                        state.t("det-admin-may-uac")
                    }),
                    cx,
                ))
                .child(spec_line(
                    &state.t("det-spec-mechanism"),
                    &match crate::state::dev_tool_source_and_id(app)
                        .map(|(src, id)| (src, id.to_string()))
                        .or_else(|| state.resolve_install_source_for_app(app, false))
                    {
                        Some((PackageSourceKind::Winget, id)) => {
                            format!("winget install --id {id} --exact --silent")
                        }
                        Some((PackageSourceKind::MsStore, id)) => {
                            format!("winget install --id {id} --exact --source msstore --silent")
                        }
                        Some((PackageSourceKind::Scoop, id)) => {
                            format!("scoop install {id}")
                        }
                        Some((PackageSourceKind::Chocolatey, id)) => {
                            format!("choco install {id} -y")
                        }
                        Some((PackageSourceKind::GitHub, repo)) => {
                            state.tf(
                                "det-gh-release-mech",
                                &[(
                                    "repo",
                                    altair_core::FluentValue::from(repo.as_str()),
                                )],
                            )
                        }
                        Some((PackageSourceKind::Npm, id)) => {
                            format!("npm install -g {id}")
                        }
                        Some((PackageSourceKind::Pipx, id)) => {
                            format!("pipx install {id}")
                        }
                        Some((PackageSourceKind::UvTool, id)) => {
                            format!("uv tool install {id}")
                        }
                        Some((PackageSourceKind::DotNet, id)) => {
                            format!("dotnet tool install --global {id}")
                        }
                        Some((PackageSourceKind::Cargo, id)) => {
                            format!("cargo install {id} --locked")
                        }
                        Some((PackageSourceKind::PowerShellGallery, id)) => {
                            format!("Install-PSResource -Name {id} -Scope CurrentUser")
                        }
                        Some((PackageSourceKind::Bun, id)) => {
                            format!("bun add -g {id}")
                        }
                        Some((PackageSourceKind::Pip, id)) => {
                            format!("pip install {id}")
                        }
                        Some((PackageSourceKind::Vcpkg, id)) => {
                            format!("vcpkg install {id}")
                        }
                        _ => format!(
                            "winget install --id {} --exact --silent",
                            app.sources.winget.as_deref().unwrap_or(&app.slug)
                        ),
                    },
                    cx,
                )),
        )
        },
    };
    tab_body.into_any_element()
}

#[allow(clippy::too_many_arguments)]
fn source_row(
    app: &CatalogApp,
    state: &crate::state::AltairState,
    kind: PackageSourceKind,
    id: Option<&str>,
    installed_entries: &[&InstalledApp],
    app_busy: bool,
    view: Entity<AltairApp>,
    cx: &App,
) -> Stateful<Div> {
    let can_install = id.is_some() && kind != PackageSourceKind::Unknown;
    let installed_here = installed_entries.iter().find(|i| i.source == kind).copied();
    let other_installed: Vec<&str> = installed_entries
        .iter()
        .filter(|i| i.source != kind)
        .map(|i| i.source.display_name())
        .collect();
    let pkg_id = id.map(str::to_string);
    let app_clone = app.clone();

    let primary = cx.theme().primary;
    let elevated = cx.theme().secondary;
    h_flex()
        .id(SharedString::from(format!("src-row-{kind:?}")))
        .justify_between()
        .items_center()
        .p_3()
        .rounded(px(8.0))
        .bg(elevated)
        .border_1()
        .border_color(if installed_here.is_some() {
            cx.theme().success.opacity(0.45)
        } else {
            cx.theme().border.opacity(0.6)
        })
        .hover(move |s| s.border_color(primary.opacity(0.45)).shadow_sm())
        .child(
            v_flex()
                .gap_0p5()
                .child(
                    h_flex()
                        .gap_2()
                        .items_center()
                        .child(
                            div()
                                .text_sm()
                                .font_medium()
                                .text_color(cx.theme().foreground)
                                .child(kind.display_name()),
                        )
                        .when_some(installed_here, |this, inst| {
                            let clean =
                                altair_core::normalize_display_version(&inst.installed_version);
                            let ver_lbl = if clean.is_empty() {
                                state.t("detail-installed")
                            } else {
                                state.tf(
                                    "detail-installed-v",
                                    &[("version", altair_core::FluentValue::from(clean.as_str()))],
                                )
                            };
                            this.child(badge_pill(
                                &ver_lbl,
                                cx.theme().success,
                                cx.theme().success.opacity(0.16),
                            ))
                        }),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(cx.theme().muted_foreground)
                        .child(
                            id.map(str::to_string)
                                .unwrap_or_else(|| state.t("det-not-configured")),
                        ),
                ),
        )
        .when(can_install, |this| {
            let pid = pkg_id.unwrap_or_default();
            let a = app_clone.clone();
            let btn_label = if app_busy {
                state.t("det-in-queue")
            } else if installed_here.is_some() {
                state.tf(
                    "det-reinstall-via",
                    &[(
                        "source",
                        altair_core::FluentValue::from(kind.display_name()),
                    )],
                )
            } else if !other_installed.is_empty() {
                state.tf(
                    "det-install-sbs",
                    &[(
                        "source",
                        altair_core::FluentValue::from(kind.display_name()),
                    )],
                )
            } else {
                state.tf(
                    "det-install-via",
                    &[(
                        "source",
                        altair_core::FluentValue::from(kind.display_name()),
                    )],
                )
            };
            let tip = if app_busy {
                state.t("det-busy-tip")
            } else if installed_here.is_some() {
                state.tf(
                    "det-reinstall-tip",
                    &[(
                        "source",
                        altair_core::FluentValue::from(kind.display_name()),
                    )],
                )
            } else if !other_installed.is_empty() {
                state.tf(
                    "det-sbs-tip",
                    &[
                        (
                            "installed",
                            altair_core::FluentValue::from(other_installed.join(", ")),
                        ),
                        (
                            "source",
                            altair_core::FluentValue::from(kind.display_name()),
                        ),
                    ],
                )
            } else {
                state.tf(
                    "det-install-tip",
                    &[
                        ("name", altair_core::FluentValue::from(app.name.as_str())),
                        (
                            "source",
                            altair_core::FluentValue::from(kind.display_name()),
                        ),
                    ],
                )
            };
            this.child(
                Button::new(SharedString::from(format!("src-inst-{kind:?}")))
                    .outline()
                    .xsmall()
                    .disabled(app_busy)
                    .icon(IconName::Download)
                    .label(btn_label)
                    .tooltip(tip)
                    .on_click(move |_, window, cx| {
                        let pkg = pid.clone();
                        let app_ref = a.clone();
                        view.update(cx, |this, cx| {
                            this.enqueue_install_from_source(&app_ref, kind, pkg, window, cx);
                        });
                    }),
            )
        })
}

fn spec_line(label: &str, val: &str, cx: &App) -> Div {
    h_flex()
        .justify_between()
        .py_1()
        .border_b_1()
        .border_color(cx.theme().border)
        .child(
            div()
                .text_xs()
                .text_color(cx.theme().muted_foreground)
                .child(label.to_string()),
        )
        .child(
            div()
                .text_xs()
                .font_medium()
                .text_color(cx.theme().foreground)
                .child(if val.is_empty() { "—" } else { val }.to_string()),
        )
}
