use crate::api::*;
use crate::components::*;
use crate::i18n::{fmt_num, t, td, ts};
use crate::util::*;
use crate::{tp, tx};
use leptos::prelude::*;
use leptos_meta::Title;

#[component]
pub fn OverviewPage() -> impl IntoView {
    let app = use_app();
    let readiness = use_context::<crate::onboarding::readiness::ReadinessCtx>();
    let guidance = crate::onboarding::Tracker::new(StoredValue::new(app.clone()));
    let tunnels = Resource::new(
        {
            let a = app.clone();
            move || a.ctx()
        },
        move |c| {
            guidance
                .capture_for(&c.account)
                .observe("tunnels.exists", list_tunnels(c), |value| {
                    crate::onboarding::confirmed(!value.is_empty())
                })
        },
    );
    crate::guidance_snapshot!(guidance, tunnels, "tunnels.exists", |value| {
        crate::onboarding::confirmed(!value.is_empty())
    });
    let apps = Resource::new(
        {
            let a = app.clone();
            move || a.ctx()
        },
        move |c| {
            guidance
                .capture_for(&c.account)
                .observe("access.protected", list_apps(c), |value| {
                    crate::onboarding::confirmed(value.iter().any(|v| !v.policies.is_empty()))
                })
        },
    );
    crate::guidance_snapshot!(guidance, apps, "access.protected", |value| {
        crate::onboarding::confirmed(value.iter().any(|v| !v.policies.is_empty()))
    });
    let zones = Resource::new(
        {
            let a = app.clone();
            move || a.ctx()
        },
        move |c| {
            let observation = readiness.map(|r| r.capture(&c.account));
            guidance.capture_for(&c.account).observe(
                "zones.available",
                async move {
                    match observation {
                        Some(receipt) => receipt.zones(list_zones(c)).await,
                        None => list_zones(c).await,
                    }
                },
                |value| {
                    if value.iter().any(|z| z.status == "active") {
                        crate::onboarding::state::TaskState::Satisfied
                    } else {
                        crate::onboarding::state::TaskState::Domain
                    }
                },
            )
        },
    );
    crate::guidance_snapshot!(guidance, zones, "zones.available", |value| if value
        .iter()
        .any(|v| v.status == "active")
    {
        crate::onboarding::state::TaskState::Satisfied
    } else {
        crate::onboarding::state::TaskState::Domain
    });
    let policies = Resource::new(
        {
            let a = app.clone();
            move || a.ctx()
        },
        move |c| {
            guidance
                .capture_for(&c.account)
                .observe("policies.exists", list_policies(c), |value| {
                    crate::onboarding::confirmed(!value.is_empty())
                })
        },
    );
    crate::guidance_snapshot!(guidance, policies, "policies.exists", |value| {
        crate::onboarding::confirmed(!value.is_empty())
    });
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
        <Title text=move || ts("overview.page_title")/>
        <PageHead title=t("overview.title") sub=t("overview.sub")>
            <button class="btn btn--secondary" on:click=refresh><Icon name="refresh" small=true/>{t("common.refresh")}</button>
            <a class="btn btn--primary" href="/pages"><Icon name="rocket" small=true/>{t("overview.quick_deploy")}</a>
        </PageHead>

        <crate::onboarding::GettingStarted/>
        <section class="panel" aria-label=t("overview.connection")>
            <div class="panel__body row between">
                <div class="row">
                    <Badge tone="ok" text=t("overview.connected") live=true/>
                    <span>{name}</span>
                </div>
                <span class="muted" style="font-size:14px">
                    {move || if has_refresh { ts("overview.renews") } else if minutes > 0 { tx!("overview.expires", minutes = minutes) } else { ts("overview.lifetime_unknown") }}
                    " · " {move || tp!("overview.scopes", granted)}
                </span>
            </div>
        </section>

        <section class="stat-grid" aria-label=t("overview.totals")>
            <a class="panel stat card-link" href="/tunnels" style="flex-direction:column;align-items:flex-start">
                <span class="stat__label">{t("overview.stat.tunnels")}</span>
                <Suspense fallback=|| view! { <span class="skeleton" style="width:60px;height:36px"></span> }>
                    {move || tunnels.get().map(|r| match r {
                        Ok(list) => { let healthy = list.iter().filter(|x| x.status == "healthy").count(); view! { <span class="stat__value">{fmt_num(list.len() as u64)}</span><span class="stat__sub">{move || tx!("overview.stat.healthy", n = fmt_num(healthy as u64))}</span> }.into_any() }
                        Err(e) => view! { <span class="stat__sub">{e.text()}</span> }.into_any(),
                    })}
                </Suspense>
            </a>
            <a class="panel stat card-link" href="/applications" style="flex-direction:column;align-items:flex-start">
                <span class="stat__label">{t("overview.stat.apps")}</span>
                <Suspense fallback=|| view! { <span class="skeleton" style="width:60px;height:36px"></span> }>
                    {move || apps.get().map(|r| match r {
                        Ok(a) => view! { <span class="stat__value">{fmt_num(a.len() as u64)}</span><span class="stat__sub">{t("overview.stat.apps_sub")}</span> }.into_any(),
                        Err(e) => view! { <span class="stat__sub">{e.text()}</span> }.into_any(),
                    })}
                </Suspense>
            </a>
            <a class="panel stat card-link" href="/policies" style="flex-direction:column;align-items:flex-start">
                <span class="stat__label">{t("overview.stat.policies")}</span>
                <Suspense fallback=|| view! { <span class="skeleton" style="width:60px;height:36px"></span> }>
                    {move || policies.get().map(|r| match r {
                        Ok(p) => view! { <span class="stat__value">{fmt_num(p.len() as u64)}</span><span class="stat__sub">{t("overview.stat.policies_sub")}</span> }.into_any(),
                        Err(e) => view! { <span class="stat__sub">{e.text()}</span> }.into_any(),
                    })}
                </Suspense>
            </a>
            <a class="panel stat card-link" href="/dns" style="flex-direction:column;align-items:flex-start">
                <span class="stat__label">{t("overview.stat.zones")}</span>
                <Suspense fallback=|| view! { <span class="skeleton" style="width:60px;height:36px"></span> }>
                    {move || zones.get().map(|r| match r {
                        Ok(z) => view! { <span class="stat__value">{fmt_num(z.len() as u64)}</span><span class="stat__sub">{t("overview.stat.zones_sub")}</span> }.into_any(),
                        Err(e) => view! { <span class="stat__sub">{e.text()}</span> }.into_any(),
                    })}
                </Suspense>
            </a>
        </section>

        <div class="grid-2">
            <section class="panel" aria-labelledby="ov-tunnels">
                <div class="panel__head"><h2 id="ov-tunnels">{t("overview.stat.tunnels")}</h2><a class="btn btn--ghost btn--sm" href="/tunnels?new=1"><Icon name="plus" small=true/>{t("overview.new")}</a></div>
                {load(tunnels, 4, |list| if list.is_empty() {
                    view! { <EmptyState icon="tunnel" title=t("overview.tunnels_empty_title") body=t("overview.tunnels_empty_body")><a class="btn btn--primary" href="/tunnels?new=1">{t("overview.tunnels_create")}</a></EmptyState> }.into_any()
                } else {
                    view! { <div class="table-wrap"><table class="table"><tbody>
                        {list.into_iter().take(6).map(|tn| {
                            let st = tn.status.clone();
                            let tone = status_tone(&tn.status);
                            let live = tn.status == "healthy";
                            view! { <tr>
                                <td><span class="cell-main">{tn.name}</span><div class="cell-sub">{tn.id}</div></td>
                                <td class="cell-actions"><Badge tone=tone text=Signal::derive(move || td("status", &st)) live=live/></td>
                            </tr> }
                        }).collect_view()}
                    </tbody></table></div> }.into_any()
                })}
            </section>
            <section class="panel" aria-labelledby="ov-apps">
                <div class="panel__head"><h2 id="ov-apps">{t("overview.apps_title")}</h2><a class="btn btn--ghost btn--sm" href="/applications?new=1"><Icon name="plus" small=true/>{t("overview.new")}</a></div>
                {load(apps, 4, |list| if list.is_empty() {
                    view! { <EmptyState icon="shield" title=t("overview.apps_empty_title") body=t("overview.apps_empty_body")><a class="btn btn--primary" href="/applications?new=1">{t("overview.apps_add")}</a></EmptyState> }.into_any()
                } else {
                    view! { <div class="table-wrap"><table class="table"><tbody>
                        {list.into_iter().take(6).map(|a| {
                            let raw = a.app_type.clone();
                            view! { <tr>
                                <td><span class="cell-main">{a.name}</span><div class="cell-sub">{a.destinations.first().cloned().unwrap_or_default()}</div></td>
                                <td class="cell-actions"><Badge tone="plain" text=Signal::derive(move || {
                                    let l = td("overview.apptype", &raw);
                                    if l == raw { raw.replace('_', "-") } else { l }
                                })/></td>
                            </tr> }
                        }).collect_view()}
                    </tbody></table></div> }.into_any()
                })}
            </section>
        </div>

        <section aria-label=t("overview.shortcuts") class="stat-grid">
            <a class="card-link" href="/tunnels?new=1"><span class="icon-box"><Icon name="tunnel"/></span><div><b>{t("overview.sc.tunnel")}</b><span>{t("overview.sc.tunnel_sub")}</span></div></a>
            <a class="card-link" href="/applications?new=1"><span class="icon-box"><Icon name="shield"/></span><div><b>{t("overview.sc.app")}</b><span>{t("overview.sc.app_sub")}</span></div></a>
            <a class="card-link" href="/dns?new=1"><span class="icon-box"><Icon name="globe"/></span><div><b>{t("overview.sc.dns")}</b><span>{t("overview.sc.dns_sub")}</span></div></a>
            <a class="card-link" href="/rules?new=1"><span class="icon-box"><Icon name="redirect"/></span><div><b>{t("overview.sc.redirect")}</b><span>{t("overview.sc.redirect_sub")}</span></div></a>
        </section>
    }
}
