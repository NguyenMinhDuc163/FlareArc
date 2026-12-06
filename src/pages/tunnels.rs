use crate::api::*;
use crate::components::*;
use crate::i18n::{srv, t, t as tt, td, ts};
use crate::logic::{
    ingress, install,
    install::{Arch, Os},
};
use crate::model::*;
use crate::util::*;
use crate::{tp, tx};
use leptos::prelude::*;
use leptos_meta::Title;
use leptos_router::hooks::use_query_map;

#[component]
pub fn TunnelsPage() -> impl IntoView {
    let app = use_ap();
    let guidance = crate::onboarding::Tracker::new(app);
    let tab = RwSignal::new("tunnels");
    let search = RwSignal::new(String::new());
    let tunnels = Resource::new(
        move || app.ctx(),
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
    let detail: RwSignal<Option<Tunnel>> = RwSignal::new(None);
    let detail_open = RwSignal::new(false);
    let new_open = RwSignal::new(false);
    let q = use_query_map();
    Effect::new(move |_| {
        if q.get().get("new").is_some() {
            new_open.set(true);
        }
    });
    let open_detail = move |t: Tunnel| {
        detail.set(Some(t));
        detail_open.set(true);
    };

    view! {
        <Title text=move || format!("{} | FlareArc", ts("tunnels.title"))/>
        <PageHead title=t("tunnels.title") sub=t("tunnels.sub") tooltip="tip.tunnels">
            <button class="btn btn--secondary" on:click=move |_| tunnels.refetch()><Icon name="refresh" small=true/>{t("common.refresh")}</button>
            <button data-tour="tunnels.create" class="btn btn--primary" on:click=move |_| new_open.set(true)><Icon name="plus" small=true/>{t("tunnels.new")}</button>
        </PageHead>

        <div class="tabs" role="tablist" aria-label=t("tunnels.tabs_aria")>
            <button role="tab" aria-selected=move || (tab.get() == "tunnels").to_string() on:click=move |_| tab.set("tunnels")>{t("tunnels.title")}</button>
            <button data-tour="tunnels.page.private" role="tab" aria-selected=move || (tab.get() == "routes").to_string() on:click=move |_| tab.set("routes")>{t("tunnels.tab_private")}</button>
        </div>

        <Show when=move || tab.get() == "tunnels" fallback=move || view! { <PrivateRoutes tunnels/> }>
            <div class="toolbar">
                <div class="search"><Icon name="search"/><input class="input" type="search" placeholder=t("tunnels.search_ph") aria-label=t("tunnels.search_aria") prop:value=move || search.get() on:input=move |e| search.set(event_target_value(&e))/></div>
            </div>
            <section class="panel" aria-label=t("tunnels.title")>
                {load(tunnels, 5, move |list| {
                    let needle = search.get().to_lowercase();
                    let shown: Vec<Tunnel> = list.iter().filter(|t| needle.is_empty() || t.name.to_lowercase().contains(&needle) || t.id.contains(&needle)).cloned().collect();
                    if list.is_empty() {
                        view! { <EmptyState icon="tunnel" title=t("tunnels.empty.title") body=t("tunnels.empty.body")><button class="btn btn--primary" on:click=move |_| new_open.set(true)>{t("tunnels.empty.create")}</button></EmptyState> }.into_any()
                    } else if shown.is_empty() {
                        view! { <EmptyState icon="search" title=t("tunnels.nomatch.title") body=t("tunnels.nomatch.body")/> }.into_any()
                    } else {
                        view! { <div class="table-wrap" data-tour-list="tunnels"><table class="table">
                            <thead><tr><th>{t("common.name")}</th><th>{t("common.status")}</th><th>{t("tunnels.th.managed")}</th><th>{t("tunnels.th.since")}</th><th></th></tr></thead>
                            <tbody>
                                {shown.into_iter().map(|t| {
                                    let t2 = t.clone();
                                    let remote = t.config_src == "cloudflare";
                                    let at = t.conns_active_at.clone();
                                    let st = t.status.clone();
                                    view! { <tr>
                                    <td><button data-tour="tunnels.select" data-tour-choice="" class="row-link" on:click=move |_| open_detail(t2.clone())>{t.name.clone()}</button><div class="cell-sub">{t.id.clone()}</div></td>
                                    <td><Badge tone=status_tone(&t.status) text=move || td("status", &st) live={t.status == "healthy"}/></td>
                                    <td>{move || if remote { ts("tunnels.managed.remote") } else { ts("tunnels.managed.local") }}</td>
                                    <td class="muted">{move || at.as_deref().map(short_time).unwrap_or_else(|| ts("tunnels.never_connected"))}</td>
                                    <td class="cell-actions"><button class="btn btn--secondary btn--sm" on:click={ let t3 = t.clone(); move |_| open_detail(t3.clone()) }>{tt("tunnels.manage")}</button></td>
                                </tr> }}).collect_view()}
                            </tbody>
                        </table></div> }.into_any()
                    }
                })}
            </section>
        </Show>

        <NewTunnel open=new_open tunnels on_created=Callback::new(move |t: Tunnel| { open_detail(t); })/>
        <Drawer open=detail_open title=Signal::derive(move || detail.get().map(|t| t.name).unwrap_or_default()) sub=String::new() wide=true>
            {move || detail.get().map(|t| view! { <TunnelDetail t tunnels open=detail_open/> })}
        </Drawer>
    }
}

#[component]
fn NewTunnel(
    open: RwSignal<bool>,
    tunnels: Resource<Result<Vec<Tunnel>, AppError>>,
    on_created: Callback<Tunnel>,
) -> impl IntoView {
    let app = use_ap();
    let guidance = crate::onboarding::Tracker::new(app);
    let name = RwSignal::new(String::new());
    let busy = RwSignal::new(false);
    let err = RwSignal::new(String::new());
    let submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let n = name.get_untracked();
        if n.trim().is_empty() {
            err.set(ts("tunnels.new.err_name"));
            return;
        }
        err.set(String::new());
        let c = app.ctx();
        run(
            app,
            busy,
            async move {
                guidance
                    .capture_action_for(&c.account)
                    .observe("tunnels.exists", create_tunnel(c, n), |_value| {
                        crate::onboarding::state::TaskState::Satisfied
                    })
                    .await
            },
            move |t| {
                app.ok(&ts("tunnels.new.ok"));
                name.set(String::new());
                open.set(false);
                tunnels.refetch();
                on_created.run(t);
            },
        );
    };
    view! {
        <Drawer open title=t("tunnels.new") sub=String::new()>
            <form class="drawer__body" on:submit=submit>
                <p class="muted">{t("tunnels.new.desc")}</p>
                <Field tour="tunnels.name" label=t("tunnels.new.name") hint=t("tunnels.new.name_hint")>
                    <input class="input" prop:value=move || name.get() on:input=move |e| name.set(event_target_value(&e)) maxlength="100" autocomplete="off" aria-invalid=move || (!err.get().is_empty()).to_string()/>
                </Field>
                <p class="form-status" role="status" style="color:var(--bad)">{move || srv(&err.get())}</p>
                <div class="drawer__foot" style="margin:auto calc(-1 * var(--s-5)) calc(-1 * var(--s-5))">
                    <button type="button" class="btn btn--secondary" on:click=move |_| open.set(false)>{t("common.cancel")}</button>
                    <button data-tour="tunnels.submit" type="submit" class="btn btn--primary" class:is-busy=move || busy.get() disabled=move || busy.get()>{t("tunnels.new.submit")}</button>
                </div>
            </form>
        </Drawer>
    }
}

#[component]
fn TunnelDetail(
    t: Tunnel,
    tunnels: Resource<Result<Vec<Tunnel>, AppError>>,
    open: RwSignal<bool>,
) -> impl IntoView {
    let tab = RwSignal::new("install");
    let remote = t.config_src == "cloudflare";
    let id = t.id.clone();
    let st = t.status.clone();
    view! {
        <div class="drawer__body">
            <div class="row between">
                <div class="row"><Badge tone=status_tone(&t.status) text=move || td("status", &st) live={t.status == "healthy"}/><span class="mono muted" style="font-size:13px">{t.id.clone()}</span></div>
                <CopyButton text=Signal::derive({ let i = t.id.clone(); move || i.clone() }) label=tt("tunnels.detail.copy_id")/>
            </div>
            <div class="tabs" role="tablist" aria-label=tt("tunnels.detail.aria")>
                <button role="tab" aria-selected=move || (tab.get() == "install").to_string() on:click=move |_| tab.set("install")>{tt("tunnels.tab.install")}</button>
                <button data-tour="tunnels.tab.routes" role="tab" aria-selected=move || (tab.get() == "routes").to_string() on:click=move |_| tab.set("routes")>{tt("tunnels.tab.published")}</button>
                <button data-tour="tunnels.tab.connectors" role="tab" aria-selected=move || (tab.get() == "connectors").to_string() on:click=move |_| tab.set("connectors")>{tt("tunnels.tab.connectors")}</button>
                <button role="tab" aria-selected=move || (tab.get() == "diagnose").to_string() on:click=move |_| tab.set("diagnose")>{tt("tunnels.tab.diagnose")}</button>
                <button role="tab" aria-selected=move || (tab.get() == "manage").to_string() on:click=move |_| tab.set("manage")>{tt("tunnels.manage")}</button>
            </div>
            {move || match tab.get() {
                "install" => if remote { view! { <InstallPanel id=id.clone()/> }.into_any() } else { view! { <LocalNote/> }.into_any() },
                "routes" => if remote { view! { <RoutesPanel id=id.clone()/> }.into_any() } else { view! { <LocalNote/> }.into_any() },
                "connectors" => view! { <ConnectorsPanel id=id.clone()/> }.into_any(),
                "diagnose" => view! { <DiagnosePanel tunnel_id=id.clone()/> }.into_any(),
                _ => view! { <ManagePanel t=t.clone() tunnels open/> }.into_any(),
            }}
        </div>
    }
}

#[component]
fn LocalNote() -> impl IntoView {
    view! { <div class="inline-note"><Icon name="info"/><div>{t("tunnels.local_note")}</div></div> }
}

// ------------------------------------------------------------------ install

#[component]
pub(crate) fn InstallPanel(id: String) -> impl IntoView {
    let app = use_ap();
    let os = RwSignal::new(Os::Debian);
    let arch = RwSignal::new(Arch::Amd64);
    let token: RwSignal<Option<String>> = RwSignal::new(None);
    let shown = RwSignal::new(false);
    let busy = RwSignal::new(false);
    let id = StoredValue::new(id);

    let fetch = move |then: Option<Box<dyn FnOnce(String)>>| {
        let c = app.ctx();
        let i = id.get_value();
        run(
            app,
            busy,
            async move { reveal_tunnel_token(c, i).await },
            move |tk| {
                token.set(Some(tk.clone()));
                if let Some(f) = then {
                    f(tk);
                }
            },
        );
    };
    let real = move || install::steps(os.get(), arch.get(), token.get().as_deref());
    let display = move || {
        let r = real();
        match token.get() {
            Some(tk) if !shown.get() => {
                let mask = format!("{}…••••••", tk.chars().take(6).collect::<String>());
                r.into_iter()
                    .map(|mut s| {
                        s.body = s.body.replace(&tk, &mask);
                        s
                    })
                    .collect::<Vec<_>>()
            }
            _ => r,
        }
    };
    let disp_items = move || {
        display()
            .into_iter()
            .enumerate()
            .collect::<Vec<(usize, install::Step)>>()
    };
    let copy_one = move |i: usize| {
        let go = move |tk: Option<String>| {
            let st = install::steps(os.get_untracked(), arch.get_untracked(), tk.as_deref());
            if let Some(s) = st.get(i) {
                copy_text(s.body.clone());
                app.ok(&ts("common.copied"));
            }
        };
        match token.get_untracked() {
            Some(tk) => go(Some(tk)),
            None => fetch(Some(Box::new(move |tk| go(Some(tk))))),
        }
    };
    let copy_all = move |_| {
        let go = move |tk: Option<String>| {
            copy_text(install::script(
                os.get_untracked(),
                arch.get_untracked(),
                tk.as_deref(),
            ));
            app.ok(&ts("tunnels.install.all_copied"));
        };
        match token.get_untracked() {
            Some(tk) => go(Some(tk)),
            None => fetch(Some(Box::new(move |tk| go(Some(tk))))),
        }
    };

    view! {
        <div class="stack">
            <div class="row" role="tablist" aria-label=t("tunnels.install.os_aria")>
                {Os::ALL.into_iter().map(|o| view! {
                    <button role="tab" class="btn btn--sm" class:btn--primary=move || os.get() == o class:btn--secondary=move || os.get() != o aria-selected=move || (os.get() == o).to_string()
                        on:click=move |_| { os.set(o); if let Some(a) = o.arches().first() { if !o.arches().contains(&arch.get_untracked()) { arch.set(*a); } } }>{o.label()}</button>
                }).collect_view()}
            </div>
            {move || { let a = os.get().arches(); (!a.is_empty()).then(|| view! {
                <Field tour="tunnels.install" label=t("tunnels.install.arch") hint=t("tunnels.install.arch_hint")>
                    <select class="select" style="max-width:240px" prop:value=move || arch.get().key() on:change=move |e| { let v = event_target_value(&e); if let Some(x) = a.iter().find(|x| x.key() == v) { arch.set(*x); } }>
                        {a.iter().map(|x| { let x = *x; view! { <option value=x.key() selected=move || arch.get() == x>{x.label()}</option> } }).collect_view()}
                    </select>
                </Field>
            }) }}
            <div class="row between">
                <span class="label">{t("tunnels.install.token")}</span>
                <div class="row">
                    <Show when=move || token.get().is_some() fallback=move || view! { <button class="btn btn--secondary btn--sm" class:is-busy=move || busy.get() on:click=move |_| fetch(None)><Icon name="eye" small=true/>{t("tunnels.install.reveal")}</button> }>
                        <button class="btn btn--secondary btn--sm" on:click=move |_| shown.update(|s| *s = !*s)>
                            {move || if shown.get() { view! { <Icon name="eye-off" small=true/>{t("tunnels.install.hide")} }.into_any() } else { view! { <Icon name="eye" small=true/>{t("tunnels.install.show_full")} }.into_any() }}
                        </button>
                        <button class="btn btn--ghost btn--sm" on:click=move |_| { token.set(None); shown.set(false); }>{t("tunnels.install.forget")}</button>
                    </Show>
                </div>
            </div>
            <div class="inline-note"><Icon name="lock"/><div>{t("tunnels.install.note")}</div></div>
            <div class="stack">
                <For each=disp_items key=|(i, s)| (*i, s.title.clone(), s.body.clone()) let:item>
                    {let (i, s) = item; let title = s.title.clone(); view! {
                        <div class="stack" style="gap:6px">
                            <span class="label">{move || format!("{}. {}", i + 1, srv(&title))}</span>
                            <div class="copybox"><pre tabindex="0"><code>{s.body.clone()}</code></pre>
                                <button class="btn btn--icon" aria-label=t("common.copy_command") on:click=move |_| copy_one(i)><Icon name="copy"/></button></div>
                        </div>
                    }}
                </For>
            </div>
            <div class="actions"><button class="btn btn--primary" on:click=copy_all><Icon name="copy" small=true/>{t("tunnels.install.copy_all")}</button></div>
            <p class="muted" style="font-size:14px">{t("tunnels.install.footnote")}</p>
        </div>
    }
}

// ---------------------------------------------------------------- connectors

#[component]
fn ConnectorsPanel(id: String) -> impl IntoView {
    let app = use_ap();
    let guidance = crate::onboarding::Tracker::new(app);
    let id = StoredValue::new(id);
    let res = Resource::new(
        move || app.ctx(),
        move |c| {
            guidance.capture_action_for(&c.account).observe(
                "tunnels.connected",
                tunnel_connectors(c, id.get_value()),
                |value| crate::onboarding::confirmed(value.iter().any(|c| !c.conns.is_empty())),
            )
        },
    );
    crate::guidance_snapshot!(guidance, res, "tunnels.connected", |value| {
        crate::onboarding::confirmed(value.iter().any(|v| !v.conns.is_empty()))
    });
    view! {
        <div data-tour="tunnels.connectors" class="stack">
            <div class="row between"><span class="muted">{t("tunnels.conn.intro")}</span><button data-tour="tunnels.connectors.refresh" class="btn btn--ghost btn--sm" on:click=move |_| res.refetch()><Icon name="refresh" small=true/>{t("common.refresh")}</button></div>
            <div class="panel">
                {load(res, 3, |list| if list.is_empty() {
                    view! { <EmptyState icon="server" title=t("tunnels.conn.empty.title") body=t("tunnels.conn.empty.body")/> }.into_any()
                } else {
                    view! { <div class="table-wrap"><table class="table">
                        <thead><tr><th>{t("tunnels.conn.th.connector")}</th><th>{t("tunnels.conn.th.version")}</th><th>{t("tunnels.conn.th.started")}</th><th>{t("tunnels.conn.th.edge")}</th></tr></thead>
                        <tbody>{list.into_iter().map(|c| { let ver = c.version.clone(); view! { <tr>
                            <td class="cell-sub">{c.id.chars().take(8).collect::<String>()}</td>
                            <td>{move || ver.clone().unwrap_or_else(|| ts("common.unknown"))}<div class="cell-sub">{c.arch.unwrap_or_default()}</div></td>
                            <td class="muted">{c.run_at.as_deref().map(short_time).unwrap_or_default()}</td>
                            <td><div class="row">{c.conns.into_iter().map(|x| { let colo = x.colo.clone(); view! { <span class="badge badge--plain" title=x.origin_ip.unwrap_or_default()>{move || colo.clone().unwrap_or_else(|| ts("tunnels.conn.edge"))}</span> } }).collect_view()}</div></td>
                        </tr> }}).collect_view()}</tbody></table></div> }.into_any()
                })}
            </div>
        </div>
    }
}

// ---------------------------------------------------------------- manage

#[component]
fn ManagePanel(
    t: Tunnel,
    tunnels: Resource<Result<Vec<Tunnel>, AppError>>,
    open: RwSignal<bool>,
) -> impl IntoView {
    let app = use_ap();
    let id = StoredValue::new(t.id.clone());
    let name = RwSignal::new(t.name.clone());
    let busy = RwSignal::new(false);
    let confirm_open = RwSignal::new(false);
    let typed = RwSignal::new(String::new());
    let deps: RwSignal<Option<TunnelDeps>> = RwSignal::new(None);
    let tname = StoredValue::new(t.name.clone());
    let del_busy = RwSignal::new(false);
    let remote = t.config_src == "cloudflare";
    let last = t.conns_active_at.clone();

    let rename = move |_| {
        let c = app.ctx();
        let (i, n) = (id.get_value(), name.get_untracked());
        run(
            app,
            busy,
            async move { rename_tunnel(c, i, n).await },
            move |_| {
                app.ok(&ts("tunnels.manage.renamed"));
                tunnels.refetch();
            },
        );
    };
    let ask_delete = move |_| {
        typed.set(String::new());
        deps.set(None);
        confirm_open.set(true);
        let c = app.ctx();
        let i = id.get_value();
        leptos::task::spawn_local(async move {
            match deps_of_tunnel(c, i).await {
                Ok(d) => deps.set(Some(d)),
                Err(e) => app.fail(&e),
            }
        });
    };
    let do_delete = Callback::new(move |_| {
        if typed.get_untracked().trim() != tname.get_value() {
            app.ok(&ts("tunnels.manage.type_err"));
            return;
        }
        let c = app.ctx();
        let i = id.get_value();
        run(
            app,
            del_busy,
            async move { delete_tunnel(c, i).await },
            move |_| {
                app.ok(&ts("tunnels.manage.deleted"));
                confirm_open.set(false);
                open.set(false);
                tunnels.refetch();
            },
        );
    });
    view! {
        <div class="stack">
            <form class="stack" on:submit=move |e| { e.prevent_default(); rename(()); }>
                <Field label=tt("tunnels.new.name")><div class="row"><input class="input" style="flex:1" prop:value=move || name.get() on:input=move |e| name.set(event_target_value(&e)) maxlength="100"/><button class="btn btn--secondary" type="submit" class:is-busy=move || busy.get() disabled=move || busy.get()>{tt("tunnels.manage.rename")}</button></div></Field>
            </form>
            <dl class="kv">
                <dt>{tt("tunnels.manage.created")}</dt><dd>{t.created_at.as_deref().map(short_time).unwrap_or_default()}</dd>
                <dt>{tt("tunnels.manage.last")}</dt><dd>{move || last.as_deref().map(short_time).unwrap_or_else(|| ts("tunnels.manage.never"))}</dd>
                <dt>{tt("tunnels.manage.config")}</dt><dd>{move || if remote { ts("tunnels.manage.config_remote") } else { ts("tunnels.manage.config_local") }}</dd>
            </dl>
            <hr style="border:0;border-top:1px solid var(--line);width:100%"/>
            <div class="row between">
                <div><b style="font-weight:500">{tt("tunnels.manage.delete")}</b><p class="muted" style="font-size:14px">{tt("tunnels.manage.delete_desc")}</p></div>
                <button class="btn btn--danger" on:click=ask_delete><Icon name="trash" small=true/>{tt("common.delete")}</button>
            </div>
        </div>
        <Confirm open=confirm_open title=tt("tunnels.manage.confirm_title") confirm=tt("tunnels.manage.delete") danger=true pending=del_busy on_confirm=do_delete>
            {move || match deps.get() {
                None => view! { <p class="muted">{tt("tunnels.manage.checking")}</p> }.into_any(),
                Some(d) => { let n = d.connectors; view! {
                    <div class="stack">
                        {(d.connectors > 0).then(|| view! { <div class="inline-note inline-note--warn"><Icon name="alert"/><div>{move || tp!("tunnels.manage.running", n)}</div></div> })}
                        {(!d.hostnames.is_empty()).then(|| view! { <div><span class="label">{tt("tunnels.manage.hosts")}</span><p class="mono" style="font-size:13px;overflow-wrap:anywhere">{d.hostnames.join(", ")}</p></div> })}
                        {(!d.private_routes.is_empty()).then(|| view! { <div><span class="label">{tt("tunnels.manage.privroutes")}</span><p class="mono" style="font-size:13px">{d.private_routes.join(", ")}</p></div> })}
                        {(d.hostnames.is_empty() && d.private_routes.is_empty() && d.connectors == 0).then(|| view! { <p class="muted">{tt("tunnels.manage.nothing")}</p> })}
                    </div>
                }.into_any() },
            }}
            <Field label=move || tx!("tunnels.manage.type_confirm", name = tname.get_value())>
                <input class="input" prop:value=move || typed.get() on:input=move |e| typed.set(event_target_value(&e)) autocomplete="off"/>
            </Field>
        </Confirm>
    }
}

// ------------------------------------------------------------------- routes

#[derive(Clone, Default)]
struct RuleForm {
    editing: Option<IngressRule>,
    hostname: String,
    path: String,
    protocol: String,
    host: String,
    port: String,
    custom: String,
    no_tls: bool,
    server_name: String,
    host_header: String,
    timeout: String,
    publish: bool,
    zone: String,
    replace: bool,
}

#[component]
fn RoutesPanel(id: String) -> impl IntoView {
    let app = use_ap();
    let guidance = crate::onboarding::Tracker::new(app);
    let id = StoredValue::new(id);
    let bump = RwSignal::new(0u32);
    let cfg = Resource::new(
        move || (app.ctx(), bump.get()),
        move |(c, _)| read_tunnel_config(c, id.get_value()),
    );
    let zone_sel = RwSignal::new(String::new());
    let diag_host: RwSignal<Option<String>> = RwSignal::new(None);
    let form_open = RwSignal::new(false);
    let form = RwSignal::new(RuleForm {
        protocol: "http".into(),
        host: "localhost".into(),
        port: "80".into(),
        ..Default::default()
    });
    let busy = RwSignal::new(false);
    let status = RwSignal::new(String::new());
    let confirm_dns = RwSignal::new(false);
    let confirm_msg = RwSignal::new(String::new());
    let del_target: RwSignal<Option<RuleKey>> = RwSignal::new(None);
    let del_open = RwSignal::new(false);
    let version = RwSignal::new(None::<i64>);

    let new_rule = move |_| {
        status.set(String::new());
        form.set(RuleForm {
            protocol: "http".into(),
            host: "localhost".into(),
            port: "80".into(),
            ..Default::default()
        });
        form_open.set(true);
    };
    let edit_rule = move |r: IngressRule| {
        status.set(String::new());
        let (protocol, host, port, custom) = match ingress::split_service(&r.service) {
            Some((p, h, n)) => (p, h, n.to_string(), String::new()),
            None => (
                "custom".into(),
                String::new(),
                String::new(),
                r.service.clone(),
            ),
        };
        let o = r.origin_request.clone().unwrap_or_default();
        form.set(RuleForm {
            hostname: r.hostname.clone().unwrap_or_default(),
            path: r.path.clone().unwrap_or_default(),
            protocol,
            host,
            port,
            custom,
            no_tls: o
                .get("noTLSVerify")
                .and_then(|v| v.as_bool())
                .unwrap_or(false),
            server_name: o
                .get("originServerName")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .into(),
            host_header: o
                .get("httpHostHeader")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .into(),
            timeout: o
                .get("connectTimeout")
                .and_then(|v| v.as_u64())
                .map(|n| n.to_string())
                .unwrap_or_default(),
            editing: Some(r),
            ..Default::default()
        });
        form_open.set(true);
    };

    // Builds the rule from the form, or explains what is wrong. Logic errors stay English and are
    // mapped with `srv` where they are shown.
    let build = move || -> Result<IngressRule, String> {
        let f = form.get_untracked();
        let service = if f.protocol == "custom" {
            let s = f.custom.trim().to_string();
            ingress::validate_service(&s)?;
            s
        } else {
            let port: u32 = f
                .port
                .trim()
                .parse()
                .map_err(|_| ts("tunnels.routes.err_port"))?;
            let port = crate::logic::validate::port(port)?;
            ingress::service_url(&f.protocol, &f.host, port)?
        };
        let timeout = if f.timeout.trim().is_empty() {
            None
        } else {
            Some(
                f.timeout
                    .trim()
                    .parse::<u32>()
                    .map_err(|_| ts("tunnels.routes.err_timeout"))?,
            )
        };
        let base = f.editing.as_ref().and_then(|e| e.origin_request.clone());
        Ok(IngressRule {
            hostname: Some(f.hostname.clone()),
            path: Some(f.path.clone()).filter(|p| !p.trim().is_empty()),
            service,
            origin_request: ingress::merge_origin_request(
                base,
                f.no_tls,
                &f.server_name,
                &f.host_header,
                timeout,
            ),
            extra: f
                .editing
                .as_ref()
                .map(|e| e.extra.clone())
                .unwrap_or_default(),
        })
    };

    let save = move |replace_dns: bool| {
        let rule = match build() {
            Ok(r) => r,
            Err(e) => {
                status.set(e);
                return;
            }
        };
        let f = form.get_untracked();
        let op = IngressOp::Upsert {
            replace: f.editing.as_ref().map(ingress::key_of),
            rule,
        };
        if f.publish && zone_sel.get_untracked().is_empty() {
            status.set(ts("tunnels.routes.err_no_zone"));
            return;
        }
        let publish = f.publish.then(|| PublishOpts {
            zone_id: Some(zone_sel.get_untracked()),
            replace_conflicting_dns: replace_dns || f.replace,
        });
        status.set(String::new());
        let c = app.ctx();
        let i = id.get_value();
        let v = version.get_untracked();
        if busy.get_untracked() {
            return;
        }
        busy.set(true);
        leptos::task::spawn_local(async move {
            match guidance
                .capture_action_for(&c.account)
                .observe(
                    "tunnels.route",
                    save_ingress(c, i, v, op, publish),
                    |value| {
                        crate::onboarding::confirmed(
                            value.config.ingress.iter().any(|r| r.hostname.is_some()),
                        )
                    },
                )
                .await
            {
                Ok(r) => {
                    let msg = match r.dns.as_ref().map(|d| d.action.as_str()) {
                        Some("created") => ts("tunnels.routes.saved_created"),
                        Some("updated") => ts("tunnels.routes.saved_updated"),
                        _ => ts("tunnels.routes.saved"),
                    };
                    app.ok(&msg);
                    form_open.set(false);
                    confirm_dns.set(false);
                    bump.update(|b| *b += 1);
                }
                Err(AppError::Conflict(m)) if m.contains("CNAME") => {
                    confirm_msg.set(m);
                    confirm_dns.set(true);
                }
                Err(AppError::Conflict(m)) | Err(AppError::Invalid(m)) => status.set(m),
                Err(e) => app.fail(&e),
            }
            busy.set(false);
        });
    };

    let mv = move |key: RuleKey, to: usize| {
        let c = app.ctx();
        let i = id.get_value();
        let v = version.get_untracked();
        run(
            app,
            busy,
            async move {
                guidance
                    .capture_action_for(&c.account)
                    .observe(
                        "tunnels.route",
                        save_ingress(c, i, v, IngressOp::Move { key, to }, None),
                        |value| {
                            crate::onboarding::confirmed(
                                value.config.ingress.iter().any(|r| r.hostname.is_some()),
                            )
                        },
                    )
                    .await
            },
            move |_| bump.update(|b| *b += 1),
        );
    };
    let do_delete = Callback::new(move |_| {
        let Some(key) = del_target.get_untracked() else {
            return;
        };
        let c = app.ctx();
        let i = id.get_value();
        let v = version.get_untracked();
        run(
            app,
            busy,
            async move {
                guidance
                    .capture_action_for(&c.account)
                    .observe(
                        "tunnels.route",
                        save_ingress(c, i, v, IngressOp::Delete(key), None),
                        |value| {
                            crate::onboarding::confirmed(
                                value.config.ingress.iter().any(|r| r.hostname.is_some()),
                            )
                        },
                    )
                    .await
            },
            move |_| {
                app.ok(&ts("tunnels.routes.rm_ok"));
                del_open.set(false);
                bump.update(|b| *b += 1);
            },
        );
    });

    view! {
        <div data-tour="tunnels.routes" class="stack">
            <div class="row between">
                <span class="muted">{t("tunnels.routes.intro")}</span>
                <button data-tour="tunnels.route.add" class="btn btn--primary btn--sm" on:click=new_rule><Icon name="plus" small=true/>{t("tunnels.routes.add")}</button>
            </div>

            <Show when=move || form_open.get()>
                <form class="panel panel__body stack" on:submit=move |e| { e.prevent_default(); save(false); }>
                    <b style="font-weight:500">{move || if form.with(|f| f.editing.is_some()) { ts("tunnels.routes.edit") } else { ts("tunnels.routes.new") }}</b>
                    <div class="form-grid">
                        <Field tour="tunnels.hostname" label=t("tunnels.routes.f_hostname")><input class="input" placeholder="app.example.com" prop:value=move || form.with(|f| f.hostname.clone()) on:input=move |e| form.update(|f| f.hostname = event_target_value(&e)) autocomplete="off"/></Field>
                        <Field help="tunnels.order" label=t("tunnels.routes.f_path") hint=t("tunnels.routes.f_path_hint")><input class="input input--mono" placeholder="/api" prop:value=move || form.with(|f| f.path.clone()) on:input=move |e| form.update(|f| f.path = event_target_value(&e))/></Field>
                        <Field help="tunnels.origin" label=t("tunnels.routes.f_protocol")>
                            <select class="select" prop:value=move || form.with(|f| f.protocol.clone()) on:change=move |e| form.update(|f| f.protocol = event_target_value(&e))>
                                {["http", "https", "ssh", "rdp", "tcp", "vnc", "custom"].into_iter().map(|p| view! { <option value=p selected=move || form.with(|f| f.protocol == p)>{move || if p == "custom" { ts("tunnels.routes.proto_custom") } else { p.to_uppercase() }}</option> }).collect_view()}
                            </select>
                        </Field>
                        <Show when=move || form.with(|f| f.protocol != "custom") fallback=move || view! { <Field help="tunnels.origin" label=t("tunnels.routes.f_service") hint=t("tunnels.routes.f_service_hint") class="span-2"><input class="input input--mono" prop:value=move || form.with(|f| f.custom.clone()) on:input=move |e| form.update(|f| f.custom = event_target_value(&e))/></Field> }>
                            <Field tour="tunnels.origin" label=t("tunnels.routes.f_origin_host")><input class="input" placeholder="localhost" prop:value=move || form.with(|f| f.host.clone()) on:input=move |e| form.update(|f| f.host = event_target_value(&e)) autocomplete="off"/></Field>
                            <Field help="tunnels.origin" label=t("tunnels.routes.f_port")><input class="input" inputmode="numeric" prop:value=move || form.with(|f| f.port.clone()) on:input=move |e| form.update(|f| f.port = event_target_value(&e))/></Field>
                        </Show>
                    </div>
                    <details>
                        <summary class="link" style="cursor:pointer">{t("tunnels.routes.origin_opts")}</summary>
                        <div class="form-grid" style="margin-top:var(--s-4)">
                            <label class="check span-2"><input type="checkbox" prop:checked=move || form.with(|f| f.no_tls) on:change=move |e| form.update(|f| f.no_tls = event_target_checked(&e))/>{t("tunnels.routes.f_no_tls")}</label>
                            <Field help="tunnels.tls" label=t("tunnels.routes.f_sni")><input class="input" prop:value=move || form.with(|f| f.server_name.clone()) on:input=move |e| form.update(|f| f.server_name = event_target_value(&e))/></Field>
                            <Field help="tunnels.host-header" label=t("tunnels.routes.f_host_header")><input class="input" prop:value=move || form.with(|f| f.host_header.clone()) on:input=move |e| form.update(|f| f.host_header = event_target_value(&e))/></Field>
                            <Field help="tunnels.timeout" label=t("tunnels.routes.f_timeout")><input class="input" inputmode="numeric" prop:value=move || form.with(|f| f.timeout.clone()) on:input=move |e| form.update(|f| f.timeout = event_target_value(&e))/></Field>
                        </div>
                    </details>
                    <div class="stack">
                        <label class="check"><input type="checkbox" prop:checked=move || form.with(|f| f.publish) on:change=move |e| form.update(|f| f.publish = event_target_checked(&e))/>{t("tunnels.routes.f_publish")}</label>
                        <Show when=move || form.with(|f| f.publish)>
                            <ZoneHint hostname=Signal::derive(move || form.with(|f| f.hostname.clone())) selected=zone_sel auto=true/>
                        </Show>
                    </div>
                    <p class="form-status" role="status" style="color:var(--bad)">{move || srv(&status.get())}</p>
                    <div class="actions">
                        <button data-tour="tunnels.route.save" class="btn btn--primary" type="submit" class:is-busy=move || busy.get() disabled=move || busy.get()>{t("tunnels.routes.save")}</button>
                        <button class="btn btn--secondary" type="button" on:click=move |_| form_open.set(false)>{t("common.cancel")}</button>
                    </div>
                </form>
            </Show>

            <div class="panel">
                {move || {
                    cfg.get().map(|r| match r {
                        Err(e) => view! { <ErrorState err=e on_retry=Callback::new(move |_| cfg.refetch())/> }.into_any(),
                        Ok(c) => {
                            version.set(c.version);
                            let rules: Vec<IngressRule> = c.ingress.iter().filter(|r| !r.is_catch_all()).cloned().collect();
                            let catch = c.ingress.iter().find(|r| r.is_catch_all()).map(|r| r.service.clone()).unwrap_or_else(|| ingress::CATCH_ALL_SERVICE.into());
                            let raw = serde_json::to_string_pretty(&c).unwrap_or_default();
                            let n = rules.len();
                            view! {
                                <div class="table-wrap"><table class="table">
                                    <thead><tr><th>{t("tunnels.routes.th_hostname")}</th><th>{t("tunnels.routes.th_origin")}</th><th>{t("tunnels.routes.th_options")}</th><th></th></tr></thead>
                                    <tbody>
                                        {rules.into_iter().enumerate().map(|(i, r)| {
                                            let key = ingress::key_of(&r);
                                            let (k1, k2, k3) = (key.clone(), key.clone(), key.clone());
                                            let r2 = r.clone();
                                            let host_d = r.hostname.clone().unwrap_or_default();
                                            let o = r.origin_request.clone().unwrap_or_default();
                                            view! { <tr>
                                                <td><span class="cell-main">{r.hostname.clone().unwrap_or_default()}</span><div class="cell-sub">{r.path.clone().unwrap_or_default()}</div></td>
                                                <td class="mono" style="font-size:13.5px">{r.service.clone()}</td>
                                                <td><div class="row">
                                                    {o.get("noTLSVerify").and_then(|v| v.as_bool()).unwrap_or(false).then(|| view! { <Badge tone="warn" text=t("tunnels.routes.b_no_tls")/> })}
                                                    {o.get("originServerName").is_some().then(|| view! { <Badge tone="plain" text=t("tunnels.routes.b_sni")/> })}
                                                    {o.get("httpHostHeader").is_some().then(|| view! { <Badge tone="plain" text=t("tunnels.routes.b_host_header")/> })}
                                                </div></td>
                                                <td class="cell-actions">
                                                    <button class="btn btn--icon" aria-label=t("tunnels.routes.move_up") disabled=(i == 0) on:click=move |_| mv(k1.clone(), i.saturating_sub(1))><Icon name="arrow-up" small=true/></button>
                                                    <button class="btn btn--icon" aria-label=t("tunnels.routes.move_down") disabled=(i + 1 >= n) on:click=move |_| mv(k2.clone(), i + 1)><Icon name="arrow-down" small=true/></button>
                                                    <button class="btn btn--icon" aria-label=t("tunnels.routes.diag_route") title=t("tunnels.routes.diag_title") on:click=move |_| diag_host.set(Some(host_d.clone()))><Icon name="activity" small=true/></button>
                                                    <button class="btn btn--icon" aria-label=t("tunnels.routes.edit") on:click=move |_| edit_rule(r2.clone())><Icon name="edit" small=true/></button>
                                                    <button class="btn btn--icon" aria-label=t("tunnels.routes.delete") on:click=move |_| { del_target.set(Some(k3.clone())); del_open.set(true); }><Icon name="trash" small=true/></button>
                                                </td>
                                            </tr> }
                                        }).collect_view()}
                                        <tr><td class="muted">{t("tunnels.routes.everything_else")}</td><td class="mono muted" style="font-size:13.5px">{catch}</td><td></td><td></td></tr>
                                    </tbody>
                                </table></div>
                                <details style="padding:var(--s-3) var(--s-5);border-top:1px solid var(--line)"><summary class="link" style="cursor:pointer">{t("tunnels.routes.raw")}</summary><pre class="mono" style="font-size:12.5px;overflow:auto;max-height:320px">{raw}</pre></details>
                            }.into_any()
                        }
                    })
                }}
            </div>
        </div>
        {move || diag_host.get().map(|h| {
            let h2 = h.clone();
            let heading = move || tx!("tunnels.routes.diag_heading", host = h2);
            view! {
                <section class="panel panel__body stack" aria-label=t("tunnels.routes.check_aria")>
                    <div class="row between"><b style="font-weight:500">{heading}</b><button class="btn btn--icon" aria-label=t("tunnels.routes.close_check") on:click=move |_| diag_host.set(None)><Icon name="x" small=true/></button></div>
                    <DiagnosePanel tunnel_id=id.get_value() hostname=h autorun=true/>
                </section>
            }
        })}
        <Confirm open=del_open title=t("tunnels.routes.rm_title") confirm=t("tunnels.routes.rm_btn") danger=true pending=busy on_confirm=do_delete>
            <p>{move || del_target.get().map(|k| ingress::describe(&k)).unwrap_or_default()}{t("tunnels.routes.rm_body")}</p>
        </Confirm>
        <Confirm open=confirm_dns title=t("tunnels.routes.dns_title") confirm=t("tunnels.routes.dns_btn") pending=busy on_confirm=Callback::new(move |_| save(true))>
            <p>{move || srv(&confirm_msg.get())}</p>
        </Confirm>
    }
}

// ------------------------------------------------------------ private routes

#[component]
fn PrivateRoutes(tunnels: Resource<Result<Vec<Tunnel>, AppError>>) -> impl IntoView {
    let app = use_ap();
    let guidance = crate::onboarding::Tracker::new(app);
    let routes = Resource::new(
        move || app.ctx(),
        move |c| {
            guidance.capture_for(&c.account).observe(
                "tunnels.private",
                list_private_routes(c),
                |value| crate::onboarding::confirmed(!value.is_empty()),
            )
        },
    );
    crate::guidance_snapshot!(guidance, routes, "tunnels.private", |value| {
        crate::onboarding::confirmed(!value.is_empty())
    });
    let vnets = Resource::new(move || app.ctx(), |c| virtual_networks(c));
    let open = RwSignal::new(false);
    let editing: RwSignal<Option<String>> = RwSignal::new(None);
    let input = RwSignal::new(PrivateRouteInput::default());
    let busy = RwSignal::new(false);
    let del: RwSignal<Option<PrivateRoute>> = RwSignal::new(None);
    let del_open = RwSignal::new(false);
    let err = RwSignal::new(String::new());

    let add = move |_| {
        editing.set(None);
        err.set(String::new());
        input.set(PrivateRouteInput::default());
        open.set(true);
    };
    let edit = move |r: PrivateRoute| {
        editing.set(Some(r.id.clone()));
        err.set(String::new());
        input.set(PrivateRouteInput {
            network: r.network,
            tunnel_id: r.tunnel_id.unwrap_or_default(),
            comment: r.comment.unwrap_or_default(),
            virtual_network_id: r.virtual_network_id,
        });
        open.set(true);
    };
    let submit = move |e: leptos::ev::SubmitEvent| {
        e.prevent_default();
        let i = input.get_untracked();
        if i.tunnel_id.is_empty() {
            err.set(ts("tunnels.priv.err_tunnel"));
            return;
        }
        err.set(String::new());
        let c = app.ctx();
        let id = editing.get_untracked();
        if busy.get_untracked() {
            return;
        }
        busy.set(true);
        leptos::task::spawn_local(async move {
            let r = match id {
                Some(id) => {
                    guidance
                        .capture_action_for(&c.account)
                        .observe(
                            "tunnels.private",
                            update_private_route(c, id, i),
                            |_value| crate::onboarding::state::TaskState::Satisfied,
                        )
                        .await
                }
                None => {
                    guidance
                        .capture_action_for(&c.account)
                        .observe("tunnels.private", create_private_route(c, i), |_value| {
                            crate::onboarding::state::TaskState::Satisfied
                        })
                        .await
                }
            };
            match r {
                Ok(()) => {
                    app.ok(&ts("tunnels.priv.saved"));
                    open.set(false);
                    routes.refetch();
                }
                Err(AppError::Conflict(m)) | Err(AppError::Invalid(m)) => err.set(m),
                Err(e) => app.fail(&e),
            }
            busy.set(false);
        });
    };
    let do_delete = Callback::new(move |_| {
        let Some(r) = del.get_untracked() else { return };
        let c = app.ctx();
        run(
            app,
            busy,
            async move { delete_private_route(c, r.id).await },
            move |_| {
                app.ok(&ts("tunnels.priv.deleted"));
                del_open.set(false);
                routes.refetch();
            },
        );
    });

    view! {
        <div data-tour="tunnels.private" class="row between">
            <span class="muted">{t("tunnels.priv.intro")}</span>
            <button data-tour="tunnels.private.add" class="btn btn--primary" on:click=add><Icon name="plus" small=true/>{t("tunnels.routes.add")}</button>
        </div>
        <section class="panel" aria-label=t("tunnels.tab_private")>
            {load(routes, 4, move |list| if list.is_empty() {
                view! { <EmptyState icon="server" title=t("tunnels.priv.empty.title") body=t("tunnels.priv.empty.body")/> }.into_any()
            } else {
                view! { <div class="table-wrap"><table class="table">
                    <thead><tr><th>{t("tunnels.priv.th_network")}</th><th>{t("tunnels.priv.th_tunnel")}</th><th>{t("tunnels.priv.th_vnet")}</th><th>{t("tunnels.priv.th_comment")}</th><th></th></tr></thead>
                    <tbody>{list.into_iter().map(|r| { let r1 = r.clone(); let r2 = r.clone(); let vn = r.virtual_network_name.clone(); view! { <tr>
                        <td class="cell-main mono">{r.network.clone()}</td>
                        <td>{r.tunnel_name.clone().unwrap_or_else(|| r.tunnel_id.clone().unwrap_or_default())}</td>
                        <td class="muted">{move || vn.clone().unwrap_or_else(|| ts("tunnels.priv.default"))}</td>
                        <td class="muted">{r.comment.clone().unwrap_or_default()}</td>
                        <td class="cell-actions">
                            <button class="btn btn--icon" aria-label=t("tunnels.routes.edit") on:click=move |_| edit(r1.clone())><Icon name="edit" small=true/></button>
                            <button class="btn btn--icon" aria-label=t("tunnels.routes.delete") on:click=move |_| { del.set(Some(r2.clone())); del_open.set(true); }><Icon name="trash" small=true/></button>
                        </td></tr> }}).collect_view()}</tbody></table></div> }.into_any()
            })}
        </section>
        <Drawer open title=Signal::derive(move || if editing.get().is_some() { ts("tunnels.priv.edit") } else { ts("tunnels.priv.new") }) sub=String::new()>
            <form class="drawer__body" on:submit=submit>
                <Field tour="tunnels.cidr" label=t("tunnels.priv.f_network") hint=t("tunnels.priv.f_network_hint")><input class="input input--mono" prop:value=move || input.with(|i| i.network.clone()) on:input=move |e| input.update(|i| i.network = event_target_value(&e)) autocomplete="off"/></Field>
                <Field label=t("tunnels.priv.th_tunnel")>
                    <Suspense>{move || tunnels.get().map(|r| match r {
                        Ok(list) => view! { <select class="select" prop:value=move || input.with(|i| i.tunnel_id.clone()) on:change=move |e| input.update(|i| i.tunnel_id = event_target_value(&e))>
                            <option value="">{t("tunnels.priv.choose")}</option>
                            {list.into_iter().map(|t| { let id = t.id.clone(); view! { <option value=id.clone() selected=move || input.with(|i| i.tunnel_id == id)>{t.name}</option> } }).collect_view()}
                        </select> }.into_any(),
                        Err(e) => view! { <p class="muted">{e.text()}</p> }.into_any(),
                    })}</Suspense>
                </Field>
                <Field help="tunnels.network" label=t("tunnels.priv.th_vnet") hint=t("tunnels.priv.f_vnet_hint")>
                    <Suspense>{move || vnets.get().map(|r| match r {
                        Ok(list) => view! { <select class="select" prop:value=move || input.with(|i| i.virtual_network_id.clone().unwrap_or_default()) on:change=move |e| { let v = event_target_value(&e); input.update(|i| i.virtual_network_id = Some(v).filter(|v| !v.is_empty())) }>
                            <option value="">{t("tunnels.priv.default")}</option>
                            {list.into_iter().filter(|v| !v.is_default).map(|v| { let id = v.id.clone(); view! { <option value=id.clone() selected=move || input.with(|i| i.virtual_network_id.as_deref() == Some(id.as_str()))>{v.name}</option> } }).collect_view()}
                        </select> }.into_any(),
                        Err(_) => view! { <p class="muted">{t("tunnels.priv.vnet_fail")}</p> }.into_any(),
                    })}</Suspense>
                </Field>
                <Field label=t("tunnels.priv.f_comment")><input class="input" maxlength="100" prop:value=move || input.with(|i| i.comment.clone()) on:input=move |e| input.update(|i| i.comment = event_target_value(&e))/></Field>
                <p class="form-status" role="status" style="color:var(--bad)">{move || srv(&err.get())}</p>
                <div class="drawer__foot" style="margin:auto calc(-1 * var(--s-5)) calc(-1 * var(--s-5))">
                    <button type="button" class="btn btn--secondary" on:click=move |_| open.set(false)>{t("common.cancel")}</button>
                    <button data-tour="tunnels.private.save" type="submit" class="btn btn--primary" class:is-busy=move || busy.get() disabled=move || busy.get()>{t("tunnels.routes.save")}</button>
                </div>
            </form>
        </Drawer>
        <Confirm open=del_open title=t("tunnels.priv.del_title") confirm=t("tunnels.priv.del_btn") danger=true pending=busy on_confirm=do_delete>
            <p>{t("tunnels.priv.del_a")}<b class="mono">{move || del.get().map(|r| r.network).unwrap_or_default()}</b>{t("tunnels.priv.del_b")}</p>
        </Confirm>
    }
}
