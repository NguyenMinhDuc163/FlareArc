use crate::components::*;
use crate::i18n::t;
use crate::util::use_app;
use leptos::prelude::*;
use leptos_meta::Title;

#[component]
pub fn SettingsPage() -> impl IntoView {
    let app = use_app();
    let name = {
        let a = app.clone();
        move || a.account_name()
    };
    let csrf = app.csrf.clone();

    // Local theme state: read from DOM, write via set_theme
    let theme = RwSignal::new(crate::util::current_theme());
    Effect::new(move |_| {
        theme.set(crate::util::current_theme());
    });
    view! {
        <Title text=t("settings.page_title")/>
        <PageHead title=t("settings.title") sub=t("settings.sub")/>

        // ── Connection | Language | Appearance — 3 equal columns ──────────────
        <div class="grid-3">
            <section class="panel" aria-labelledby="st-conn">
                <div class="panel__head">
                    <h2 id="st-conn">{t("settings.connection")}</h2>
                    <Badge tone="ok" text=t("status.connected") live=true/>
                </div>
                <div class="panel__body">
                    <dl class="kv">
                        <dt>{t("settings.account")}</dt><dd>{name}</dd>
                    </dl>
                    <div class="actions" style="margin-top:var(--s-5)">
                        <form method="post" action="/auth/logout">
                            <input type="hidden" name="csrf" value=csrf/>
                            <button class="btn btn--danger" type="submit">
                                <Icon name="logout" small=true/>
                                {t("settings.disconnect")}
                            </button>
                        </form>
                        <a class="btn btn--secondary"
                           href="https://developers.cloudflare.com/fundamentals/oauth/authorizing-an-application/"
                           target="_blank" rel="noopener noreferrer">
                            <Icon name="external" small=true/>
                            {t("settings.manage")}
                        </a>
                    </div>
                </div>
            </section>

            // Language — just language selection, nothing else
            <section class="panel" aria-labelledby="st-lang">
                <div class="panel__head">
                    <h2 id="st-lang">{t("settings.language")}</h2>
                </div>
                <div class="panel__body">
                    <LangSwitcher as_select=true/>
                </div>
            </section>

            // Appearance — theme/dark-mode, visually separate from language
            <section class="panel" aria-labelledby="st-appearance">
                <div class="panel__head">
                    <h2 id="st-appearance">{t("settings.appearance")}</h2>
                </div>
                <div class="panel__body">
                    <dl class="kv">
                        <dt>{t("settings.theme")}</dt>
                        <dd>
                            <button
                                class="btn btn--secondary btn--sm"
                                type="button"
                                on:click=move |_| {
                                    let next = if theme.get_untracked() == "light" { "dark" } else { "light" };
                                    crate::util::set_theme(next);
                                    theme.set(next.to_string());
                                }
                            >
                                {move || if theme.get() == "light" {
                                    view! { <Icon name="moon" small=true/>{t("app.theme_dark")} }.into_any()
                                } else {
                                    view! { <Icon name="sun" small=true/>{t("app.theme_light")} }.into_any()
                                }}
                            </button>
                        </dd>
                    </dl>
                </div>
            </section>
        </div>

        // ── Guidance (compact: toggle + reset only) ───────────────────────────
        <crate::onboarding::GuidancePreferences/>

        // ── About FlareArc ────────────────────────────────────────────────────
        <section class="panel" aria-labelledby="st-about">
            <div class="panel__head">
                <h2 id="st-about">{t("settings.about_title")}</h2>
                <Badge tone="accent" text=t("settings.about_badge")/>
            </div>
            <div class="panel__body">
                <div class="about-brand">
                    <Mark/>
                    <div>
                        <p class="about-brand__name">"FlareArc"</p>
                        <p class="about-brand__tag">{t("settings.about_tagline")}</p>
                    </div>
                </div>
                <p class="about-desc">{t("settings.about_desc")}</p>
                <div class="about-actions">
                    <a class="btn btn--sponsor"
                       href="https://github.com/sponsors/NguyenMinhDuc163"
                       target="_blank" rel="noopener noreferrer">
                        <Icon name="heart" small=true/>
                        {t("settings.sponsor")}
                    </a>
                    <a class="btn btn--secondary"
                       href="https://github.com/NguyenMinhDuc163/FlareArc"
                       target="_blank" rel="noopener noreferrer">
                        <Icon name="star" small=true/>
                        {t("settings.star_github")}
                    </a>
                    <a class="btn btn--ghost"
                       href="https://github.com/NguyenMinhDuc163/FlareArc"
                       target="_blank" rel="noopener noreferrer">
                        <Icon name="external" small=true/>
                        {t("settings.view_source")}
                    </a>

                </div>
                <p class="about-meta">
                    <a class="link" href="https://github.com/NguyenMinhDuc163/FlareArc/blob/main/LICENSE"
                       target="_blank" rel="noopener noreferrer">"MIT"</a>
                    <span class="sep">"·"</span>
                    <span>{crate::version::label()}</span>
                    <span class="sep">"·"</span>
                    <a class="link" href="https://github.com/NguyenMinhDuc163/FlareArc/issues"
                       target="_blank" rel="noopener noreferrer">{t("settings.report_issue")}</a>
                    <span class="sep">"·"</span>
                    <span>{t("settings.not_affiliated")}</span>
                </p>
            </div>
        </section>
    }
}
