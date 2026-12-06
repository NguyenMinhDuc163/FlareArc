use crate::api::*;
use crate::components::*;
use crate::i18n::{srv, t, td, ts};
use crate::model::Selector;
use crate::model::*;
use crate::util::*;
use crate::{tp, tx};
use leptos::prelude::*;
use leptos_meta::Title;
use leptos_router::hooks::use_query_map;

pub type Row = (u32, ArcRwSignal<String>, ArcRwSignal<String>);

const KINDS: [(&str, &str); 8] = [
    ("email", "access.kind.email"),
    ("email_domain", "access.kind.email_domain"),
    ("group", "access.kind.group"),
    ("service_token", "access.kind.service_token"),
    ("any_service_token", "access.kind.any_service_token"),
    ("ip", "access.kind.ip"),
    ("country", "access.kind.country"),
    ("everyone", "access.kind.everyone"),
];

fn to_row(s: &Selector) -> Option<(&'static str, String)> {
    Some(match s {
        Selector::Email(v) => ("email", v.clone()),
        Selector::EmailDomain(v) => ("email_domain", v.clone()),
        Selector::Group(v) => ("group", v.clone()),
        Selector::ServiceToken(v) => ("service_token", v.clone()),
        Selector::AnyServiceToken => ("any_service_token", String::new()),
        Selector::Everyone => ("everyone", String::new()),
        Selector::Ip(v) => ("ip", v.clone()),
        Selector::Country(v) => ("country", v.clone()),
        Selector::Raw(_) => return None,
    })
}

fn to_selector(kind: &str, value: &str) -> Option<Selector> {
    let v = value.trim().to_string();
    Some(match kind {
        "email" if !v.is_empty() => Selector::Email(v),
        "email_domain" if !v.is_empty() => Selector::EmailDomain(v),
        "group" if !v.is_empty() => Selector::Group(v),
        "service_token" if !v.is_empty() => Selector::ServiceToken(v),
        "ip" if !v.is_empty() => Selector::Ip(v),
        "country" if !v.is_empty() => Selector::Country(v),
        "any_service_token" => Selector::AnyServiceToken,
        "everyone" => Selector::Everyone,
        _ => return None,
    })
}

fn rule_summary(p: &AccessPolicy) -> String {
    let mut parts = vec![];
    if !p.include.is_empty() {
        parts.push(tx!("access.rule.include", n = p.include.len()));
    }
    if !p.require.is_empty() {
        parts.push(tx!("access.rule.require", n = p.require.len()));
    }
    if !p.exclude.is_empty() {
        parts.push(tx!("access.rule.exclude", n = p.exclude.len()));
    }
    parts.join(" · ")
}

#[component]
fn SelectorList(
    #[prop(into)] title: Signal<String>,
    #[prop(into)] hint: Signal<String>,
    rows: RwSignal<Vec<Row>>,
    raws: RwSignal<Vec<Selector>>,
    next: RwSignal<u32>,
    lookups: AccessLookups,
) -> impl IntoView {
    let lookups = StoredValue::new(lookups);
    let raw_items = move || {
        raws.get()
            .into_iter()
            .enumerate()
            .collect::<Vec<(usize, Selector)>>()
    };
    let add = move |_| {
        let id = next.get_untracked();
        next.set(id + 1);
        rows.update(|r| {
            r.push((
                id,
                ArcRwSignal::new("email".into()),
                ArcRwSignal::new(String::new()),
            ))
        });
    };
    view! {
        <div data-tour="policies.selectors" class="sel-group">
            <div class="row between"><div><span class="label">{move || title.get()}</span><div class="hint muted" style="font-size:13px">{move || hint.get()}</div></div><button type="button" class="btn btn--ghost btn--sm" on:click=add><Icon name="plus" small=true/>{t("access.sel.add")}</button></div>
            <For each=move || rows.get() key=|r| r.0 let:r>
                {let (id, kind, value) = r; let kind = RwSignal::from(kind); let value = RwSignal::from(value); view! {
                    <div class="sel-row">
                        <select class="select" aria-label=t("access.sel.type") prop:value=move || kind.get() on:change=move |e| { kind.set(event_target_value(&e)); value.set(String::new()); }>
                            {KINDS.iter().map(|(k, l)| view! { <option value=*k selected=move || kind.get() == *k>{t(*l)}</option> }).collect_view()}
                        </select>
                        {move || match kind.get().as_str() {
                            "any_service_token" | "everyone" => view! { <span class="muted" style="font-size:14px">{t(if kind.get() == "everyone" { "access.sel.everyone_hint" } else { "access.sel.any_token_hint" })}</span> }.into_any(),
                            "group" | "service_token" => {
                                let list = lookups.with_value(|l| if kind.get() == "group" { l.groups.clone() } else { l.service_tokens.clone() });
                                if list.is_empty() {
                                    view! { <input class="input input--mono" aria-label=t("access.sel.id") placeholder=t("access.sel.id") prop:value=move || value.get() on:input=move |e| value.set(event_target_value(&e))/> }.into_any()
                                } else {
                                    view! { <select class="select" aria-label=t("access.sel.choose") prop:value=move || value.get() on:change=move |e| value.set(event_target_value(&e))>
                                        <option value="">{t("access.sel.choose")}</option>
                                        {list.into_iter().map(|n| { let i = n.id.clone(); view! { <option value=i.clone() selected=move || value.get() == i>{n.name}</option> } }).collect_view()}
                                    </select> }.into_any()
                                }
                            }
                            k => {
                                let ph = match k { "email" => "name@example.com", "email_domain" => "example.com", "ip" => "203.0.113.0/24", _ => "VN" };
                                view! { <input class="input" aria-label=t("access.sel.value") placeholder=ph prop:value=move || value.get() on:input=move |e| value.set(event_target_value(&e)) autocomplete="off"/> }.into_any()
                            }
                        }}
                        <button type="button" class="btn btn--icon" aria-label=t("access.sel.remove") on:click=move |_| rows.update(|r| r.retain(|x| x.0 != id))><Icon name="x" small=true/></button>
                    </div>
                }}
            </For>
            <For each=raw_items key=|(i, s)| (*i, format!("{:?}", s)) let:item>
                {let (i, s) = item; view! { <div class="row between inline-note"><span class="mono" style="font-size:12.5px;overflow-wrap:anywhere">{serde_json::to_string(&s.to_json()).unwrap_or_default()}</span><button type="button" class="btn btn--icon" aria-label=t("access.sel.remove") on:click=move |_| raws.update(|r| { if i < r.len() { r.remove(i); } })><Icon name="x" small=true/></button></div> }}
            </For>
        </div>
    }
}

/// Create/edit form for one policy. Rules the editor cannot express are kept and shown as raw JSON.
#[component]
pub fn PolicyEditor(
    initial: Option<AccessPolicy>,
    lookups: AccessLookups,
    #[prop(into)] busy: Signal<bool>,
    #[prop(into)] error: Signal<String>,
    #[prop(into)] label: Signal<String>,
    on_submit: Callback<AccessPolicyInput>,
    on_cancel: Callback<()>,
) -> impl IntoView {
    let next = RwSignal::new(1u32);
    let mk =
        |list: &[Selector], next: RwSignal<u32>| -> (RwSignal<Vec<Row>>, RwSignal<Vec<Selector>>) {
            let rows = list
                .iter()
                .filter_map(to_row)
                .map(|(k, v)| {
                    let id = next.get_untracked();
                    next.set(id + 1);
                    (id, ArcRwSignal::new(k.to_string()), ArcRwSignal::new(v))
                })
                .collect::<Vec<_>>();
            let raws = list
                .iter()
                .filter(|s| matches!(s, Selector::Raw(_)))
                .cloned()
                .collect::<Vec<_>>();
            (RwSignal::new(rows), RwSignal::new(raws))
        };
    let init = initial.unwrap_or(AccessPolicy {
        id: String::new(),
        name: String::new(),
        decision: "allow".into(),
        include: vec![],
        exclude: vec![],
        require: vec![],
        reusable: true,
        app_count: None,
    });
    let name = RwSignal::new(init.name.clone());
    let decision = RwSignal::new(init.decision.clone());
    let (inc, inc_raw) = mk(&init.include, next);
    let (exc, exc_raw) = mk(&init.exclude, next);
    let (req, req_raw) = mk(&init.require, next);
    let confirm_open = RwSignal::new(false);
    let local_err = RwSignal::new(String::new());
    let lookups = StoredValue::new(lookups);

    let collect = move |rows: RwSignal<Vec<Row>>, raws: RwSignal<Vec<Selector>>| -> Vec<Selector> {
        rows.get_untracked()
            .iter()
            .filter_map(|(_, k, v)| to_selector(&k.get_untracked(), &v.get_untracked()))
            .chain(raws.get_untracked())
            .collect()
    };
    let opens = move || {
        let d = decision.get();
        d == "bypass" || (d == "allow" && inc.get().iter().any(|(_, k, _)| k.get() == "everyone"))
    };
    let submit = move |e: leptos::ev::SubmitEvent| {
        e.prevent_default();
        let incl = collect(inc, inc_raw);
        if incl.is_empty() {
            local_err.set(ts("access.policy.need_include"));
            return;
        }
        local_err.set(String::new());
        on_submit.run(AccessPolicyInput {
            name: name.get_untracked(),
            decision: decision.get_untracked(),
            include: incl,
            exclude: collect(exc, exc_raw),
            require: collect(req, req_raw),
            confirm_open: confirm_open.get_untracked(),
        });
    };
    view! {
            <form class="stack" on:submit=submit>
                <div class="form-grid">
                    <Field tour="policies.name" label=t("access.policy.f_name")><input class="input" maxlength="100" prop:value=move || name.get() on:input=move |e| name.set(event_target_value(&e)) autocomplete="off"/></Field>
                    <Field help="policies.action" tour="policies.action" label=t("access.policy.f_action")>
                        <select class="select" prop:value=move || decision.get() on:change=move |e| decision.set(event_target_value(&e))>
                            {["allow", "deny", "bypass", "non_identity"].into_iter().map(|d| view! { <option value=d selected=move || decision.get() == d>{move || td("access.decision", d)}</option> }).collect_view()}
                        </select>
                    </Field>
                </div>
                <p class="muted" style="font-size:14px">{move || match decision.get().as_str() {
                    "allow" => ts("access.policy.hint_allow"),
    "deny" => ts("access.policy.hint_deny"),
    "bypass" => ts("access.policy.hint_bypass"),
    _ => ts("access.policy.hint_service"),
                }}</p>
                <SelectorList title=t("access.sel.include") hint=t("access.sel.include_hint") rows=inc raws=inc_raw next lookups=lookups.get_value()/>
                <SelectorList title=t("access.sel.require") hint=t("access.sel.require_hint") rows=req raws=req_raw next lookups=lookups.get_value()/>
                <SelectorList title=t("access.sel.exclude") hint=t("access.sel.exclude_hint") rows=exc raws=exc_raw next lookups=lookups.get_value()/>
                <Show when=opens>
                    <div class="inline-note inline-note--warn"><Icon name="alert"/><div>
                        <p>{t("access.policy.open_warn")}</p>
                        <label class="check" style="margin-top:var(--s-2)"><input type="checkbox" on:change=move |e| confirm_open.set(event_target_checked(&e))/>{t("access.policy.open_confirm")}</label>
                    </div></div>
                </Show>
                <p class="form-status" role="status" style="color:var(--bad)">{move || { let l = local_err.get(); if l.is_empty() { srv(&error.get()) } else { l } }}</p>
                <div class="actions">
                    <button data-tour="policies.save" class="btn btn--primary" type="submit" class:is-busy=move || busy.get() disabled=move || busy.get()>{move || label.get()}</button>
                    <button class="btn btn--secondary" type="button" on:click=move |_| on_cancel.run(())>{t("common.cancel")}</button>
                </div>
            </form>
        }
}

#[component]
pub fn PoliciesPage() -> impl IntoView {
    let app = use_ap();
    let guidance = crate::onboarding::Tracker::new(app);
    let policies = Resource::new(
        move || app.ctx(),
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
    let lookups = Resource::new(move || app.ctx(), |c| access_options(c));
    let open = RwSignal::new(false);
    let editing: RwSignal<Option<AccessPolicy>> = RwSignal::new(None);
    let affected: RwSignal<Vec<String>> = RwSignal::new(vec![]);
    let busy = RwSignal::new(false);
    let err = RwSignal::new(String::new());
    let del: RwSignal<Option<AccessPolicy>> = RwSignal::new(None);
    let del_open = RwSignal::new(false);
    let q = use_query_map();
    Effect::new(move |_| {
        if q.get().get("new").is_some() {
            editing.set(None);
            open.set(true);
        }
    });

    let edit = move |p: AccessPolicy| {
        err.set(String::new());
        affected.set(vec![]);
        let (c, id) = (app.ctx(), p.id.clone());
        leptos::task::spawn_local(async move {
            if let Ok(a) = apps_using_policy(c, id).await {
                if !affected.is_disposed() {
                    affected.set(a);
                }
            }
        });
        editing.set(Some(p));
        open.set(true);
    };
    let submit = Callback::new(move |input: AccessPolicyInput| {
        let c = app.ctx();
        let id = editing.get_untracked().map(|p| p.id);
        if busy.get_untracked() {
            return;
        }
        busy.set(true);
        err.set(String::new());
        leptos::task::spawn_local(async move {
            let r = match id {
                Some(id) => {
                    guidance
                        .capture_action_for(&c.account)
                        .observe("policies.exists", update_policy(c, id, input), |_value| {
                            crate::onboarding::state::TaskState::Satisfied
                        })
                        .await
                }
                None => {
                    guidance
                        .capture_action_for(&c.account)
                        .observe("policies.exists", create_policy(c, input), |_value| {
                            crate::onboarding::state::TaskState::Satisfied
                        })
                        .await
                }
            };
            if busy.is_disposed() {
                return;
            }
            busy.set(false);
            match r {
                Ok(_) => {
                    app.ok(&ts("access.policy.saved"));
                    open.set(false);
                    policies.refetch();
                }
                Err(AppError::Invalid(m)) | Err(AppError::Conflict(m)) => err.set(m),
                Err(e) => app.fail(&e),
            }
        });
    });
    let do_delete = Callback::new(move |_| {
        let Some(p) = del.get_untracked() else { return };
        let c = app.ctx();
        run(
            app,
            busy,
            async move { delete_policy(c, p.id).await },
            move |_| {
                app.ok(&ts("access.policy.deleted"));
                del_open.set(false);
                policies.refetch();
            },
        );
    });

    view! {
        <Title text=move || format!("{} | FlareArc", ts("access.policies.title"))/>
        <PageHead title=t("access.policies.title") sub=t("access.policies.sub") tooltip="tip.policies">
            <button class="btn btn--secondary" on:click=move |_| policies.refetch()><Icon name="refresh" small=true/>{t("common.refresh")}</button>
            <button data-tour="policies.create" class="btn btn--primary" on:click=move |_| { editing.set(None); err.set(String::new()); open.set(true); }><Icon name="plus" small=true/>{t("access.policy.new")}</button>
        </PageHead>
        <crate::onboarding::readiness::RequirementCheck requirement=crate::readiness::Requirement::ZeroTrust/>
        <section class="panel" aria-label=t("access.policies.reusable")>
            {load(policies, 5, move |list| if list.is_empty() {
                view! { <EmptyState icon="policy" title=t("access.policies.empty_title") body=t("access.policies.empty_body")><button data-tour="policies.create" class="btn btn--primary" on:click=move |_| { editing.set(None); open.set(true); }>{t("access.policies.create")}</button></EmptyState> }.into_any()
            } else {
                view! { <div class="table-wrap"><table class="table">
                    <thead><tr><th>{t("common.name")}</th><th>{t("access.policy.f_action")}</th><th>{t("access.policies.col_rules")}</th><th>{t("access.policies.col_used")}</th><th></th></tr></thead>
                    <tbody>{list.into_iter().map(|p| { let (p1, p2, p3, p4) = (p.clone(), p.clone(), p.clone(), p.clone()); let dec = p.decision.clone(); view! { <tr>
                        <td><button class="row-link" on:click=move |_| edit(p1.clone())>{p.name.clone()}</button><div class="cell-sub">{p.id.clone()}</div></td>
                        <td><Badge tone=match p.decision.as_str() { "allow" => "ok", "deny" => "bad", "bypass" => "warn", _ => "info" } text=Signal::derive(move || td("access.decision", &dec))/></td>
                        <td class="muted">{move || rule_summary(&p4)}</td>
                        <td class="muted">{move || tp!("access.policies.used", p3.app_count.unwrap_or(0))}</td>
                        <td class="cell-actions"><button class="btn btn--icon" aria-label=t("access.policy.edit") on:click=move |_| edit(p2.clone())><Icon name="edit" small=true/></button>
                            <button class="btn btn--icon" aria-label=t("access.policy.delete") on:click=move |_| { del.set(Some(p.clone())); del_open.set(true); }><Icon name="trash" small=true/></button></td>
                    </tr> }}).collect_view()}</tbody></table></div> }.into_any()
            })}
        </section>
        <Drawer open title=Signal::derive(move || if editing.get().is_some() { ts("access.policy.edit") } else { ts("access.policy.new") }) sub=String::new() wide=true>
            <div class="drawer__body">
                {move || { let a = affected.get(); (!a.is_empty()).then(|| view! { <div class="inline-note inline-note--warn"><Icon name="alert"/><div>{t("access.policy.affects")}<b>{a.join(", ")}</b></div></div> }) }}
                <Suspense fallback=|| view! { <SkeletonRows n=4/> }>
                    {move || lookups.get().map(|r| {
                        let l = r.unwrap_or_default();
                        let init = editing.get();
                        view! { <PolicyEditor initial=init lookups=l busy=busy error=err label=t("access.policy.save") on_submit=submit on_cancel=Callback::new(move |_| open.set(false))/> }
                    })}
                </Suspense>
            </div>
        </Drawer>
        <Confirm open=del_open title=t("access.policy.del_title") confirm=t("access.policy.delete") danger=true pending=busy on_confirm=do_delete>
            <p><b>{move || del.get().map(|p| p.name).unwrap_or_default()}</b>" "{t("access.policy.del_body")}</p>
        </Confirm>
    }
}
