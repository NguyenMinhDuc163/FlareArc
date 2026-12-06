use super::policies::PolicyEditor;
use crate::api::*;
use crate::components::*;
use crate::i18n::{srv, t, td, ts};
use crate::model::*;
use crate::util::*;
use leptos::prelude::*;
use leptos_meta::Title;
use leptos_router::hooks::use_query_map;

const DURATIONS: [(&str, &str); 7] = [
    ("30m", "access.dur.30m"),
    ("1h", "access.dur.1h"),
    ("6h", "access.dur.6h"),
    ("12h", "access.dur.12h"),
    ("24h", "access.dur.24h"),
    ("168h", "access.dur.168h"),
    ("720h", "access.dur.720h"),
];

fn type_label(t: &str) -> &'static str {
    match t {
        "self_hosted" => "access.type.self_hosted",
        "ssh" => "access.type.ssh",
        "vnc" => "access.type.vnc",
        "rdp" => "access.type.rdp",
        "saas" => "access.type.saas",
        "bookmark" => "access.type.bookmark",
        "infrastructure" => "access.type.infrastructure",
        _ => "access.type.other",
    }
}

#[component]
pub fn ApplicationsPage() -> impl IntoView {
    let app = use_ap();
    let guidance = crate::onboarding::Tracker::new(app);
    let apps = Resource::new(
        move || app.ctx(),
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
    let lookups = Resource::new(move || app.ctx(), |c| access_options(c));
    let search = RwSignal::new(String::new());
    let open = RwSignal::new(false);
    let editing: RwSignal<Option<AccessApp>> = RwSignal::new(None);
    let del: RwSignal<Option<AccessApp>> = RwSignal::new(None);
    let del_open = RwSignal::new(false);
    let busy = RwSignal::new(false);
    let q = use_query_map();
    Effect::new(move |_| {
        if q.get().get("new").is_some() {
            editing.set(None);
            open.set(true);
        }
    });

    let do_delete = Callback::new(move |_| {
        let Some(a) = del.get_untracked() else { return };
        let c = app.ctx();
        run(
            app,
            busy,
            async move { delete_app(c, a.id).await },
            move |_| {
                app.ok(&ts("access.apps.deleted"));
                del_open.set(false);
                apps.refetch();
            },
        );
    });

    view! {
        <Title text=move || format!("{} | FlareArc", ts("access.apps.title"))/>
        <PageHead title=t("access.apps.title") sub=t("access.apps.sub") tooltip="tip.applications">
            <button class="btn btn--secondary" on:click=move |_| apps.refetch()><Icon name="refresh" small=true/>{t("common.refresh")}</button>
            <button data-tour="access.create" class="btn btn--primary" on:click=move |_| { editing.set(None); open.set(true); }><Icon name="plus" small=true/>{t("access.apps.new")}</button>
        </PageHead>
        <crate::onboarding::readiness::RequirementCheck requirement=crate::readiness::Requirement::ZeroTrust/>
        <div class="toolbar"><div class="search"><Icon name="search"/><input class="input" type="search" placeholder=t("access.apps.search_ph") aria-label=t("access.apps.search") prop:value=move || search.get() on:input=move |e| search.set(event_target_value(&e))/></div></div>
        <section class="panel" aria-label=t("access.apps.title")>
            {load(apps, 5, move |list| {
                let needle = search.get().to_lowercase();
                let total = list.len();
                let shown: Vec<AccessApp> = list.into_iter().filter(|a| needle.is_empty() || a.name.to_lowercase().contains(&needle) || a.destinations.iter().any(|d| d.to_lowercase().contains(&needle))).collect();
                if total == 0 {
                    view! { <EmptyState icon="shield" title=t("access.apps.empty_title") body=t("access.apps.empty_body")><button class="btn btn--primary" on:click=move |_| { editing.set(None); open.set(true); }>{t("access.apps.protect")}</button></EmptyState> }.into_any()
                } else if shown.is_empty() {
                    view! { <EmptyState icon="search" title=t("access.apps.nomatch_title") body=t("access.apps.nomatch_body")/> }.into_any()
                } else {
                    view! { <div class="table-wrap"><table class="table">
                        <thead><tr><th>{t("access.apps.col_app")}</th><th>{t("common.type")}</th><th>{t("access.policies.title")}</th><th>{t("access.apps.col_session")}</th><th></th></tr></thead>
                        <tbody>{shown.into_iter().map(|a| { let (a1, a2, a3) = (a.clone(), a.clone(), a.clone()); let browser = matches!(a.app_type.as_str(), "ssh" | "vnc") && a.destinations.first().is_some(); let href = format!("https://{}", a.destinations.first().cloned().unwrap_or_default().split('/').next().unwrap_or("")); view! { <tr>
                            <td><button class="row-link" on:click=move |_| { editing.set(Some(a1.clone())); open.set(true); }>{a.name.clone()}</button><div class="cell-sub">{a.destinations.join(", ")}</div></td>
                            <td><Badge tone="plain" text=t(type_label(&a.app_type))/></td>
                            <td>{if a.policies.is_empty() { view! { <Badge tone="warn" text=t("access.apps.no_policy")/> }.into_any() } else { view! { <div class="row">{a.policies.iter().take(3).map(|p| { let d = p.decision.clone(); view! { <span class="badge badge--plain">{move || td("access.decision", &d)}": "{p.name.clone()}</span> } }).collect_view()}</div> }.into_any() }}</td>
                            <td class="muted">{a.session_duration.clone().unwrap_or_default()}</td>
                            <td class="cell-actions">
                                {browser.then(|| view! { <a class="btn btn--icon" href=href.clone() target="_blank" rel="noopener noreferrer" aria-label=t("access.apps.open_browser")><Icon name="external" small=true/></a> })}
                                {a2.supported.then(|| { let a = a2.clone(); view! { <button class="btn btn--icon" aria-label=t("access.apps.edit") on:click=move |_| { editing.set(Some(a.clone())); open.set(true); }><Icon name="edit" small=true/></button> } })}
                                <button class="btn btn--icon" aria-label=t("access.apps.delete") on:click=move |_| { del.set(Some(a3.clone())); del_open.set(true); }><Icon name="trash" small=true/></button>
                            </td></tr> }}).collect_view()}</tbody></table></div> }.into_any()
                }
            })}
        </section>

        <Drawer open title=Signal::derive(move || editing.get().map(|a| a.name).unwrap_or_else(|| ts("access.apps.new"))) sub=String::new() wide=true>
            <Suspense fallback=|| view! { <div class="drawer__body"><SkeletonRows n=6/></div> }>
                {move || lookups.get().map(|r| view! { <AppForm lookups=r.unwrap_or_default() editing open apps/> })}
            </Suspense>
        </Drawer>
        <Confirm open=del_open title=t("access.apps.del_title") confirm=t("access.apps.delete") danger=true pending=busy on_confirm=do_delete>
            <p><b>{move || del.get().map(|a| a.name).unwrap_or_default()}</b>" "{t("access.apps.del_body")}</p>
        </Confirm>
    }
}

#[component]
fn AppForm(
    lookups: AccessLookups,
    editing: RwSignal<Option<AccessApp>>,
    open: RwSignal<bool>,
    apps: Resource<Result<Vec<AccessApp>, AppError>>,
) -> impl IntoView {
    let app = use_ap();
    let guidance = crate::onboarding::Tracker::new(app);
    let init = editing.get_untracked();
    let name = RwSignal::new(init.as_ref().map(|a| a.name.clone()).unwrap_or_default());
    let kind = RwSignal::new(
        init.as_ref()
            .map(|a| a.app_type.clone())
            .unwrap_or_else(|| "self_hosted".into()),
    );
    let hosts = RwSignal::new(
        init.as_ref()
            .map(|a| a.destinations.join("\n"))
            .unwrap_or_default(),
    );
    let duration = RwSignal::new(
        init.as_ref()
            .and_then(|a| a.session_duration.clone())
            .unwrap_or_else(|| "24h".into()),
    );
    let idps = RwSignal::new(
        init.as_ref()
            .map(|a| a.allowed_idps.clone())
            .unwrap_or_default(),
    );
    let launcher = RwSignal::new(
        init.as_ref()
            .and_then(|a| a.app_launcher_visible)
            .unwrap_or(true),
    );
    let auto = RwSignal::new(
        init.as_ref()
            .and_then(|a| a.auto_redirect_to_identity)
            .unwrap_or(false),
    );
    let reusable_ids: Vec<String> = lookups.policies.iter().map(|p| p.id.clone()).collect();
    let selected = RwSignal::new(
        init.as_ref()
            .map(|a| {
                a.policies
                    .iter()
                    .filter(|p| reusable_ids.contains(&p.id))
                    .map(|p| p.id.clone())
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default(),
    );
    let busy = RwSignal::new(false);
    let status = RwSignal::new(String::new());
    let id = init.as_ref().map(|a| a.id.clone());
    let lookups = StoredValue::new(lookups);
    let id_s = StoredValue::new(id.clone());

    let submit = move |e: leptos::ev::SubmitEvent| {
        e.prevent_default();
        status.set(String::new());
        let input = AccessAppInput {
            name: name.get_untracked(),
            app_type: kind.get_untracked(),
            destinations: hosts.get_untracked().lines().map(str::to_string).collect(),
            session_duration: duration.get_untracked(),
            allowed_idps: idps.get_untracked(),
            app_launcher_visible: launcher.get_untracked(),
            auto_redirect_to_identity: auto.get_untracked(),
            policy_ids: selected.get_untracked(),
        };
        let c = app.ctx();
        let id = id_s.get_value();
        if busy.get_untracked() {
            return;
        }
        busy.set(true);
        leptos::task::spawn_local(async move {
            let r = match id {
                Some(id) => guidance
                    .capture_action_for(&c.account)
                    .observe("access.app.saved", update_app(c, id, input), |_| {
                        crate::onboarding::state::TaskState::Satisfied
                    })
                    .await
                    .map(|_| ()),
                None => guidance
                    .capture_action_for(&c.account)
                    .observe("access.app.saved", create_app(c, input), |_| {
                        crate::onboarding::state::TaskState::Satisfied
                    })
                    .await
                    .map(|_| ()),
            };
            match r {
                Ok(()) => {
                    app.ok(&ts("access.apps.saved"));
                    open.set(false);
                    apps.refetch();
                }
                Err(AppError::Invalid(m)) | Err(AppError::Conflict(m)) => status.set(m),
                Err(e) => app.fail(&e),
            }
            busy.set(false);
        });
    };
    let sel_items = move || {
        selected
            .get()
            .into_iter()
            .enumerate()
            .collect::<Vec<(usize, String)>>()
    };
    let names = move |pid: &str| {
        lookups.with_value(|l| {
            l.policies
                .iter()
                .find(|p| p.id == pid)
                .map(|p| p.name.clone())
                .unwrap_or_else(|| pid.to_string())
        })
    };
    let move_sel = move |i: usize, up: bool| {
        selected.update(|s| {
            let j = if up { i.wrapping_sub(1) } else { i + 1 };
            if j < s.len() {
                s.swap(i, j);
            }
        })
    };

    view! {
        <div class="drawer__body">
        <form id="app-form" class="stack" style="gap:var(--s-5)" on:submit=submit>
            <div class="form-grid">
                <Field tour="access.name" label=t("access.apps.f_name")><input class="input" maxlength="100" prop:value=move || name.get() on:input=move |e| name.set(event_target_value(&e)) autocomplete="off"/></Field>
                <Field label=t("common.type")>
                    <select class="select" prop:value=move || kind.get() on:change=move |e| kind.set(event_target_value(&e))>
                        <option value="self_hosted" selected=move || kind.get() == "self_hosted">{t("access.apps.opt_web")}</option>
                        <option value="ssh" selected=move || kind.get() == "ssh">{t("access.apps.opt_ssh")}</option>
                        <option value="vnc" selected=move || kind.get() == "vnc">{t("access.apps.opt_vnc")}</option>
                    </select>
                </Field>
                <Field tour="access.hostname" label=t("access.apps.f_hosts") hint=t("access.apps.f_hosts_hint") class="span-2">
                    <input class="input input--mono" placeholder="app.example.com" prop:value=move || hosts.get() on:input=move |e| hosts.set(event_target_value(&e))/>
                    <ZoneHint hostname=Signal::derive(move || hosts.get().lines().next().unwrap_or("").trim().split('/').next().unwrap_or("").to_string()) selected=RwSignal::new(String::new()) quiet=true/>
                </Field>
                <Field help="access.session" tour="access.policy" label=t("access.apps.f_duration")>
                    <select class="select" prop:value=move || duration.get() on:change=move |e| duration.set(event_target_value(&e))>
                        {DURATIONS.iter().map(|(v, l)| view! { <option value=*v selected=move || duration.get() == *v>{t(*l)}</option> }).collect_view()}
                        {move || { let d = duration.get(); (!DURATIONS.iter().any(|(v, _)| *v == d)).then(|| view! { <option value=d.clone() selected=true>{d.clone()}</option> }) }}
                    </select>
                </Field>
                <div class="field"><span class="label">{t("access.apps.f_visibility")}</span>
                    <label class="check" style="height:40px"><input type="checkbox" prop:checked=move || launcher.get() on:change=move |e| launcher.set(event_target_checked(&e))/>{t("access.apps.f_launcher")}</label>
                </div>
            </div>

            <div class="field"><span class="label">{t("access.apps.f_login")}</span>
                {move || { let l = lookups.get_value().idps; if l.is_empty() { view! { <p class="muted" style="font-size:14px">{t("access.apps.idp_all")}</p> }.into_any() } else {
                    view! { <div class="stack" style="gap:var(--s-2)">
                        <p class="hint muted" style="font-size:13px">{t("access.apps.idp_hint")}</p>
                        {l.into_iter().map(|p| { let pid = p.id.clone(); let pid2 = p.id.clone(); view! { <label class="check"><input type="checkbox" prop:checked=move || idps.get().contains(&pid) on:change=move |e| { let on = event_target_checked(&e); idps.update(|v| { v.retain(|x| x != &pid2); if on { v.push(pid2.clone()); } }); }/>{p.name}</label> }}).collect_view()}
                        <Show when=move || idps.get().len() == 1><label class="check"><input type="checkbox" prop:checked=move || auto.get() on:change=move |e| auto.set(event_target_checked(&e))/>{t("access.apps.f_auto")}</label></Show>
                    </div> }.into_any() } }}
            </div>

            <div class="field"><span class="label">{t("access.apps.f_reusable")}</span>
                <p class="hint muted" style="font-size:13px">{t("access.apps.f_reusable_hint")}</p>
                <div class="stack" style="gap:var(--s-2)">
                    <For each=sel_items key=|(i, id)| (*i, id.clone()) let:item>
                        {let (i, pid) = item; let label = names(&pid); let pid2 = pid.clone(); view! {
                            <div class="row between inline-note"><span>{format!("{}. {}", i + 1, label)}</span>
                                <span class="row" style="gap:2px">
                                    <button type="button" class="btn btn--icon" aria-label=t("access.apps.move_up") on:click=move |_| move_sel(i, true)><Icon name="arrow-up" small=true/></button>
                                    <button type="button" class="btn btn--icon" aria-label=t("access.apps.move_down") on:click=move |_| move_sel(i, false)><Icon name="arrow-down" small=true/></button>
                                    <button type="button" class="btn btn--icon" aria-label=t("access.apps.detach") on:click=move |_| selected.update(|s| s.retain(|x| x != &pid2))><Icon name="x" small=true/></button>
                                </span></div> }}
                    </For>
                    {move || { let avail: Vec<NamedId> = lookups.get_value().policies.into_iter().filter(|p| !selected.get().contains(&p.id)).collect();
                        if avail.is_empty() { view! { <span class="muted" style="font-size:14px">{move || ts(if lookups.get_value().policies.is_empty() { "access.apps.no_reusable" } else { "access.apps.all_attached" })}</span> }.into_any() }
                        else { view! { <select class="select" aria-label=t("access.apps.attach") on:change=move |e| { let v = event_target_value(&e); if !v.is_empty() { selected.update(|s| s.push(v)); } }>
                            <option value="">{t("access.apps.attach_ph")}</option>
                            {avail.into_iter().map(|p| view! { <option value=p.id.clone()>{p.name}</option> }).collect_view()}
                        </select> }.into_any() } }}
                </div>
            </div>

            <p class="form-status" role="status" style="color:var(--bad)">{move || srv(&status.get())}</p>
        </form>
        {id.clone().map(|aid| view! { <AppPolicies app_id=aid lookups=lookups.get_value()/> })}
        </div>
        <div class="drawer__foot">
            <button type="button" class="btn btn--secondary" on:click=move |_| open.set(false)>{t("common.cancel")}</button>
            <button data-tour="access.save" type="submit" form="app-form" class="btn btn--primary" class:is-busy=move || busy.get() disabled=move || busy.get()>{t("access.apps.save")}</button>
        </div>
    }
}

/// Policies that belong to this one application (not reusable).
#[component]
fn AppPolicies(app_id: String, lookups: AccessLookups) -> impl IntoView {
    let app = use_ap();
    let aid = StoredValue::new(app_id);
    let list = Resource::new(
        move || app.ctx(),
        move |c| list_app_policies(c, aid.get_value()),
    );
    let form: RwSignal<Option<Option<AccessPolicy>>> = RwSignal::new(None);
    let busy = RwSignal::new(false);
    let err = RwSignal::new(String::new());
    let lookups = StoredValue::new(lookups);
    let submit = Callback::new(move |input: AccessPolicyInput| {
        let c = app.ctx();
        let a = aid.get_value();
        let pid = form.get_untracked().flatten().map(|p| p.id);
        if busy.get_untracked() {
            return;
        }
        busy.set(true);
        err.set(String::new());
        leptos::task::spawn_local(async move {
            match save_app_policy(c, a, pid, input).await {
                Ok(_) => {
                    app.ok(&ts("access.policy.saved"));
                    form.set(None);
                    list.refetch();
                }
                Err(AppError::Invalid(m)) | Err(AppError::Conflict(m)) => err.set(m),
                Err(e) => app.fail(&e),
            }
            busy.set(false);
        });
    });
    let remove = move |p: AccessPolicy| {
        let (c, a) = (app.ctx(), aid.get_value());
        run(
            app,
            busy,
            async move { delete_app_policy(c, a, p.id).await },
            move |_| {
                app.ok(&ts("access.policy.removed"));
                list.refetch();
            },
        );
    };
    view! {
        <div class="field"><div class="row between"><span class="label">{t("access.apps.own_title")}</span><button type="button" class="btn btn--ghost btn--sm" on:click=move |_| { err.set(String::new()); form.set(Some(None)); }><Icon name="plus" small=true/>{t("common.add")}</button></div>
            {load(list, 2, move |ps| if ps.is_empty() { view! { <p class="muted" style="font-size:14px">{t("access.apps.own_none")}</p> }.into_any() } else {
                view! { <div class="stack" style="gap:var(--s-2)">{ps.into_iter().map(|p| { let (p1, p2) = (p.clone(), p.clone()); view! { <div class="row between inline-note"><span>{let d = p.decision.clone(); move || td("access.decision", &d)}": "{p.name.clone()}</span><span class="row" style="gap:2px">
                    <button type="button" class="btn btn--icon" aria-label=t("access.policy.edit") on:click=move |_| { err.set(String::new()); form.set(Some(Some(p1.clone()))); }><Icon name="edit" small=true/></button>
                    <button type="button" class="btn btn--icon" aria-label=t("access.policy.delete") on:click=move |_| remove(p2.clone())><Icon name="trash" small=true/></button></span></div> }}).collect_view()}</div> }.into_any() })}
            {move || form.get().map(|init| view! { <div class="panel panel__body" style="margin-top:var(--s-3)"><PolicyEditor initial=init lookups=lookups.get_value() busy=busy error=err label=t("access.policy.save") on_submit=submit on_cancel=Callback::new(move |_| form.set(None))/></div> })}
        </div>
    }
}
