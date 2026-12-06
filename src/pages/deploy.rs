use crate::api::*;
use crate::components::*;
use crate::i18n::{srv, t, td, ts};
use crate::logic::{deploy as plan, ingress};
use crate::model::*;
use crate::util::*;
use crate::{tp, tx};
use leptos::prelude::*;
use leptos_meta::Title;

fn lines(s: &str) -> Vec<String> {
    s.split(|c: char| c == ',' || c.is_whitespace())
        .map(str::trim)
        .filter(|x| !x.is_empty())
        .map(str::to_string)
        .collect()
}

/// Step details are server English. The skipped-step text embeds a step label, translate that too.
fn step_detail(d: &str) -> String {
    match d
        .strip_prefix("Not run because \"")
        .and_then(|x| x.strip_suffix("\" failed."))
    {
        Some(step) => tx!("srv.deploy.not_run", step = srv(step)),
        None => srv(d),
    }
}

#[component]
pub fn QuickDeployPage() -> impl IntoView {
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
    crate::guidance_snapshot!(guidance, zones, "zones.available", |value| if value
        .iter()
        .any(|v| v.status == "active")
    {
        crate::onboarding::state::TaskState::Satisfied
    } else {
        crate::onboarding::state::TaskState::Domain
    });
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
    let lookups = Resource::new(move || app.ctx(), |c| access_options(c));
    let zone = RwSignal::new(String::new());

    let tunnel = RwSignal::new(String::from("new"));
    let new_name = RwSignal::new(String::new());
    let service = RwSignal::new(String::new());
    let host = RwSignal::new(String::new());
    let pre: RwSignal<Option<Preflight>> = RwSignal::new(None);
    let checking = RwSignal::new(false);
    let protocol = RwSignal::new(String::from("http"));
    let origin_host = RwSignal::new(String::from("localhost"));
    let origin_port = RwSignal::new(String::from("8080"));
    let no_tls = RwSignal::new(false);
    let protect = RwSignal::new(true);
    let emails: RwSignal<Vec<String>> = RwSignal::new(Vec::new());
    let domains: RwSignal<Vec<String>> = RwSignal::new(Vec::new());
    let policy_ids = RwSignal::new(Vec::<String>::new());
    let duration = RwSignal::new(String::from("24h"));
    let browser = RwSignal::new(false);
    let replace_dns = RwSignal::new(false);
    let busy = RwSignal::new(false);
    let status = RwSignal::new(String::new());
    let report: RwSignal<Option<DeployReport>> = RwSignal::new(None);

    let zone_name = Memo::new(move |_| {
        zones
            .get()
            .and_then(|r| r.ok())
            .and_then(|l| l.into_iter().find(|z| z.id == zone.get()))
            .map(|z| z.name)
            .unwrap_or_default()
    });
    let hostname = move || host.get().trim().trim_end_matches('.').to_ascii_lowercase();
    let input = move || DeployInput {
        tunnel_id: (tunnel.get() != "new").then(|| tunnel.get()),
        new_tunnel_name: new_name.get(),
        service_name: service.get(),
        zone_id: zone.get(),
        hostname: hostname(),
        protocol: protocol.get(),
        origin_host: origin_host.get(),
        origin_port: origin_port.get().trim().parse().unwrap_or(0),
        no_tls_verify: no_tls.get(),
        protect: protect.get(),
        emails: emails
            .get()
            .into_iter()
            .filter(|e| e.contains('@'))
            .collect(),
        email_domains: domains.get(),
        existing_policy_ids: policy_ids.get(),
        session_duration: duration.get(),
        browser_access: browser.get(),
        replace_conflicting_dns: replace_dns.get(),
    };
    // Same checks the server runs, for instant feedback.
    let problem = move || -> Option<String> {
        if zone_name.get().is_empty() {
            return Some(crate::i18n::ts("deploy.choose_zone"));
        }
        plan::validate_input(input(), &zone_name.get()).err()
    };
    let preview = move || {
        let i = input();
        let mut v: Vec<(String, String)> = vec![];
        if i.tunnel_id.is_none() {
            v.push((
                ts("deploy.tag.create"),
                if i.new_tunnel_name.trim().is_empty() {
                    ts("deploy.pv.tunnel_new")
                } else {
                    tx!("deploy.pv.tunnel", name = i.new_tunnel_name.trim())
                },
            ));
        }
        if i.protect {
            if !i.emails.is_empty() || !i.email_domains.is_empty() {
                v.push((
                    ts("deploy.tag.create"),
                    tx!(
                        "deploy.pv.policy",
                        name = i.service_name.trim(),
                        emails = i.emails.len(),
                        domains = i.email_domains.len()
                    ),
                ));
            }
            if !i.existing_policy_ids.is_empty() {
                v.push((
                    ts("deploy.tag.attach"),
                    tp!("deploy.pv.attach", i.existing_policy_ids.len()),
                ));
            }
            v.push((
                ts("deploy.tag.create"),
                tx!(
                    "deploy.pv.app",
                    host = i.hostname,
                    kind = if i.browser_access {
                        tx!("deploy.pv.kind_browser", proto = i.protocol.to_uppercase())
                    } else {
                        ts("deploy.pv.kind_web")
                    }
                ),
            ));
        } else {
            v.push((ts("deploy.tag.skip"), ts("deploy.pv.public")));
        }
        v.push((
            ts("deploy.tag.route"),
            tx!(
                "deploy.pv.route",
                host = i.hostname,
                origin = ingress::service_url(&i.protocol, &i.origin_host, i.origin_port)
                    .unwrap_or_else(|_| "…".into())
            ),
        ));
        v.push((
            ts("deploy.tag.dns"),
            tx!("deploy.pv.dns", host = i.hostname),
        ));
        v
    };

    // Read-only checks. Returns the result, or reports why it could not run.
    let run_checks = move |then_deploy: bool| {
        if let Some(p) = problem() {
            status.set(p);
            return;
        }
        if checking.get_untracked() || busy.get_untracked() {
            return;
        }
        status.set(String::new());
        checking.set(true);
        let (c, i) = (app.ctx(), input());
        leptos::task::spawn_local(async move {
            match guidance
                .capture_action_for(&c.account)
                .observe(
                    "publish.checked",
                    preflight_deploy(c.clone(), i.clone()),
                    |v| crate::onboarding::confirmed(v.can_continue),
                )
                .await
            {
                Ok(p) => {
                    let go = p.can_continue;
                    pre.set(Some(p));
                    checking.set(false);
                    if then_deploy {
                        if go {
                            run(
                                app,
                                busy,
                                async move {
                                    guidance
                                        .capture_action_for(&c.account)
                                        .observe(
                                            "publish.configured",
                                            quick_deploy(c, i),
                                            |value| crate::onboarding::confirmed(value.ok),
                                        )
                                        .await
                                },
                                move |r| {
                                    if r.ok {
                                        app.ok(&ts("deploy.deployed"));
                                    } else {
                                        app.toast(false, &ts("deploy.stopped_toast"));
                                    }
                                    report.set(Some(r));
                                },
                            );
                        } else {
                            status.set(crate::i18n::ts("deploy.fix_checks"));
                        }
                    }
                }
                Err(AppError::Invalid(m)) => {
                    status.set(m);
                    checking.set(false);
                }
                Err(e) => {
                    app.fail(&e);
                    checking.set(false);
                }
            }
        });
    };
    let deploy = move |e: leptos::ev::SubmitEvent| {
        e.prevent_default();
        run_checks(true);
    };
    view! {
        <Title text=move || format!("{} | FlareArc", ts("deploy.title"))/>
        <PageHead title=t("deploy.title") sub=t("deploy.sub") tooltip="tip.publish"/>
        <div class="term-shell" style="grid-template-columns:minmax(0,1fr) 380px">
            <form class="panel panel__body stack" style="gap:var(--s-5)" on:submit=deploy>
                <div class="form-grid">
                    <Field label=t("deploy.service")><input class="input" placeholder="Grafana" maxlength="64" prop:value=move || service.get() on:input=move |e| service.set(event_target_value(&e)) autocomplete="off"/></Field>
                    <Field tour="publish.tunnel" label=t("deploy.tunnel")>
                        <Suspense>{move || tunnels.get().map(|r| match r {
                            Ok(list) => view! { <select class="select" prop:value=move || tunnel.get() on:change=move |e| tunnel.set(event_target_value(&e))>
                                <option value="new" selected=move || tunnel.get() == "new">{t("deploy.tunnel_new")}</option>
                                {list.into_iter().filter(|t| t.config_src == "cloudflare").map(|t| { let id = t.id.clone(); view! { <option value=id.clone() selected=move || tunnel.get() == id>{t.name}</option> } }).collect_view()}
                            </select> }.into_any(),
                            Err(e) => view! { <p class="muted">{e.text()}</p> }.into_any(),
                        })}</Suspense>
                    </Field>
                    <Show when=move || tunnel.get() == "new"><Field label=t("deploy.new_tunnel") class="span-2"><input class="input" maxlength="100" placeholder="home-lab" prop:value=move || new_name.get() on:input=move |e| new_name.set(event_target_value(&e)) autocomplete="off"/></Field></Show>
                    <Field tour="publish.hostname" label=t("deploy.hostname") hint=t("deploy.hostname_hint") class="span-2">
                        <input class="input" placeholder="grafana.example.com" prop:value=move || host.get() on:input=move |e| host.set(event_target_value(&e)) autocomplete="off" spellcheck="false"/>
                        <ZoneHint hostname=Signal::derive(hostname) selected=zone auto=true/>
                    </Field>
                    <Field help="publish.origin" label=t("deploy.protocol")><select class="select" prop:value=move || protocol.get() on:change=move |e| { let p = event_target_value(&e); origin_port.set(match p.as_str() { "https" => "443", "ssh" => "22", "rdp" => "3389", "vnc" => "5900", "http" => "80", _ => "" }.into()); if !matches!(p.as_str(), "ssh" | "vnc") { browser.set(false); } protocol.set(p); }>
                        {ingress::PROTOCOLS.iter().map(|p| view! { <option value=*p selected=move || protocol.get() == *p>{p.to_uppercase()}</option> }).collect_view()}</select></Field>
                    <Field tour="publish.origin" label=t("deploy.origin_host")><input class="input" prop:value=move || origin_host.get() on:input=move |e| origin_host.set(event_target_value(&e)) autocomplete="off"/></Field>
                    <Field help="publish.origin" label=t("deploy.origin_port")><input class="input" inputmode="numeric" prop:value=move || origin_port.get() on:input=move |e| origin_port.set(event_target_value(&e))/></Field>
                    <Show when=move || protocol.get() == "https"><label class="check" style="align-self:end;height:40px"><input type="checkbox" prop:checked=move || no_tls.get() on:change=move |e| no_tls.set(event_target_checked(&e))/>{t("deploy.self_signed")}</label></Show>
                </div>

                <div class="stack">
                    <label data-tour="publish.access" class="check"><input type="checkbox" prop:checked=move || protect.get() on:change=move |e| protect.set(event_target_checked(&e))/><b style="font-weight:500">{t("deploy.protect")}</b></label>
                    <Show when=move||protect.get()><crate::onboarding::readiness::RequirementCheck requirement=crate::readiness::Requirement::ZeroTrust/></Show>
                    <Show when=move || protect.get() fallback=|| view! { <div class="inline-note inline-note--warn"><Icon name="alert"/><div>{t("deploy.public_warn")}</div></div> }>
                        <div class="form-grid">
                            <Field label=t("deploy.emails") hint=t("deploy.emails_hint")>
                                <TagInput
                                    values=emails
                                    placeholder="user@example.com"
                                    email_mode=true
                                />
                            </Field>
                            <Field help="publish.access" label=t("deploy.domains") hint=t("deploy.domains_hint")>
                                <TagInput
                                    values=domains
                                    placeholder="example.com"
                                />
                            </Field>
                            <Field help="publish.access" label=t("deploy.policies") class="span-2">
                                <Suspense>{move || lookups.get().map(|r| match r.unwrap_or_default().policies {
                                    l if l.is_empty() => view! { <span class="muted" style="font-size:14px">{t("deploy.no_policies")}</span> }.into_any(),
                                    l => view! { <div class="row">{l.into_iter().map(|p| { let (a, b) = (p.id.clone(), p.id.clone()); view! { <label class="check"><input type="checkbox" prop:checked=move || policy_ids.get().contains(&a) on:change=move |e| { let on = event_target_checked(&e); policy_ids.update(|v| { v.retain(|x| x != &b); if on { v.push(b.clone()); } }); }/>{p.name}</label> }}).collect_view()}</div> }.into_any(),
                                })}</Suspense>
                            </Field>
                            <Field help="access.session" label=t("deploy.session")><select class="select" prop:value=move || duration.get() on:change=move |e| duration.set(event_target_value(&e))>
                                {["1h", "6h", "12h", "24h", "168h"].into_iter().map(|v| view! { <option value=v selected=move || duration.get() == v>{move || td("deploy.dur", v)}</option> }).collect_view()}</select></Field>
                            <Show when=move || matches!(protocol.get().as_str(), "ssh" | "vnc")><label class="check" style="align-self:end;height:40px"><input type="checkbox" prop:checked=move || browser.get() on:change=move |e| browser.set(event_target_checked(&e))/>{t("deploy.browser")}</label></Show>
                        </div>
                    </Show>
                </div>
                <label class="check"><input type="checkbox" prop:checked=move || replace_dns.get() on:change=move |e| replace_dns.set(event_target_checked(&e))/>{t("deploy.replace_dns")}</label>
                <p class="form-status" role="status" style="color:var(--bad)">{move || srv(&status.get())}</p>
                <div class="actions">
                    <button data-tour="publish.deploy" class="btn btn--primary btn--xl" type="submit" class:is-busy=move || busy.get() || checking.get() disabled=move || busy.get() || checking.get()><Icon name="rocket"/>{t("deploy.deploy")}</button>
                    <button data-tour="publish.preflight" class="btn btn--secondary btn--xl" type="button" disabled=move || busy.get() || checking.get() on:click=move |_| run_checks(false)><Icon name="shield" small=true/>{t("deploy.run_checks")}</button>
                </div>
            </form>

            <aside class="stack" style="gap:var(--s-5)">
                <section class="panel" aria-labelledby="dp-plan"><div class="panel__head"><h2 id="dp-plan">{t("deploy.plan")}</h2></div>
                    <div class="panel__body"><ul class="preview-list">{move || preview().into_iter().map(|(t, s)| view! { <li><span class="tag">{t}</span><span style="overflow-wrap:anywhere">{s}</span></li> }).collect_view()}</ul>
                    {move || problem().map(|p| view! { <p class="muted" style="margin-top:var(--s-4);font-size:14px">{srv(&p)}</p> })}</div></section>
                {move || pre.get().map(|p| view! { <section data-tour="publish.preflight.result" class="panel panel__body" aria-label=t("deploy.preflight_aria")><PreflightView result=p/></section> })}
                {move || report.get().map(|r| view! { <ReportView r/> })}
            </aside>
        </div>
    }
}

#[component]
fn ReportView(r: DeployReport) -> impl IntoView {
    let host = r.hostname.clone();
    let host2 = r.hostname.clone();
    let tunnel_id = r.tunnel_id.clone();
    let created = r.tunnel_created;
    view! {
        <section data-tour="publish.report" class="panel" aria-labelledby="dp-result"><div class="panel__head"><h2 id="dp-result">{t("deploy.result")}</h2><Badge tone=if r.ok { "ok" } else { "bad" } text=if r.ok { t("deploy.badge_ok") } else { t("deploy.badge_stopped") }/></div>
            <div class="panel__body stack">
                <crate::onboarding::ManualAction guide="tunnel-public" recovery=true/>
                <div class="steps">{r.steps.iter().map(|s| { let cls = match s.status { StepStatus::Done => "step step--done", StepStatus::Failed => "step step--failed", _ => "step" }; let mark = match s.status { StepStatus::Done => "✓", StepStatus::Failed => "!", StepStatus::Skipped => "–", StepStatus::Pending => "·" }; view! {
                    <div class=cls><span class="step__mark">{mark}</span><div><b>{srv(&s.label)}</b><span>{step_detail(&s.detail)}</span>{s.resource_id.clone().map(|id| view! { <div class="cell-sub">{id}</div> })}</div></div> }}).collect_view()}</div>
                {r.ok.then(|| view! { <a class="btn btn--secondary" href=format!("https://{host}") target="_blank" rel="noopener noreferrer"><Icon name="external" small=true/>{move || tx!("deploy.open", host = host2.clone())}</a> })}
                {(!r.ok).then(|| view! { <p class="muted" style="font-size:14px">{t("deploy.not_rolled_back")}</p> })}
                {(created && tunnel_id.is_some()).then(|| view! { <div class="inline-note"><Icon name="info"/><div>{t("deploy.no_connector")}<div style="margin-top:var(--s-2)"><a class="btn btn--primary btn--sm" href="/tunnels">{t("deploy.go_tunnels")}</a></div></div></div> })}
            </div></section>
    }
}
