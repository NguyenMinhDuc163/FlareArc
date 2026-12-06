use crate::api::*;
use crate::components::*;
use crate::i18n::{srv, t, td, ts};
use crate::logic::dns::{can_proxy, TYPES};
use crate::model::*;
use crate::tp;
use crate::util::*;
use leptos::prelude::*;
use leptos_meta::Title;
use leptos_router::hooks::use_query_map;
use serde_json::json;

const TTLS: [u32; 11] = [1, 60, 120, 300, 600, 1800, 3600, 7200, 18000, 43200, 86400];

#[derive(Clone, Default)]
struct Form {
    id: Option<String>,
    rtype: String,
    name: String,
    content: String,
    ttl: u32,
    proxied: bool,
    priority: String,
    comment: String,
    srv_weight: String,
    srv_port: String,
    srv_target: String,
    caa_flags: String,
    caa_tag: String,
    caa_value: String,
}

fn blank() -> Form {
    Form {
        rtype: "A".into(),
        ttl: 1,
        proxied: true,
        caa_flags: "0".into(),
        caa_tag: "issue".into(),
        ..Default::default()
    }
}

fn from_record(r: &DnsRecord, zone: &str) -> Form {
    let rel = if r.name == zone {
        "@".to_string()
    } else {
        r.name
            .strip_suffix(&format!(".{zone}"))
            .unwrap_or(&r.name)
            .to_string()
    };
    let d = r.data.clone().unwrap_or_default();
    let g = |k: &str| {
        d.get(k)
            .map(|v| {
                v.as_str()
                    .map(str::to_string)
                    .unwrap_or_else(|| v.to_string())
            })
            .unwrap_or_default()
    };
    Form {
        id: Some(r.id.clone()),
        rtype: r.rtype.clone(),
        name: rel,
        content: r.content.clone(),
        ttl: r.ttl,
        proxied: r.proxied.unwrap_or(false),
        priority: if r.rtype == "SRV" {
            g("priority")
        } else {
            r.priority.map(|p| p.to_string()).unwrap_or_default()
        },
        comment: r.comment.clone().unwrap_or_default(),
        srv_weight: g("weight"),
        srv_port: g("port"),
        srv_target: g("target"),
        caa_flags: if r.rtype == "CAA" {
            g("flags")
        } else {
            "0".into()
        },
        caa_tag: if r.rtype == "CAA" {
            g("tag")
        } else {
            "issue".into()
        },
        caa_value: g("value"),
    }
}

fn to_input(f: &Form) -> Result<DnsInput, String> {
    let num = |label: &'static str, s: &str| {
        s.trim()
            .parse::<u64>()
            .map_err(|_| crate::tx!("dns.err_number", label = ts(label)))
    };
    let data = match f.rtype.as_str() {
        "SRV" => Some(
            json!({"priority": num("dns.f_priority", &f.priority)?, "weight": num("dns.f_weight", &f.srv_weight)?, "port": num("dns.f_port", &f.srv_port)?, "target": f.srv_target.trim()}),
        ),
        "CAA" => Some(
            json!({"flags": num("dns.f_flags", &f.caa_flags)?, "tag": f.caa_tag, "value": f.caa_value.trim()}),
        ),
        _ => None,
    };
    let priority = if f.rtype == "MX" {
        Some(num("dns.f_priority", &f.priority)?.min(65535) as u16)
    } else {
        None
    };
    Ok(DnsInput {
        rtype: f.rtype.clone(),
        name: f.name.clone(),
        content: f.content.clone(),
        ttl: f.ttl,
        proxied: f.proxied,
        priority,
        comment: f.comment.clone(),
        data,
    })
}

fn record_to_input(r: &DnsRecord) -> DnsInput {
    DnsInput {
        rtype: r.rtype.clone(),
        name: r.name.clone(),
        content: r.content.clone(),
        ttl: r.ttl,
        proxied: r.proxied.unwrap_or(false),
        priority: r.priority,
        comment: r.comment.clone().unwrap_or_default(),
        data: r.data.clone(),
    }
}

/// Parse a JSON export and return (records, type_summary) or an error string.
fn parse_import_json(text: &str) -> Result<(Vec<DnsInput>, String), String> {
    let records: Vec<DnsRecord> =
        serde_json::from_str(text).map_err(|_| ts("dns.import_bad_file"))?;
    if records.is_empty() {
        return Err(ts("dns.import_bad_file"));
    }
    // Build a type summary: "A: 2, CNAME: 3, MX: 1"
    let mut counts: std::collections::BTreeMap<&str, usize> = std::collections::BTreeMap::new();
    for r in &records {
        *counts.entry(r.rtype.as_str()).or_insert(0) += 1;
    }
    let summary = counts
        .iter()
        .map(|(t, n)| format!("{t}: {n}"))
        .collect::<Vec<_>>()
        .join(", ");
    let inputs = records.iter().map(record_to_input).collect();
    Ok((inputs, summary))
}

#[component]
pub fn DnsPage() -> impl IntoView {
    let app = use_ap();
    let readiness = use_context::<crate::onboarding::readiness::ReadinessCtx>();
    let guidance = crate::onboarding::Tracker::new(app);
    let zones = Resource::new(
        move || app.ctx(),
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
    let zone_name = Memo::new(move |_| {
        zones
            .get()
            .and_then(|r| r.ok())
            .and_then(|l| l.into_iter().find(|z| z.id == zone.get()))
            .map(|z| z.name)
            .unwrap_or_default()
    });
    let search = RwSignal::new(String::new());
    let applied = RwSignal::new(String::new());
    let rtype = RwSignal::new(String::new());
    let page = RwSignal::new(1u32);
    let records = Resource::new(
        move || {
            (
                app.ctx(),
                zone.get(),
                applied.get(),
                rtype.get(),
                page.get(),
            )
        },
        move |(c, z, s, t, p)| async move {
            if z.is_empty() {
                return Ok(DnsPage::default());
            }
            guidance
                .capture_for(&c.account)
                .observe(
                    "dns.saved",
                    dns_list(
                        c,
                        z,
                        DnsQuery {
                            page: p,
                            search: s,
                            rtype: t,
                        },
                    ),
                    |value| {
                        if value.records.is_empty() {
                            crate::onboarding::state::TaskState::Unknown
                        } else {
                            crate::onboarding::state::TaskState::Satisfied
                        }
                    },
                )
                .await
        },
    );
    crate::guidance_snapshot!(
        guidance,
        records,
        "dns.saved",
        |value| if value.records.is_empty() {
            crate::onboarding::state::TaskState::Unknown
        } else {
            crate::onboarding::state::TaskState::Satisfied
        }
    );
    Effect::new(move |_| {
        zone.track();
        applied.track();
        rtype.track();
        page.set(1);
    });

    let open = RwSignal::new(false);
    let form = RwSignal::new(blank());
    let busy = RwSignal::new(false);
    let status = RwSignal::new(String::new());
    let del: RwSignal<Option<DnsRecord>> = RwSignal::new(None);
    let del_open = RwSignal::new(false);
    let q = use_query_map();
    Effect::new(move |_| {
        if q.get().get("new").is_some() {
            form.set(blank());
            open.set(true);
        }
    });

    // ---- export ----
    let export_busy = RwSignal::new(false);
    let do_export = move |_| {
        let (c, z, zn) = (app.ctx(), zone.get_untracked(), zone_name.get_untracked());
        if z.is_empty() || export_busy.get_untracked() {
            return;
        }
        export_busy.set(true);
        leptos::task::spawn_local(async move {
            match dns_export_all(c, z).await {
                Ok(records) => {
                    let filename = format!(
                        "dns-{}.json",
                        if zn.is_empty() {
                            "records".to_string()
                        } else {
                            zn
                        }
                    );
                    match serde_json::to_string_pretty(&records) {
                        Ok(json) => {
                            download_json(&filename, &json);
                            app.ok(&crate::tx!("dns.exported", n = records.len() as u32));
                        }
                        Err(_) => app.toast(false, "Could not serialise records."),
                    }
                }
                Err(e) => app.fail(&e),
            }
            export_busy.set(false);
        });
    };

    // ---- import ----
    let import_open = RwSignal::new(false);
    let import_records: RwSignal<Vec<DnsInput>> = RwSignal::new(vec![]);
    let import_summary = RwSignal::new(String::new());
    let import_err = RwSignal::new(String::new());
    let import_busy = RwSignal::new(false);

    let on_file_change = move |e: leptos::ev::Event| {
        import_records.set(vec![]);
        import_summary.set(String::new());
        import_err.set(String::new());
        spawn_read_file(e, move |result| match result {
            Ok(text) => match parse_import_json(&text) {
                Ok((inputs, summary)) => {
                    import_records.set(inputs);
                    import_summary.set(summary);
                }
                Err(msg) => import_err.set(msg),
            },
            Err(msg) => import_err.set(msg),
        });
    };

    let do_import = move |_| {
        let inputs = import_records.get_untracked();
        if inputs.is_empty() || import_busy.get_untracked() {
            return;
        }
        let (c, z) = (app.ctx(), zone.get_untracked());
        import_busy.set(true);
        leptos::task::spawn_local(async move {
            match dns_import_batch(c, z, inputs).await {
                Ok(res) => {
                    if res.failed == 0 {
                        app.ok(&crate::tx!("dns.import_ok", created = res.created));
                    } else {
                        app.toast(
                            false,
                            &crate::tx!(
                                "dns.import_partial",
                                created = res.created,
                                failed = res.failed
                            ),
                        );
                    }
                    import_open.set(false);
                    import_records.set(vec![]);
                    import_summary.set(String::new());
                    records.refetch();
                }
                Err(e) => app.fail(&e),
            }
            import_busy.set(false);
        });
    };

    let submit = move |e: leptos::ev::SubmitEvent| {
        e.prevent_default();
        let input = match to_input(&form.get_untracked()) {
            Ok(i) => i,
            Err(m) => {
                status.set(m);
                return;
            }
        };
        status.set(String::new());
        let (c, z, id) = (app.ctx(), zone.get_untracked(), form.get_untracked().id);
        if busy.get_untracked() {
            return;
        }
        busy.set(true);
        leptos::task::spawn_local(async move {
            let r = match id {
                Some(id) => {
                    guidance
                        .capture_action_for(&c.account)
                        .observe("dns.saved", dns_update(c, z, id, input), |_value| {
                            crate::onboarding::state::TaskState::Satisfied
                        })
                        .await
                }
                None => {
                    guidance
                        .capture_action_for(&c.account)
                        .observe("dns.saved", dns_create(c, z, input), |_value| {
                            crate::onboarding::state::TaskState::Satisfied
                        })
                        .await
                }
            };
            match r {
                Ok(_) => {
                    app.ok(&ts("dns.saved"));
                    open.set(false);
                    records.refetch();
                }
                Err(AppError::Invalid(m)) | Err(AppError::Conflict(m)) => status.set(m),
                Err(e) => app.fail(&e),
            }
            busy.set(false);
        });
    };
    let do_delete = Callback::new(move |_| {
        let Some(r) = del.get_untracked() else { return };
        let (c, z) = (app.ctx(), zone.get_untracked());
        run(
            app,
            busy,
            async move { dns_delete(c, z, r.id).await },
            move |_| {
                app.ok(&ts("dns.deleted"));
                del_open.set(false);
                records.refetch();
            },
        );
    });

    view! {
        <Title text="DNS | FlareArc"/>
        <PageHead title=t("dns.title") sub=t("dns.sub") tooltip="tip.dns">
            <ZonePicker zone zones/>
            <button class="btn btn--secondary" disabled=move || zone.get().is_empty() aria-label=t("dns.import_btn") title=t("dns.import_btn") on:click=move |_| { import_records.set(vec![]); import_summary.set(String::new()); import_err.set(String::new()); import_open.set(true); }><Icon name="upload" small=true/>{t("dns.import_btn")}</button>
            <button class="btn btn--secondary" disabled=move || zone.get().is_empty() || export_busy.get() aria-label=t("dns.export_aria") on:click=do_export class:is-busy=move || export_busy.get()><Icon name="download" small=true/>{t("dns.export")}</button>
            <button data-tour="dns.create" class="btn btn--primary" disabled=move || zone.get().is_empty() on:click=move |_| { status.set(String::new()); form.set(blank()); open.set(true); }><Icon name="plus" small=true/>{t("dns.add_record")}</button>
        </PageHead>
        <crate::onboarding::readiness::RequirementCheck requirement=crate::readiness::Requirement::Domains/>
        <form class="toolbar" on:submit=move |e| { e.prevent_default(); applied.set(search.get_untracked()); }>
            <div class="search"><Icon name="search"/><input class="input" type="search" placeholder=t("dns.search_ph") aria-label=t("dns.search_aria") prop:value=move || search.get() on:input=move |e| search.set(event_target_value(&e))/></div>
            <select class="select" aria-label=t("dns.filter_type") prop:value=move || rtype.get() on:change=move |e| rtype.set(event_target_value(&e))>
                <option value="">{t("dns.all_types")}</option>
                {TYPES.iter().map(|t| view! { <option value=*t selected=move || rtype.get() == *t>{*t}</option> }).collect_view()}
            </select>
            <button class="btn btn--secondary" type="submit">{t("dns.search")}</button>
        </form>
        <section class="panel" aria-label=t("dns.records_aria")>
            {load(records, 6, move |p| if p.records.is_empty() {
                view! { <EmptyState icon="globe" title=t("dns.empty_title") body=t("dns.empty_body")/> }.into_any()
            } else {
                let (page_no, total, count) = (p.page, p.total_pages.max(1), p.total_count);
                view! {
                    <div class="table-wrap"><table class="table">
                        <thead><tr><th>{t("dns.col_type")}</th><th>{t("dns.col_name")}</th><th>{t("dns.col_content")}</th><th>{t("dns.col_proxy")}</th><th>{t("dns.col_ttl")}</th><th></th></tr></thead>
                        <tbody>{p.records.into_iter().map(|r| { let (r1, r2) = (r.clone(), r.clone()); let zn = zone_name.get_untracked(); let content = if r.rtype == "MX" { format!("{} {}", r.priority.unwrap_or(0), r.content) } else if let (true, Some(d)) = (r.content.is_empty(), r.data.as_ref()) { d.to_string() } else { r.content.clone() }; view! { <tr>
                            <td><span class="badge badge--plain mono">{r.rtype.clone()}</span></td>
                            <td><span class="cell-main" style="overflow-wrap:anywhere">{r.name.clone()}</span>{r.comment.clone().map(|c| view! { <div class="cell-sub" style="font-family:var(--font-text)">{c}</div> })}</td>
                            <td style="max-width:360px;overflow-wrap:anywhere" class="mono"><span style="font-size:13.5px">{content}</span>{r.tunnel_id.clone().map(|_| view! { <div><Badge tone="accent" text=t("dns.tunnel")/></div> })}</td>
                            <td>{match r.proxied { Some(true) => view! { <Badge tone="accent" text=t("dns.proxied")/> }.into_any(), Some(false) => view! { <Badge tone="plain" text=t("dns.dns_only")/> }.into_any(), None => view! { <span class="muted">{t("dns.na")}</span> }.into_any() }}</td>
                            <td class="muted">{let ttl = r.ttl; move || if ttl == 1 { ts("dns.ttl.1") } else { crate::tx!("dns.ttl_secs", n = ttl) }}</td>
                            <td class="cell-actions">
                                <button class="btn btn--icon" aria-label=t("dns.edit_aria") on:click=move |_| { status.set(String::new()); form.set(from_record(&r1, &zn)); open.set(true); }><Icon name="edit" small=true/></button>
                                <button class="btn btn--icon" aria-label=t("dns.delete_aria") on:click=move |_| { del.set(Some(r2.clone())); del_open.set(true); }><Icon name="trash" small=true/></button>
                            </td></tr> }}).collect_view()}</tbody></table></div>
                    <div class="pager"><span>{move || tp!("dns.pager", count, page = page_no, total = total)}</span><span class="row">
                        <button class="btn btn--secondary btn--sm" disabled=(page_no <= 1) on:click=move |_| page.set(page_no - 1)><Icon name="chevron-left" small=true/>{t("common.previous")}</button>
                        <button class="btn btn--secondary btn--sm" disabled=(page_no >= total) on:click=move |_| page.set(page_no + 1)>{t("common.next")}<Icon name="chevron-right" small=true/></button></span></div>
                }.into_any()
            })}
        </section>

        <Drawer open title=Signal::derive(move || ts(if form.with(|f| f.id.is_some()) { "dns.edit_title" } else { "dns.add_title" })) sub=String::new()>
            <form class="drawer__body" on:submit=submit>
                <div class="form-grid">
                    <Field tour="dns.type" label=t("dns.f_type")><select class="select" prop:value=move || form.with(|f| f.rtype.clone()) on:change=move |e| form.update(|f| { f.rtype = event_target_value(&e); if !can_proxy(&f.rtype) { f.proxied = false; } })>
                        {TYPES.iter().map(|t| view! { <option value=*t selected=move || form.with(|f| f.rtype == *t)>{*t}</option> }).collect_view()}</select></Field>
                    <Field tour="dns.name" label=t("dns.f_name") hint=t("dns.f_name_hint")><input class="input" placeholder=t("dns.f_name_ph") prop:value=move || form.with(|f| f.name.clone()) on:input=move |e| form.update(|f| f.name = event_target_value(&e)) autocomplete="off"/>
                        <ZoneHint hostname=Signal::derive(move || { let n = form.with(|f| f.name.trim().to_ascii_lowercase()); let z = zone_name.get(); if n.contains('.') && !n.ends_with(&format!(".{z}")) && n != z { n } else { String::new() } }) selected=zone quiet=true/></Field>
                    {move || { let rt = form.with(|f| f.rtype.clone()); match rt.as_str() {
                        "SRV" => view! {
                            <Field help="dns.proxy" label=t("dns.f_priority")><input class="input" inputmode="numeric" prop:value=move || form.with(|f| f.priority.clone()) on:input=move |e| form.update(|f| f.priority = event_target_value(&e))/></Field>
                            <Field label=t("dns.f_weight")><input class="input" inputmode="numeric" prop:value=move || form.with(|f| f.srv_weight.clone()) on:input=move |e| form.update(|f| f.srv_weight = event_target_value(&e))/></Field>
                            <Field label=t("dns.f_port")><input class="input" inputmode="numeric" prop:value=move || form.with(|f| f.srv_port.clone()) on:input=move |e| form.update(|f| f.srv_port = event_target_value(&e))/></Field>
                            <Field tour="dns.content" label=t("dns.f_target")><input class="input" prop:value=move || form.with(|f| f.srv_target.clone()) on:input=move |e| form.update(|f| f.srv_target = event_target_value(&e))/></Field>
                        }.into_any(),
                        "CAA" => view! {
                            <Field label=t("dns.f_flags")><input class="input" inputmode="numeric" prop:value=move || form.with(|f| f.caa_flags.clone()) on:input=move |e| form.update(|f| f.caa_flags = event_target_value(&e))/></Field>
                            <Field label=t("dns.f_tag")><select class="select" prop:value=move || form.with(|f| f.caa_tag.clone()) on:change=move |e| form.update(|f| f.caa_tag = event_target_value(&e))>
                                {["issue", "issuewild", "iodef"].into_iter().map(|t| view! { <option value=t selected=move || form.with(|f| f.caa_tag == t)>{t}</option> }).collect_view()}</select></Field>
                            <Field tour="dns.content" label=t("dns.f_value") class="span-2"><input class="input" placeholder="letsencrypt.org" prop:value=move || form.with(|f| f.caa_value.clone()) on:input=move |e| form.update(|f| f.caa_value = event_target_value(&e))/></Field>
                        }.into_any(),
                        _ => { let ty = rt.clone(); let label = match ty.as_str() { "A" => "dns.f_ipv4", "AAAA" => "dns.f_ipv6", "CNAME" | "NS" => "dns.f_target", "MX" => "dns.f_mail", _ => "dns.f_content" }; let is_txt = ty == "TXT"; let is_mx = ty == "MX"; view! {
                            <Field tour="dns.content" label=t(label) class="span-2">
                                {if is_txt { view! { <textarea class="textarea input--mono" rows="3" prop:value=move || form.with(|f| f.content.clone()) on:input=move |e| form.update(|f| f.content = event_target_value(&e))></textarea> }.into_any() }
                                else { view! { <input class="input input--mono" prop:value=move || form.with(|f| f.content.clone()) on:input=move |e| form.update(|f| f.content = event_target_value(&e)) autocomplete="off"/> }.into_any() }}
                            </Field>
                            {is_mx.then(|| view! { <Field help="dns.proxy" label=t("dns.f_priority")><input class="input" inputmode="numeric" prop:value=move || form.with(|f| f.priority.clone()) on:input=move |e| form.update(|f| f.priority = event_target_value(&e))/></Field> })}
                        }.into_any() }
                    } }}
                    <Field tour="dns.proxy-ttl" label=t("dns.f_ttl")><select class="select" prop:value=move || form.with(|f| f.ttl.to_string()) on:change=move |e| form.update(|f| f.ttl = event_target_value(&e).parse().unwrap_or(1))>
                        {TTLS.iter().map(|v| view! { <option value=v.to_string() selected=move || form.with(|f| f.ttl == *v)>{move || td("dns.ttl", &v.to_string())}</option> }).collect_view()}
                        {move || { let t = form.with(|f| f.ttl); (!TTLS.iter().any(|v| *v == t)).then(|| view! { <option value=t.to_string() selected=true>{crate::tx!("dns.ttl_secs", n = t)}</option> }) }}</select></Field>
                    <Show when=move || form.with(|f| can_proxy(&f.rtype))>
                        <div class="field"><span class="label">{t("dns.f_proxy")}</span><label class="check" style="height:40px"><span class="switch"><input type="checkbox" role="switch" prop:checked=move || form.with(|f| f.proxied) on:change=move |e| form.update(|f| f.proxied = event_target_checked(&e))/></span>{move || ts(if form.with(|f| f.proxied) { "dns.proxied_cf" } else { "dns.dns_only" })}</label></div>
                    </Show>
                    <Field label=t("dns.f_comment") class="span-2"><input class="input" maxlength="100" prop:value=move || form.with(|f| f.comment.clone()) on:input=move |e| form.update(|f| f.comment = event_target_value(&e))/></Field>
                </div>
                <p class="form-status" role="status" style="color:var(--bad)">{move || srv(&status.get())}</p>
                <div class="drawer__foot" style="margin:auto calc(-1 * var(--s-5)) calc(-1 * var(--s-5))">
                    <button type="button" class="btn btn--secondary" on:click=move |_| open.set(false)>{t("common.cancel")}</button>
                    <button data-tour="dns.save" type="submit" class="btn btn--primary" class:is-busy=move || busy.get() disabled=move || busy.get()>{t("dns.save_record")}</button>
                </div>
            </form>
        </Drawer>
        <Confirm open=del_open title=t("dns.del_title") confirm=t("dns.del_confirm") danger=true pending=busy on_confirm=do_delete>
            {move || del.get().map(|r| view! { <p><span class="mono">{r.rtype}" "{r.name}</span>" "{t("dns.del_body")}</p> })}
        </Confirm>

        // ---- Import drawer ----
        <Drawer open=import_open title=t("dns.import_title") sub=ts("dns.import_sub")>
            <div class="drawer__body">
                <div class="form-grid">
                    <div class="field span-2">
                        <label class="btn btn--secondary" style="cursor:pointer;width:fit-content">
                            <Icon name="upload" small=true/>
                            {t("dns.import_pick")}
                            <input type="file" accept=".json,application/json" style="display:none" on:change=on_file_change/>
                        </label>
                    </div>
                    {move || {
                        let n = import_records.get().len();
                        let summary = import_summary.get();
                        let err = import_err.get();
                        if !err.is_empty() {
                            view! {
                                <p class="span-2 form-status" role="alert" style="color:var(--bad)">{err}</p>
                            }.into_any()
                        } else if n > 0 {
                            view! {
                                <p class="span-2" style="color:var(--ok)">
                                    <Icon name="check" small=true/>
                                    " "
                                    {crate::tx!("dns.import_preview", n = n as u32)}
                                    {(!summary.is_empty()).then(|| view! { <span class="muted" style="margin-left:.4em;font-size:13px">"("{summary}")"</span> })}
                                </p>
                            }.into_any()
                        } else {
                            view! { <span></span> }.into_any()
                        }
                    }}
                </div>
                <div class="drawer__foot" style="margin:auto calc(-1 * var(--s-5)) calc(-1 * var(--s-5))">
                    <button type="button" class="btn btn--secondary" on:click=move |_| import_open.set(false)>{t("common.cancel")}</button>
                    <button type="button" class="btn btn--primary"
                        class:is-busy=move || import_busy.get()
                        disabled=move || import_busy.get() || import_records.get().is_empty()
                        on:click=do_import>
                        {move || {
                            let n = import_records.get().len();
                            if n > 0 { crate::tx!("dns.import_start", n = n as u32) } else { ts("dns.import_btn") }
                        }}
                    </button>
                </div>
            </div>
        </Drawer>
    }
}
