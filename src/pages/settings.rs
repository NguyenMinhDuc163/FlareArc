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
    view! {
        <Title text=t("settings.page_title")/>
        <PageHead title=t("settings.title") sub=t("settings.sub")/>

        <div class="grid-2">
            <section class="panel" aria-labelledby="st-lang">
                <div class="panel__head"><h2 id="st-lang">{t("settings.language")}</h2></div>
                <div class="panel__body stack">
                    <LangSwitcher block=true/>
                    <p class="hint muted">{t("settings.language_note")}</p>
                </div>
            </section>

            <section class="panel" aria-labelledby="st-conn">
                <div class="panel__head"><h2 id="st-conn">{t("settings.connection")}</h2><Badge tone="ok" text=t("status.connected") live=true/></div>
                <div class="panel__body">
                    <dl class="kv">
                        <dt>{t("settings.account")}</dt><dd>{name}</dd>
                    </dl>
                    <div class="actions" style="margin-top:var(--s-5)">
                        <form method="post" action="/auth/logout">
                            <input type="hidden" name="csrf" value=csrf/>
                            <button class="btn btn--danger" type="submit"><Icon name="logout" small=true/>{t("settings.disconnect")}</button>
                        </form>
                        <a class="btn btn--secondary" href="https://developers.cloudflare.com/fundamentals/oauth/authorizing-an-application/" target="_blank" rel="noopener noreferrer"><Icon name="external" small=true/>{t("settings.manage")}</a>
                    </div>
                </div>
            </section>
        </div>
    }
}
