use crate::api::*;
use crate::components::*;
use crate::logic::selectors::decision_label;
use crate::model::Selector;
use crate::model::*;
use crate::util::*;
use leptos::prelude::*;
use leptos_meta::Title;
use leptos_router::hooks::use_query_map;

pub type Row = (u32, RwSignal<String>, RwSignal<String>);

const KINDS: [(&str, &str); 8] = [
    ("email", "Email"),
    ("email_domain", "Email domain"),
    ("group", "Access group"),
    ("service_token", "Service token"),
    ("any_service_token", "Any valid service token"),
    ("ip", "IP range"),
    ("country", "Country"),
    ("everyone", "Everyone"),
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
        parts.push(format!("{} include", p.include.len()));
    }
    if !p.require.is_empty() {
        parts.push(format!("{} require", p.require.len()));
    }
    if !p.exclude.is_empty() {
        parts.push(format!("{} exclude", p.exclude.len()));
    }
    parts.join(" · ")
}

#[component]
fn SelectorList(
    #[prop(into)] title: String,
    #[prop(into)] hint: String,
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
                RwSignal::new("email".into()),
                RwSignal::new(String::new()),
            ))
        });
    };
    view! {
        <div class="sel-group">
            <div class="row between"><div><span class="label">{title}</span><div class="hint muted" style="font-size:13px">{hint}</div></div><button type="button" class="btn btn--ghost btn--sm" on:click=add><Icon name="plus" small=true/>"Add rule"</button></div>
            <For each=move || rows.get() key=|r| r.0 let:r>
                {let (id, kind, value) = r; view! {
                    <div class="sel-row">
                        <select class="select" aria-label="Rule type" prop:value=move || kind.get() on:change=move |e| { kind.set(event_target_value(&e)); value.set(String::new()); }>
                            {KINDS.iter().map(|(k, l)| view! { <option value=*k selected=move || kind.get() == *k>{*l}</option> }).collect_view()}
                        </select>
                        {move || match kind.get().as_str() {
                            "any_service_token" | "everyone" => view! { <span class="muted" style="font-size:14px">{if kind.get() == "everyone" { "Matches every visitor" } else { "Any non-revoked token" }}</span> }.into_any(),
                            "group" | "service_token" => {
                                let list = lookups.with_value(|l| if kind.get() == "group" { l.groups.clone() } else { l.service_tokens.clone() });
                                if list.is_empty() {
                                    view! { <input class="input input--mono" aria-label="Id" placeholder="Id" prop:value=move || value.get() on:input=move |e| value.set(event_target_value(&e))/> }.into_any()
                                } else {
                                    view! { <select class="select" aria-label="Choose" prop:value=move || value.get() on:change=move |e| value.set(event_target_value(&e))>
                                        <option value="">"Choose…"</option>
                                        {list.into_iter().map(|n| { let i = n.id.clone(); view! { <option value=i.clone() selected=move || value.get() == i>{n.name}</option> } }).collect_view()}
                                    </select> }.into_any()
                                }
                            }
                            k => {
                                let ph = match k { "email" => "name@example.com", "email_domain" => "example.com", "ip" => "203.0.113.0/24", _ => "VN" };
                                view! { <input class="input" aria-label="Value" placeholder=ph prop:value=move || value.get() on:input=move |e| value.set(event_target_value(&e)) autocomplete="off"/> }.into_any()
                            }
                        }}
                        <button type="button" class="btn btn--icon" aria-label="Remove rule" on:click=move |_| rows.update(|r| r.retain(|x| x.0 != id))><Icon name="x" small=true/></button>
                    </div>
                }}
            </For>
            <For each=raw_items key=|(i, s)| (*i, format!("{:?}", s)) let:item>
                {let (i, s) = item; view! { <div class="row between inline-note"><span class="mono" style="font-size:12.5px;overflow-wrap:anywhere">{serde_json::to_string(&s.to_json()).unwrap_or_default()}</span><button type="button" class="btn btn--icon" aria-label="Remove rule" on:click=move |_| raws.update(|r| { if i < r.len() { r.remove(i); } })><Icon name="x" small=true/></button></div> }}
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
    #[prop(into)] label: String,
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
                    (id, RwSignal::new(k.to_string()), RwSignal::new(v))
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
            local_err.set("Add at least one Include rule with a value.".into());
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
                <Field label="Policy name"><input class="input" maxlength="100" prop:value=move || name.get() on:input=move |e| name.set(event_target_value(&e)) autocomplete="off"/></Field>
                <Field label="Action">
                    <select class="select" prop:value=move || decision.get() on:change=move |e| decision.set(event_target_value(&e))>
                        {["allow", "deny", "bypass", "non_identity"].into_iter().map(|d| view! { <option value=d selected=move || decision.get() == d>{decision_label(d)}</option> }).collect_view()}
                    </select>
                </Field>
            </div>
            <p class="muted" style="font-size:14px">{move || match decision.get().as_str() {
                "allow" => "Allow people who match. Everyone else is denied.",
                "deny" => "Block people who match, whatever other policies say.",
                "bypass" => "Skip Access entirely for matches. Use for health checks and public paths only.",
                _ => "Let machines in with a service token, with no login.",
            }}</p>
            <SelectorList title="Include" hint="Someone must match at least one." rows=inc raws=inc_raw next lookups=lookups.get_value()/>
            <SelectorList title="Require" hint="Someone must match every one of these as well." rows=req raws=req_raw next lookups=lookups.get_value()/>
            <SelectorList title="Exclude" hint="Anyone matching these is turned away." rows=exc raws=exc_raw next lookups=lookups.get_value()/>
            <Show when=opens>
                <div class="inline-note inline-note--warn"><Icon name="alert"/><div>
                    <p>"This policy lets people in without an identity check."</p>
                    <label class="check" style="margin-top:var(--s-2)"><input type="checkbox" on:change=move |e| confirm_open.set(event_target_checked(&e))/>"I understand and want this"</label>
                </div></div>
            </Show>
            <p class="form-status" role="status" style="color:var(--bad)">{move || { let l = local_err.get(); if l.is_empty() { error.get() } else { l } }}</p>
            <div class="actions">
                <button class="btn btn--primary" type="submit" class:is-busy=move || busy.get() disabled=move || busy.get()>{label}</button>
                <button class="btn btn--secondary" type="button" on:click=move |_| on_cancel.run(())>"Cancel"</button>
            </div>
        </form>
    }
}

#[component]
pub fn PoliciesPage() -> impl IntoView {
    let app = use_ap();
    let policies = Resource::new(move || app.ctx(), |c| list_policies(c));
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
                affected.set(a);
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
                Some(id) => update_policy(c, id, input).await,
                None => create_policy(c, input).await,
            };
            match r {
                Ok(_) => {
                    app.ok("Policy saved");
                    open.set(false);
                    policies.refetch();
                }
                Err(AppError::Invalid(m)) | Err(AppError::Conflict(m)) => err.set(m),
                Err(e) => app.fail(&e),
            }
            busy.set(false);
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
                app.ok("Policy deleted");
                del_open.set(false);
                policies.refetch();
            },
        );
    });

    view! {
        <Title text="Policies | FlareArc"/>
        <PageHead title="Policies" sub="Reusable rules that decide who gets through. Attach the same policy to many applications.">
            <button class="btn btn--secondary" on:click=move |_| policies.refetch()><Icon name="refresh" small=true/>"Refresh"</button>
            <button class="btn btn--primary" on:click=move |_| { editing.set(None); err.set(String::new()); open.set(true); }><Icon name="plus" small=true/>"New policy"</button>
        </PageHead>
        <section class="panel" aria-label="Reusable policies">
            {load(policies, 5, move |list| if list.is_empty() {
                view! { <EmptyState icon="policy" title="No reusable policies" body="A policy names who may pass: emails, domains, groups or service tokens. Nothing is allowed until you write one."><button class="btn btn--primary" on:click=move |_| { editing.set(None); open.set(true); }>"Create a policy"</button></EmptyState> }.into_any()
            } else {
                view! { <div class="table-wrap"><table class="table">
                    <thead><tr><th>"Name"</th><th>"Action"</th><th>"Rules"</th><th>"Used by"</th><th></th></tr></thead>
                    <tbody>{list.into_iter().map(|p| { let (p1, p2, p3) = (p.clone(), p.clone(), p.clone()); view! { <tr>
                        <td><button class="row-link" on:click=move |_| edit(p1.clone())>{p.name.clone()}</button><div class="cell-sub">{p.id.clone()}</div></td>
                        <td><Badge tone=match p.decision.as_str() { "allow" => "ok", "deny" => "bad", "bypass" => "warn", _ => "info" } text=decision_label(&p.decision)/></td>
                        <td class="muted">{rule_summary(&p)}</td>
                        <td class="muted">{plural(p3.app_count.unwrap_or(0), "application", "applications")}</td>
                        <td class="cell-actions"><button class="btn btn--icon" aria-label="Edit policy" on:click=move |_| edit(p2.clone())><Icon name="edit" small=true/></button>
                            <button class="btn btn--icon" aria-label="Delete policy" on:click=move |_| { del.set(Some(p.clone())); del_open.set(true); }><Icon name="trash" small=true/></button></td>
                    </tr> }}).collect_view()}</tbody></table></div> }.into_any()
            })}
        </section>
        <Drawer open title=Signal::derive(move || if editing.get().is_some() { "Edit policy".to_string() } else { "New policy".to_string() }) sub=String::new() wide=true>
            <div class="drawer__body">
                {move || { let a = affected.get(); (!a.is_empty()).then(|| view! { <div class="inline-note inline-note--warn"><Icon name="alert"/><div>"Saving changes this policy for: "<b>{a.join(", ")}</b></div></div> }) }}
                <Suspense fallback=|| view! { <SkeletonRows n=4/> }>
                    {move || lookups.get().map(|r| {
                        let l = r.unwrap_or_default();
                        let init = editing.get();
                        view! { <PolicyEditor initial=init lookups=l busy=busy error=err label="Save policy" on_submit=submit on_cancel=Callback::new(move |_| open.set(false))/> }
                    })}
                </Suspense>
            </div>
        </Drawer>
        <Confirm open=del_open title="Delete this policy?" confirm="Delete policy" danger=true pending=busy on_confirm=do_delete>
            <p><b>{move || del.get().map(|p| p.name).unwrap_or_default()}</b>" will be removed. Cloudflare blocks the delete if an application still uses it."</p>
        </Confirm>
    }
}
