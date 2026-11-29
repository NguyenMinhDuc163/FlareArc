use crate::api::*;
use crate::components::*;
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
        <Title text="Settings | FlareArc"/>
        <PageHead title="Settings" sub="Your Cloudflare connection, what it can reach and how to end it.">
            <button class="btn btn--secondary" on:click=move |_| zones.refetch()><Icon name="refresh" small=true/>"Refresh"</button>
        </PageHead>

        <div class="grid-2">
            <section class="panel" aria-labelledby="st-conn">
                <div class="panel__head"><h2 id="st-conn">"Connection"</h2><Badge tone="ok" text="Connected" live=true/></div>
                <div class="panel__body">
                    <dl class="kv">
                        <dt>"Selected account"</dt><dd>{name}</dd>
                        <dt>"Account id"</dt><dd class="mono">{ let a = app.clone(); move || a.account.get() }</dd>
                        <dt>"Accounts granted"</dt><dd>{accounts.len()}</dd>
                        <dt>"Renewal"</dt><dd>{if has_refresh { "Refresh token held in server memory".to_string() } else { format!("No refresh token. Access ends in about {minutes} min") }}</dd>
                    </dl>
                    <p class="hint muted" style="margin-top:var(--s-4);font-size:14px">"The access token never reaches your browser. Add permissions by disconnecting and connecting again; Cloudflare shows the consent screen each time."</p>
                    <div class="actions" style="margin-top:var(--s-5)">
                        <form method="post" action="/auth/logout">
                            <input type="hidden" name="csrf" value=csrf/>
                            <button class="btn btn--danger" type="submit"><Icon name="logout" small=true/>"Disconnect and revoke"</button>
                        </form>
                        <a class="btn btn--secondary" href="https://developers.cloudflare.com/fundamentals/oauth/authorizing-an-application/" target="_blank" rel="noopener noreferrer"><Icon name="external" small=true/>"Manage authorizations at Cloudflare"</a>
                    </div>
                </div>
            </section>

            <section class="panel" aria-labelledby="st-scopes">
                <div class="panel__head"><h2 id="st-scopes">"Granted permissions"</h2></div>
                <div class="panel__body">
                    {if scopes.is_empty() {
                        view! { <p class="muted">"Cloudflare did not list scopes in the token response. Features report a permission error if something is missing."</p> }.into_any()
                    } else {
                        view! { <div class="row">{scopes.into_iter().map(|s| view! { <span class="badge badge--plain mono">{s}</span> }).collect_view()}</div> }.into_any()
                    }}
                    <p class="muted" style="margin-top:var(--s-4);font-size:14px">"When a call returns 403, the matching screen names the missing permission instead of falling back to another credential."</p>
                </div>
            </section>
        </div>

        <section class="panel" aria-labelledby="st-zones">
            <div class="panel__head"><h2 id="st-zones">"Zones in this account"</h2></div>
            {load(zones, 3, |list| if list.is_empty() {
                view! { <EmptyState icon="globe" title="No zones visible" body="Either the account has no zones or the grant does not include zone read access."/> }.into_any()
            } else {
                view! { <div class="table-wrap"><table class="table">
                    <thead><tr><th>"Zone"</th><th>"Status"</th><th>"Id"</th></tr></thead>
                    <tbody>{list.into_iter().map(|z| view! { <tr><td class="cell-main">{z.name}</td><td><Badge tone=status_tone(&z.status) text=z.status.clone()/></td><td class="cell-sub">{z.id}</td></tr> }).collect_view()}</tbody>
                </table></div> }.into_any()
            })}
        </section>

        <section class="panel" aria-labelledby="st-privacy">
            <div class="panel__head"><h2 id="st-privacy">"What this server keeps"</h2></div>
            <div class="panel__body stack">
                <p>"OAuth tokens are held in this server's memory for your session only. Nothing is written to a database or disk, and no token is placed in a cookie or sent to your browser. The cookie carries an opaque session id."</p>
                <p>"Restarting the server ends every session. It does not revoke tokens at Cloudflare; Disconnect does."</p>
                <p>"The person who runs this server can use your token for the length of the session, within the permissions you approved. You can host FlareArc yourself and revoke access at any time."</p>
            </div>
        </section>
    }
}
