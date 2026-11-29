use crate::api::*;
use crate::components::*;
use crate::i18n::{t, td, ts};
use crate::tx;
use crate::util::*;
use leptos::prelude::*;
use leptos_meta::Title;

#[component]
pub fn SettingsPage() -> impl IntoView {
    let app = use_app();
    let zones = Resource::new(
        {
            let a = app.clone();
            move || a.ctx()
        },
        |c| list_zones(c),
    );
    let name = {
        let a = app.clone();
        move || a.account_name()
    };
    let accounts = app.accounts.clone();
    let scopes = app.scopes.clone();
    let csrf = app.csrf.clone();
    let has_refresh = app.has_refresh;
    let minutes = app.expires_in / 60;
    view! {
        <Title text=t("settings.page_title")/>
        <PageHead title=t("settings.title") sub=t("settings.sub")>
            <button class="btn btn--secondary" on:click=move |_| zones.refetch()><Icon name="refresh" small=true/>{t("common.refresh")}</button>
        </PageHead>

        <div class="grid-2">
            <section class="panel" aria-labelledby="st-conn">
                <div class="panel__head"><h2 id="st-conn">{t("settings.connection")}</h2><Badge tone="ok" text=t("status.connected") live=true/></div>
                <div class="panel__body">
                    <dl class="kv">
                        <dt>{t("settings.account")}</dt><dd>{name}</dd>
                        <dt>{t("settings.account_id")}</dt><dd class="mono">{ let a = app.clone(); move || a.account.get() }</dd>
                        <dt>{t("settings.accounts_granted")}</dt><dd>{accounts.len()}</dd>
                        <dt>{t("settings.renewal")}</dt><dd>{move || if has_refresh { ts("settings.refresh_held") } else { tx!("settings.no_refresh", minutes = minutes) }}</dd>
                    </dl>
                    <p class="hint muted" style="margin-top:var(--s-4);font-size:14px">{t("settings.token_note")}</p>
                    <div class="actions" style="margin-top:var(--s-5)">
                        <form method="post" action="/auth/logout">
                            <input type="hidden" name="csrf" value=csrf/>
                            <button class="btn btn--danger" type="submit"><Icon name="logout" small=true/>{t("settings.disconnect")}</button>
                        </form>
                        <a class="btn btn--secondary" href="https://developers.cloudflare.com/fundamentals/oauth/authorizing-an-application/" target="_blank" rel="noopener noreferrer"><Icon name="external" small=true/>{t("settings.manage")}</a>
                    </div>
                </div>
            </section>

            <section class="panel" aria-labelledby="st-scopes">
                <div class="panel__head"><h2 id="st-scopes">{t("settings.permissions")}</h2></div>
                <div class="panel__body">
                    {if scopes.is_empty() {
                        view! { <p class="muted">{t("settings.no_scopes")}</p> }.into_any()
                    } else {
                        view! { <div class="row">{scopes.into_iter().map(|s| view! { <span class="badge badge--plain mono">{s}</span> }).collect_view()}</div> }.into_any()
                    }}
                    <p class="muted" style="margin-top:var(--s-4);font-size:14px">{t("settings.scopes_note")}</p>
                </div>
            </section>
        </div>

        <section class="panel" aria-labelledby="st-zones">
            <div class="panel__head"><h2 id="st-zones">{t("settings.zones")}</h2></div>
            {load(zones, 3, |list| if list.is_empty() {
                view! { <EmptyState icon="globe" title=t("settings.no_zones") body=t("settings.no_zones_body")/> }.into_any()
            } else {
                view! { <div class="table-wrap"><table class="table">
                    <thead><tr><th>{t("settings.col_zone")}</th><th>{t("settings.col_status")}</th><th>{t("settings.col_id")}</th></tr></thead>
                    <tbody>{list.into_iter().map(|z| view! { <tr><td class="cell-main">{z.name}</td><td><Badge tone=status_tone(&z.status) text={ let s = z.status.clone(); move || td("status", &s) }/></td><td class="cell-sub">{z.id}</td></tr> }).collect_view()}</tbody>
                </table></div> }.into_any()
            })}
        </section>

        <section class="panel" aria-labelledby="st-lang">
            <div class="panel__head"><h2 id="st-privacy">{t("settings.privacy")}</h2></div>
            <div class="panel__body stack">
                <p>{t("settings.privacy1")}</p>
                <p>{t("settings.privacy2")}</p>
                <p>{t("settings.privacy3")}</p>
            </div>
        </section>
    }
}
