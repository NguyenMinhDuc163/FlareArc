use crate::api::*;
use crate::components::*;
use crate::i18n::{srv, t, ts};
use crate::logic::redirect;
use crate::model::*;
use crate::tx;
use crate::util::*;
use leptos::prelude::*;
use leptos_meta::Title;
use leptos_router::hooks::use_query_map;

#[derive(Clone)]
struct Draft {
    id: Option<String>,
    advanced: bool,
    simple: RedirectForm,
    expression: String,
    dynamic: bool,
    target: String,
    adv_status: u16,
    adv_preserve_query: bool,
    adv_enabled: bool,
    adv_name: String,
}

fn blank() -> Draft {
    Draft {
        id: None,
        advanced: false,
        simple: RedirectForm {
            host: String::new(),
            path_match: PathMatch::Any,
            target_url: "https://".into(),
            preserve_query: true,
            status_code: 301,
            enabled: true,
            ..Default::default()
        },
        expression: String::new(),
        dynamic: false,
        target: String::new(),
        adv_status: 301,
        adv_preserve_query: true,
        adv_enabled: true,
        adv_name: String::new(),
    }
}

fn from_rule(r: &RedirectRule) -> Draft {
    let mut d = blank();
    d.id = Some(r.id.clone());
    match &r.simple {
        Some(f) => d.simple = f.clone(),
        None => {
            d.advanced = true;
            d.expression = r.expression.clone();
            d.dynamic = r.target_expression.is_some();
            d.target = r
                .target_expression
                .clone()
                .or(r.target_value.clone())
                .unwrap_or_default();
            d.adv_status = if redirect::STATUS_CODES.contains(&r.status_code) {
                r.status_code
            } else {
                301
            };
            d.adv_preserve_query = r.preserve_query;
            d.adv_enabled = r.enabled;
            d.adv_name = r.description.clone();
        }
    }
    d
}

fn to_input(d: &Draft) -> RedirectInput {
    if d.advanced {
        RedirectInput::Advanced {
            description: d.adv_name.clone(),
            expression: d.expression.clone(),
            status_code: d.adv_status,
            target_value: (!d.dynamic).then(|| d.target.clone()),
            target_expression: d.dynamic.then(|| d.target.clone()),
            preserve_query: d.adv_preserve_query,
            enabled: d.adv_enabled,
        }
    } else {
        RedirectInput::Simple(d.simple.clone())
    }
}

fn source(r: &RedirectRule) -> String {
    match &r.simple {
        Some(f) => format!(
            "{}{}",
            f.host,
            match f.path_match {
                PathMatch::Any => String::new(),
                PathMatch::Exact => f.path.clone(),
                PathMatch::Prefix => format!("{}*", f.path),
            }
        ),
        None => r.expression.clone(),
    }
}

fn dest(r: &RedirectRule) -> String {
    r.target_value
        .clone()
        .or_else(|| {
            r.target_expression
                .clone()
                .map(|e| tx!("rules.dest_dynamic", e = e))
        })
        .unwrap_or_else(|| ts("rules.dest_list"))
}

#[component]
pub fn RulesPage() -> impl IntoView {
    let app = use_ap();
    let guidance = crate::onboarding::Tracker::new(app);
    let zones = Resource::new(
        move || app.ctx(),
        move |c| {
            guidance
                .capture_for(&c.account)
                .observe("zones.available", list_zones(c), |value| {
                    if value.iter().any(|z| z.status == "active") {
                        crate::onboarding::state::TaskState::Satisfied
                    } else {
                        crate::onboarding::state::TaskState::Domain
                    }
                })
        },
    );
    #[cfg(feature = "hydrate")]
    {
        let refresh_zones = window_event_listener(
            leptos::ev::Custom::<web_sys::Event>::new("flarearc-zones-changed"),
            move |_| zones.refetch(),
        );
        on_cleanup(move || refresh_zones.remove());
    }
    crate::guidance_snapshot!(guidance, zones, "zones.available", |value| if value
        .iter()
        .any(|v| v.status == "active")
    {
        crate::onboarding::state::TaskState::Satisfied
    } else {
        crate::onboarding::state::TaskState::Domain
    });
    let zone = RwSignal::new(String::new());
    default_zone(zone, zones);
    let rules = Resource::new(
        move || (app.ctx(), zone.get()),
        move |(c, z)| async move {
            if z.is_empty() {
                return Ok(RedirectList::default());
            }
            guidance
                .capture_for(&c.account)
                .observe("rules.enabled", redirects_list(c, z), |value| {
                    crate::onboarding::confirmed(value.rules.iter().any(|r| r.enabled))
                })
                .await
        },
    );
    crate::guidance_snapshot!(guidance, rules, "rules.enabled", |value| {
        crate::onboarding::confirmed(value.rules.iter().any(|v| v.enabled))
    });
    let open = RwSignal::new(false);
    let draft = RwSignal::new(blank());
    let busy = RwSignal::new(false);
    let status = RwSignal::new(String::new());
    let sample = RwSignal::new(String::new());
    let dns_note = RwSignal::new(String::new());
    let del: RwSignal<Option<RedirectRule>> = RwSignal::new(None);
    let del_open = RwSignal::new(false);
    let q = use_query_map();
    Effect::new(move |_| {
        if q.get().get("new").is_some() {
            draft.set(blank());
            open.set(true);
        }
    });

    let check_dns = move || {
        let host = draft.with_untracked(|d| d.simple.host.trim().to_ascii_lowercase());
        let z = zone.get_untracked();
        dns_note.set(String::new());
        if host.is_empty()
            || host.starts_with("*.")
            || z.is_empty()
            || draft.with_untracked(|d| d.advanced)
        {
            return;
        }
        let c = app.ctx();
        leptos::task::spawn_local(async move {
            if let Ok(p) = dns_list(
                c,
                z,
                DnsQuery {
                    page: 1,
                    search: host.clone(),
                    rtype: String::new(),
                },
            )
            .await
            {
                let proxied = p
                    .records
                    .iter()
                    .any(|r| r.name.eq_ignore_ascii_case(&host) && r.proxied == Some(true));
                if !proxied {
                    dns_note.set(host);
                }
            }
        });
    };

    let submit = move |e: leptos::ev::SubmitEvent| {
        e.prevent_default();
        status.set(String::new());
        let input = draft.with_untracked(to_input);
        let (c, z, id) = (
            app.ctx(),
            zone.get_untracked(),
            draft.with_untracked(|d| d.id.clone()),
        );
        if busy.get_untracked() {
            return;
        }
        busy.set(true);
        leptos::task::spawn_local(async move {
            let r = match id {
                Some(id) => {
                    guidance
                        .capture_action_for(&c.account)
                        .observe("rules.saved", redirect_update(c, z, id, input), |_| {
                            crate::onboarding::state::TaskState::Satisfied
                        })
                        .await
                }
                None => {
                    guidance
                        .capture_action_for(&c.account)
                        .observe("rules.saved", redirect_create(c, z, input), |_| {
                            crate::onboarding::state::TaskState::Satisfied
                        })
                        .await
                }
            };
            match r {
                Ok(_) => {
                    app.ok(&ts("rules.saved"));
                    open.set(false);
                    rules.refetch();
                }
                Err(AppError::Invalid(m)) | Err(AppError::Conflict(m)) => status.set(m),
                Err(e) => app.fail(&e),
            }
            busy.set(false);
        });
    };
    let toggle = move |r: RedirectRule, on: bool| {
        let (c, z) = (app.ctx(), zone.get_untracked());
        run(
            app,
            busy,
            async move { redirect_enable(c, z, r.id, on).await },
            move |_| {
                app.ok(&ts(if on {
                    "rules.enabled"
                } else {
                    "rules.disabled"
                }));
                rules.refetch();
            },
        );
    };
    let mv = move |r: RedirectRule, to: u32| {
        let (c, z) = (app.ctx(), zone.get_untracked());
        run(
            app,
            busy,
            async move { redirect_move(c, z, r.id, to).await },
            move |_| rules.refetch(),
        );
    };
    let do_delete = Callback::new(move |_| {
        let Some(r) = del.get_untracked() else { return };
        let (c, z) = (app.ctx(), zone.get_untracked());
        run(
            app,
            busy,
            async move { redirect_delete(c, z, r.id).await },
            move |_| {
                app.ok(&ts("rules.deleted"));
                del_open.set(false);
                rules.refetch();
            },
        );
    });

    let preview = move || {
        let d = draft.get();
        if d.advanced {
            return None;
        }
        let s = sample.get();
        if s.trim().is_empty() {
            return None;
        }
        Some(match redirect::validate_form(d.simple.clone()) {
            Ok(f) => match redirect::preview(&f, &s) {
                Some(out) => Ok(out),
                None => Err(ts("rules.no_match")),
            },
            Err(e) => Err(e),
        })
    };
    let warns = move || {
        draft.with(|d| {
            if d.advanced {
                vec![]
            } else {
                redirect::warnings(&d.simple)
            }
        })
    };

    view! {
        <Title text=move || format!("{} | FlareArc", ts("rules.title"))/>
        <PageHead title=t("rules.title") sub=t("rules.sub") tooltip="tip.rules">
            <ZonePicker zone zones/>
            <button data-tour="rules.create" class="btn btn--primary" disabled=move || zone.get().is_empty() on:click=move |_| { status.set(String::new()); sample.set(String::new()); dns_note.set(String::new()); draft.set(blank()); open.set(true); }><Icon name="plus" small=true/>{t("rules.new")}</button>
        </PageHead>
        <section class="panel" aria-label=t("rules.aria")>
            {load(rules, 5, move |list| if list.rules.is_empty() {
                view! { <EmptyState icon="redirect" title=t("rules.empty_title") body=t("rules.empty_body")><button class="btn btn--primary" on:click=move |_| { draft.set(blank()); open.set(true); }>{t("rules.create")}</button></EmptyState> }.into_any()
            } else {
                let n = list.rules.len();
                view! { <div class="table-wrap"><table class="table">
                    <thead><tr><th>"#"</th><th>{t("rules.col_rule")}</th><th>{t("rules.col_dest")}</th><th>{t("common.status")}</th><th>{t("common.on")}</th><th></th></tr></thead>
                    <tbody>{list.rules.into_iter().enumerate().map(|(i, r)| { let (a, b, c, d2, e2, f2) = (r.clone(), r.clone(), r.clone(), r.clone(), r.clone(), r.clone()); let src = source(&r); view! { <tr>
                        <td class="muted mono">{i + 1}</td>
                        <td><span class="cell-main" style="overflow-wrap:anywhere">{if r.description.is_empty() { src.clone() } else { r.description.clone() }}</span><div class="cell-sub" style="overflow-wrap:anywhere">{src}</div></td>
                        <td class="mono" style="font-size:13.5px;overflow-wrap:anywhere;max-width:320px">{move || dest(&f2)}</td>
                        <td><span class="badge badge--plain mono">{r.status_code}</span></td>
                        <td><span class="switch"><input type="checkbox" role="switch" aria-label=t("rules.enable_aria") prop:checked=r.enabled on:change=move |ev| toggle(a.clone(), event_target_checked(&ev))/></span></td>
                        <td class="cell-actions">
                            <button class="btn btn--icon" aria-label=t("rules.move_up") disabled=(i == 0) on:click=move |_| mv(b.clone(), i as u32)><Icon name="arrow-up" small=true/></button>
                            <button class="btn btn--icon" aria-label=t("rules.move_down") disabled=(i + 1 >= n) on:click=move |_| mv(c.clone(), i as u32 + 2)><Icon name="arrow-down" small=true/></button>
                            <button class="btn btn--icon" aria-label=t("rules.edit_aria") on:click=move |_| { status.set(String::new()); sample.set(String::new()); draft.set(from_rule(&d2)); check_dns(); open.set(true); }><Icon name="edit" small=true/></button>
                            <button class="btn btn--icon" aria-label=t("rules.delete_aria") on:click=move |_| { del.set(Some(e2.clone())); del_open.set(true); }><Icon name="trash" small=true/></button>
                        </td></tr> }}).collect_view()}</tbody></table></div> }.into_any()
            })}
        </section>

        <Drawer open title=Signal::derive(move || ts(if draft.with(|d| d.id.is_some()) { "rules.edit_title" } else { "rules.new_title" })) sub=String::new() wide=true>
            <form class="drawer__body" on:submit=submit>
                <div class="tabs" role="tablist" aria-label=t("rules.mode_aria")>
                    <button type="button" role="tab" aria-selected=move || (!draft.with(|d| d.advanced)).to_string() on:click=move |_| draft.update(|d| d.advanced = false)>{t("rules.mode_simple")}</button>
                    <button type="button" role="tab" aria-selected=move || draft.with(|d| d.advanced).to_string() on:click=move |_| draft.update(|d| d.advanced = true)>{t("rules.mode_expr")}</button>
                </div>
                <Show when=move || !draft.with(|d| d.advanced) fallback=move || view! {
                    <div class="stack" style="gap:var(--s-4)">
                        <div class="inline-note"><Icon name="info"/><div>{t("rules.adv_note")}</div></div>
                        <Field tour="rules.name" label=t("rules.f_name")><input class="input" maxlength="120" prop:value=move || draft.with(|d| d.adv_name.clone()) on:input=move |e| draft.update(|d| d.adv_name = event_target_value(&e))/></Field>
                        <Field tour="rules.source" label=t("rules.f_when") hint=t("rules.f_when_hint")><textarea class="textarea input--mono" rows="4" prop:value=move || draft.with(|d| d.expression.clone()) on:input=move |e| draft.update(|d| d.expression = event_target_value(&e))></textarea></Field>
                        <div class="form-grid">
                            <Field label=t("rules.f_dest_type")><select class="select" prop:value=move || if draft.with(|d| d.dynamic) { "dynamic" } else { "static" } on:change=move |e| draft.update(|d| d.dynamic = event_target_value(&e) == "dynamic")>
                                <option value="static" selected=move || !draft.with(|d| d.dynamic)>{t("rules.dest_static")}</option><option value="dynamic" selected=move || draft.with(|d| d.dynamic)>{t("rules.dest_dyn")}</option></select></Field>
                            <Field label=t("rules.f_status")><select class="select" prop:value=move || draft.with(|d| d.adv_status.to_string()) on:change=move |e| draft.update(|d| d.adv_status = event_target_value(&e).parse().unwrap_or(301))>
                                {redirect::STATUS_CODES.iter().map(|c| view! { <option value=c.to_string() selected=move || draft.with(|d| d.adv_status == *c)>{*c}</option> }).collect_view()}</select></Field>
                            <Field tour="rules.destination" label=t("rules.f_dest_adv") class="span-2"><input class="input input--mono" prop:value=move || draft.with(|d| d.target.clone()) on:input=move |e| draft.update(|d| d.target = event_target_value(&e))/></Field>
                            <label class="check"><input type="checkbox" prop:checked=move || draft.with(|d| d.adv_preserve_query) on:change=move |e| draft.update(|d| d.adv_preserve_query = event_target_checked(&e))/>{t("rules.keep_query")}</label>
                            <label class="check"><input type="checkbox" prop:checked=move || draft.with(|d| d.adv_enabled) on:change=move |e| draft.update(|d| d.adv_enabled = event_target_checked(&e))/>{t("common.enabled")}</label>
                        </div>
                    </div>
                }>
                    <div class="form-grid">
                        <Field tour="rules.name" label=t("rules.f_name") class="span-2"><input class="input" maxlength="120" prop:value=move || draft.with(|d| d.simple.description.clone()) on:input=move |e| draft.update(|d| d.simple.description = event_target_value(&e))/></Field>
                        <Field tour="rules.source" label=t("rules.f_host") hint=t("rules.f_host_hint")><input class="input" placeholder="old.example.com" prop:value=move || draft.with(|d| d.simple.host.clone()) on:input=move |e| draft.update(|d| d.simple.host = event_target_value(&e)) on:blur=move |_| check_dns() autocomplete="off"/>
                            <ZoneHint hostname=Signal::derive(move || draft.with(|d| if d.advanced { String::new() } else { d.simple.host.clone() })) selected=zone/></Field>
                        <Field label=t("rules.f_path")>
                            <div class="row" style="flex-wrap:nowrap">
                                <select class="select path-match" aria-label=t("rules.path_aria") prop:value=move || match draft.with(|d| d.simple.path_match) { PathMatch::Any => "any", PathMatch::Exact => "exact", PathMatch::Prefix => "prefix" } on:change=move |e| draft.update(|d| d.simple.path_match = match event_target_value(&e).as_str() { "exact" => PathMatch::Exact, "prefix" => PathMatch::Prefix, _ => PathMatch::Any })>
                                    <option value="any">{t("rules.path_any")}</option><option value="exact">{t("rules.path_exact")}</option><option value="prefix">{t("rules.path_prefix")}</option></select>
                                <input class="input input--mono" placeholder="/blog" disabled=move || draft.with(|d| d.simple.path_match == PathMatch::Any) prop:value=move || draft.with(|d| d.simple.path.clone()) on:input=move |e| draft.update(|d| d.simple.path = event_target_value(&e))/>
                            </div>
                        </Field>
                        <Field tour="rules.destination" label=t("rules.f_dest_url") class="span-2"><input class="input input--mono" placeholder="https://new.example.com" prop:value=move || draft.with(|d| d.simple.target_url.clone()) on:input=move |e| draft.update(|d| d.simple.target_url = event_target_value(&e)) autocomplete="off"/></Field>
                        <Field label=t("rules.f_status")><select class="select" prop:value=move || draft.with(|d| d.simple.status_code.to_string()) on:change=move |e| draft.update(|d| d.simple.status_code = event_target_value(&e).parse().unwrap_or(301))>
                            {redirect::STATUS_CODES.iter().map(|c| view! { <option value=c.to_string() selected=move || draft.with(|d| d.simple.status_code == *c)>{move || ts(match c { 301 => "rules.st_301", 302 => "rules.st_302", 307 => "rules.st_307", _ => "rules.st_308" })}</option> }).collect_view()}</select></Field>
                        <div class="stack" style="gap:var(--s-2);justify-content:flex-end">
                            <label class="check"><input type="checkbox" prop:checked=move || draft.with(|d| d.simple.preserve_path) on:change=move |e| draft.update(|d| d.simple.preserve_path = event_target_checked(&e))/>{t("rules.keep_path")}</label>
                            <label class="check"><input type="checkbox" prop:checked=move || draft.with(|d| d.simple.preserve_query) on:change=move |e| draft.update(|d| d.simple.preserve_query = event_target_checked(&e))/>{t("rules.keep_query")}</label>
                            <label class="check"><input type="checkbox" prop:checked=move || draft.with(|d| d.simple.enabled) on:change=move |e| draft.update(|d| d.simple.enabled = event_target_checked(&e))/>{t("common.enabled")}</label>
                        </div>
                    </div>
                    {move || warns().into_iter().map(|(block, m)| view! { <div class=if block { "inline-note inline-note--bad" } else { "inline-note inline-note--warn" }><Icon name="alert"/><div>{srv(&m)}</div></div> }).collect_view()}
                    {move || { let n = dns_note.get(); (!n.is_empty()).then(|| view! { <div class="inline-note inline-note--warn"><Icon name="alert"/><div>{tx!("rules.dns_note", host = n)}</div></div> }) }}
                    <div class="panel panel__body stack" style="gap:var(--s-3)">
                        <Field label=t("rules.try_url") hint=t("rules.try_hint")><input class="input input--mono" placeholder="https://old.example.com/blog/post?x=1" prop:value=move || sample.get() on:input=move |e| sample.set(event_target_value(&e))/></Field>
                        {move || preview().map(|r| match r { Ok(u) => view! { <p class="mono" style="font-size:13.5px;overflow-wrap:anywhere"><Icon name="arrow-right" small=true/>" "{u}</p> }.into_any(), Err(m) => view! { <p class="muted" style="font-size:14px">{srv(&m)}</p> }.into_any() })}
                    </div>
                </Show>
                <p class="form-status" role="status" style="color:var(--bad)">{move || srv(&status.get())}</p>
                <div class="drawer__foot" style="margin:auto calc(-1 * var(--s-5)) calc(-1 * var(--s-5))">
                    <button type="button" class="btn btn--secondary" on:click=move |_| open.set(false)>{t("common.cancel")}</button>
                    <button data-tour="rules.save" type="submit" class="btn btn--primary" class:is-busy=move || busy.get() disabled=move || busy.get()>{t("rules.save")}</button>
                </div>
            </form>
        </Drawer>
        <Confirm open=del_open title=t("rules.del_title") confirm=t("rules.del_confirm") danger=true pending=busy on_confirm=do_delete>
            <p>{t("rules.del_body_a")}<b>{move || del.get().map(|r| if r.description.is_empty() { source(&r) } else { r.description }).unwrap_or_default()}</b>{t("rules.del_body_b")}</p>
        </Confirm>
    }
}
