use crate::api::*;
use crate::components::*;
use crate::util::*;
use leptos::prelude::*;
use leptos_meta::Title;

#[component]
pub fn OverviewPage() -> impl IntoView {
    let app = use_app();
    let tunnels = Resource::new(
        {
            let a = app.clone();
            move || a.ctx()
        },
        |c| list_tunnels(c),
    );
    let apps = Resource::new(
        {
            let a = app.clone();
            move || a.ctx()
        },
        |c| list_apps(c),
    );
    let zones = Resource::new(
        {
            let a = app.clone();
            move || a.ctx()
        },
        |c| list_zones(c),
    );
    let policies = Resource::new(
        {
            let a = app.clone();
            move || a.ctx()
        },
        |c| list_policies(c),
    );
    let refresh = move |_| {
        tunnels.refetch();
        apps.refetch();
        zones.refetch();
        policies.refetch();
    };
    let name = {
        let a = app.clone();
        move || a.account_name()
    };
    let granted = app.scopes.len();
    let minutes = app.expires_in / 60;
    let has_refresh = app.has_refresh;

    view! {
        <Title text="Overview | FlareArc"/>
        <PageHead title="Overview" sub="What is connected, what is protected and what needs attention.">
            <button class="btn btn--secondary" on:click=refresh><Icon name="refresh" small=true/>"Refresh"</button>
            <a class="btn btn--primary" href="/deploy"><Icon name="rocket" small=true/>"Quick Deploy"</a>
        </PageHead>

        <section class="panel" aria-label="Connection">
            <div class="panel__body row between">
                <div class="row">
                    <Badge tone="ok" text="Connected to Cloudflare" live=true/>
                    <span>{name}</span>
                </div>
                <span class="muted" style="font-size:14px">
                    {if has_refresh { "Access renews automatically".to_string() } else if minutes > 0 { format!("Access token expires in about {minutes} min") } else { "Access token lifetime unknown".to_string() }}
                    " · " {granted} " scopes granted"
                </span>
            </div>
        </section>

        <section class="stat-grid" aria-label="Totals">
            <a class="panel stat card-link" href="/tunnels" style="flex-direction:column;align-items:flex-start">
                <span class="stat__label">"Tunnels"</span>
                <Suspense fallback=|| view! { <span class="skeleton" style="width:60px;height:36px"></span> }>
                    {move || tunnels.get().map(|r| match r {
                        Ok(t) => { let healthy = t.iter().filter(|x| x.status == "healthy").count(); view! { <span class="stat__value">{t.len()}</span><span class="stat__sub">{format!("{healthy} healthy")}</span> }.into_any() }
                        Err(e) => view! { <span class="stat__sub">{e.to_string()}</span> }.into_any(),
                    })}
                </Suspense>
            </a>
            <a class="panel stat card-link" href="/applications" style="flex-direction:column;align-items:flex-start">
                <span class="stat__label">"Access applications"</span>
                <Suspense fallback=|| view! { <span class="skeleton" style="width:60px;height:36px"></span> }>
                    {move || apps.get().map(|r| match r {
                        Ok(a) => view! { <span class="stat__value">{a.len()}</span><span class="stat__sub">"protected hostnames"</span> }.into_any(),
                        Err(e) => view! { <span class="stat__sub">{e.to_string()}</span> }.into_any(),
                    })}
                </Suspense>
            </a>
            <a class="panel stat card-link" href="/policies" style="flex-direction:column;align-items:flex-start">
                <span class="stat__label">"Reusable policies"</span>
                <Suspense fallback=|| view! { <span class="skeleton" style="width:60px;height:36px"></span> }>
                    {move || policies.get().map(|r| match r {
                        Ok(p) => view! { <span class="stat__value">{p.len()}</span><span class="stat__sub">"shared across apps"</span> }.into_any(),
                        Err(e) => view! { <span class="stat__sub">{e.to_string()}</span> }.into_any(),
                    })}
                </Suspense>
            </a>
            <a class="panel stat card-link" href="/dns" style="flex-direction:column;align-items:flex-start">
                <span class="stat__label">"Zones"</span>
                <Suspense fallback=|| view! { <span class="skeleton" style="width:60px;height:36px"></span> }>
                    {move || zones.get().map(|r| match r {
                        Ok(z) => view! { <span class="stat__value">{z.len()}</span><span class="stat__sub">"DNS and redirects"</span> }.into_any(),
                        Err(e) => view! { <span class="stat__sub">{e.to_string()}</span> }.into_any(),
                    })}
                </Suspense>
            </a>
        </section>

        <div class="grid-2">
            <section class="panel" aria-labelledby="ov-tunnels">
                <div class="panel__head"><h2 id="ov-tunnels">"Tunnels"</h2><a class="btn btn--ghost btn--sm" href="/tunnels?new=1"><Icon name="plus" small=true/>"New"</a></div>
                {load(tunnels, 4, |list| if list.is_empty() {
                    view! { <EmptyState icon="tunnel" title="No tunnels yet" body="Create a tunnel, install the connector and publish your first hostname."><a class="btn btn--primary" href="/tunnels?new=1">"Create a tunnel"</a></EmptyState> }.into_any()
                } else {
                    view! { <div class="table-wrap"><table class="table"><tbody>
                        {list.into_iter().take(6).map(|t| view! { <tr>
                            <td><span class="cell-main">{t.name}</span><div class="cell-sub">{t.id}</div></td>
                            <td class="cell-actions"><Badge tone=status_tone(&t.status) text=t.status.clone() live={t.status == "healthy"}/></td>
                        </tr> }).collect_view()}
                    </tbody></table></div> }.into_any()
                })}
            </section>
            <section class="panel" aria-labelledby="ov-apps">
                <div class="panel__head"><h2 id="ov-apps">"Applications and domains"</h2><a class="btn btn--ghost btn--sm" href="/applications?new=1"><Icon name="plus" small=true/>"New"</a></div>
                {load(apps, 4, |list| if list.is_empty() {
                    view! { <EmptyState icon="shield" title="Nothing protected yet" body="Put an Access application in front of a hostname so only the right people reach it."><a class="btn btn--primary" href="/applications?new=1">"Add an application"</a></EmptyState> }.into_any()
                } else {
                    view! { <div class="table-wrap"><table class="table"><tbody>
                        {list.into_iter().take(6).map(|a| view! { <tr>
                            <td><span class="cell-main">{a.name}</span><div class="cell-sub">{a.destinations.first().cloned().unwrap_or_default()}</div></td>
                            <td class="cell-actions"><Badge tone="plain" text=a.app_type.replace('_', "-") /></td>
                        </tr> }).collect_view()}
                    </tbody></table></div> }.into_any()
                })}
            </section>
        </div>

        <section aria-label="Shortcuts" class="stat-grid">
            <a class="card-link" href="/tunnels?new=1"><span class="icon-box"><Icon name="tunnel"/></span><div><b>"New tunnel"</b><span>"Token and install commands"</span></div></a>
            <a class="card-link" href="/applications?new=1"><span class="icon-box"><Icon name="shield"/></span><div><b>"New application"</b><span>"Protect a hostname"</span></div></a>
            <a class="card-link" href="/dns?new=1"><span class="icon-box"><Icon name="globe"/></span><div><b>"New DNS record"</b><span>"A, CNAME, TXT and more"</span></div></a>
            <a class="card-link" href="/rules?new=1"><span class="icon-box"><Icon name="redirect"/></span><div><b>"New redirect"</b><span>"Single Redirect rule"</span></div></a>
        </section>
    }
}
