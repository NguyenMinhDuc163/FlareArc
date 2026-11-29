use crate::api::*;
use crate::components::*;
use crate::logic::{deploy as plan, ingress};
use crate::model::*;
use crate::util::*;
use leptos::prelude::*;
use leptos_meta::Title;

fn lines(s: &str) -> Vec<String> {
    s.split(|c: char| c == ',' || c.is_whitespace())
        .map(str::trim)
        .filter(|x| !x.is_empty())
        .map(str::to_string)
        .collect()
}

#[component]
pub fn DeployPage() -> impl IntoView {
    let app = use_ap();
    let zones = Resource::new(move || app.ctx(), |c| list_zones(c));
    let tunnels = Resource::new(move || app.ctx(), |c| list_tunnels(c));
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
    let emails = RwSignal::new(String::new());
    let domains = RwSignal::new(String::new());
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
        emails: lines(&emails.get())
            .into_iter()
            .filter(|e| e.contains('@'))
            .collect(),
        email_domains: lines(&domains.get()),
        existing_policy_ids: policy_ids.get(),
        session_duration: duration.get(),
        browser_access: browser.get(),
        replace_conflicting_dns: replace_dns.get(),
    };
    // Same checks the server runs, for instant feedback.
    let problem = move || -> Option<String> {
        if zone_name.get().is_empty() {
            return Some("Choose a zone.".into());
        }
        plan::validate_input(input(), &zone_name.get()).err()
    };
    let preview = move || {
        let i = input();
        let mut v: Vec<(&'static str, String)> = vec![];
        if i.tunnel_id.is_none() {
            v.push((
                "Create",
                if i.new_tunnel_name.trim().is_empty() {
                    "A new tunnel (name it above)".to_string()
                } else {
                    format!("Tunnel \"{}\"", i.new_tunnel_name.trim())
                },
            ));
        }
        if i.protect {
            if !i.emails.is_empty() || !i.email_domains.is_empty() {
                v.push((
                    "Create",
                    format!(
                        "Access policy \"{} allow list\" ({} emails, {} domains)",
                        i.service_name.trim(),
                        i.emails.len(),
                        i.email_domains.len()
                    ),
                ));
            }
            if !i.existing_policy_ids.is_empty() {
                v.push((
                    "Attach",
                    plural(
                        i.existing_policy_ids.len(),
                        "existing policy",
                        "existing policies",
                    ),
                ));
            }
            v.push((
                "Create",
                format!(
                    "Access application for {} ({})",
                    i.hostname,
                    if i.browser_access {
                        format!("{} in the browser", i.protocol.to_uppercase())
                    } else {
                        "web app".into()
                    }
                ),
            ));
        } else {
            v.push((
                "Skip",
                "No Access protection: the hostname will be public".into(),
            ));
        }
        v.push((
            "Route",
            format!(
                "{} to {}",
                i.hostname,
                ingress::service_url(&i.protocol, &i.origin_host, i.origin_port)
                    .unwrap_or_else(|_| "…".into())
            ),
        ));
        v.push(("DNS", format!("Proxied CNAME {} to the tunnel", i.hostname)));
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
            match preflight_deploy(c.clone(), i.clone()).await {
                Ok(p) => {
                    let go = p.can_continue;
                    pre.set(Some(p));
                    checking.set(false);
                    if then_deploy {
                        if go {
                            run(
                                app,
                                busy,
                                async move { quick_deploy(c, i).await },
                                move |r| {
                                    if r.ok {
                                        app.ok("Deployed");
                                    } else {
                                        app.toast(
                                            false,
                                            "Deploy stopped part way. See the steps below.",
                                        );
                                    }
                                    report.set(Some(r));
                                },
                            );
                        } else {
                            status.set("Fix the checks marked red, then deploy again.".into());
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
        <Title text="Quick Deploy | FlareArc"/>
        <PageHead title="Quick Deploy" sub="Publish a service in one pass: tunnel, protection, route and DNS, in that order."/>
        <div class="term-shell" style="grid-template-columns:minmax(0,1fr) 380px">
            <form class="panel panel__body stack" style="gap:var(--s-5)" on:submit=deploy>
                <div class="form-grid">
                    <Field label="Service name"><input class="input" placeholder="Grafana" maxlength="64" prop:value=move || service.get() on:input=move |e| service.set(event_target_value(&e)) autocomplete="off"/></Field>
                    <Field label="Tunnel">
                        <Suspense>{move || tunnels.get().map(|r| match r {
                            Ok(list) => view! { <select class="select" prop:value=move || tunnel.get() on:change=move |e| tunnel.set(event_target_value(&e))>
                                <option value="new" selected=move || tunnel.get() == "new">"Create a new tunnel"</option>
                                {list.into_iter().filter(|t| t.config_src == "cloudflare").map(|t| { let id = t.id.clone(); view! { <option value=id.clone() selected=move || tunnel.get() == id>{t.name}</option> } }).collect_view()}
                            </select> }.into_any(),
                            Err(e) => view! { <p class="muted">{e.to_string()}</p> }.into_any(),
                        })}</Suspense>
                    </Field>
                    <Show when=move || tunnel.get() == "new"><Field label="New tunnel name" class="span-2"><input class="input" maxlength="100" placeholder="home-lab" prop:value=move || new_name.get() on:input=move |e| new_name.set(event_target_value(&e)) autocomplete="off"/></Field></Show>
                    <Field label="Hostname" hint="The full address people will visit. The zone is found for you." class="span-2">
                        <input class="input" placeholder="grafana.example.com" prop:value=move || host.get() on:input=move |e| host.set(event_target_value(&e)) autocomplete="off" spellcheck="false"/>
                        <ZoneHint hostname=Signal::derive(hostname) selected=zone auto=true/>
                    </Field>
                    <Field label="Protocol"><select class="select" prop:value=move || protocol.get() on:change=move |e| { let p = event_target_value(&e); origin_port.set(match p.as_str() { "https" => "443", "ssh" => "22", "rdp" => "3389", "vnc" => "5900", "http" => "80", _ => "" }.into()); if !matches!(p.as_str(), "ssh" | "vnc") { browser.set(false); } protocol.set(p); }>
                        {ingress::PROTOCOLS.iter().map(|p| view! { <option value=*p selected=move || protocol.get() == *p>{p.to_uppercase()}</option> }).collect_view()}</select></Field>
                    <Field label="Origin host or IP"><input class="input" prop:value=move || origin_host.get() on:input=move |e| origin_host.set(event_target_value(&e)) autocomplete="off"/></Field>
                    <Field label="Origin port"><input class="input" inputmode="numeric" prop:value=move || origin_port.get() on:input=move |e| origin_port.set(event_target_value(&e))/></Field>
                    <Show when=move || protocol.get() == "https"><label class="check" style="align-self:end;height:40px"><input type="checkbox" prop:checked=move || no_tls.get() on:change=move |e| no_tls.set(event_target_checked(&e))/>"Origin uses a self-signed certificate"</label></Show>
                </div>

                <div class="stack">
                    <label class="check"><input type="checkbox" prop:checked=move || protect.get() on:change=move |e| protect.set(event_target_checked(&e))/><b style="font-weight:500">"Protect with Cloudflare Access"</b></label>
                    <Show when=move || protect.get() fallback=|| view! { <div class="inline-note inline-note--warn"><Icon name="alert"/><div>"Anyone on the internet can reach this hostname. Choose this only for services that are meant to be public."</div></div> }>
                        <div class="form-grid">
                            <Field label="Allowed emails" hint="Separate with commas or new lines."><textarea class="textarea" rows="3" prop:value=move || emails.get() on:input=move |e| emails.set(event_target_value(&e))></textarea></Field>
                            <Field label="Allowed email domains" hint="For example example.com"><textarea class="textarea" rows="3" prop:value=move || domains.get() on:input=move |e| domains.set(event_target_value(&e))></textarea></Field>
                            <Field label="Also attach existing policies" class="span-2">
                                <Suspense>{move || lookups.get().map(|r| match r.unwrap_or_default().policies {
                                    l if l.is_empty() => view! { <span class="muted" style="font-size:14px">"No reusable policies in this account."</span> }.into_any(),
                                    l => view! { <div class="row">{l.into_iter().map(|p| { let (a, b) = (p.id.clone(), p.id.clone()); view! { <label class="check"><input type="checkbox" prop:checked=move || policy_ids.get().contains(&a) on:change=move |e| { let on = event_target_checked(&e); policy_ids.update(|v| { v.retain(|x| x != &b); if on { v.push(b.clone()); } }); }/>{p.name}</label> }}).collect_view()}</div> }.into_any(),
                                })}</Suspense>
                            </Field>
                            <Field label="Session duration"><select class="select" prop:value=move || duration.get() on:change=move |e| duration.set(event_target_value(&e))>
                                {[("1h", "1 hour"), ("6h", "6 hours"), ("12h", "12 hours"), ("24h", "24 hours"), ("168h", "1 week")].into_iter().map(|(v, l)| view! { <option value=v selected=move || duration.get() == v>{l}</option> }).collect_view()}</select></Field>
                            <Show when=move || matches!(protocol.get().as_str(), "ssh" | "vnc")><label class="check" style="align-self:end;height:40px"><input type="checkbox" prop:checked=move || browser.get() on:change=move |e| browser.set(event_target_checked(&e))/>"Open it in the browser (Access browser rendering)"</label></Show>
                        </div>
                    </Show>
                </div>
                <label class="check"><input type="checkbox" prop:checked=move || replace_dns.get() on:change=move |e| replace_dns.set(event_target_checked(&e))/>"If the hostname already has a CNAME, replace it"</label>
                <p class="form-status" role="status" style="color:var(--bad)">{move || status.get()}</p>
                <div class="actions">
                    <button class="btn btn--primary btn--xl" type="submit" class:is-busy=move || busy.get() || checking.get() disabled=move || busy.get() || checking.get()><Icon name="rocket"/>"Deploy"</button>
                    <button class="btn btn--secondary btn--xl" type="button" disabled=move || busy.get() || checking.get() on:click=move |_| run_checks(false)><Icon name="shield" small=true/>"Run checks"</button>
                </div>
            </form>

            <aside class="stack" style="gap:var(--s-5)">
                <section class="panel" aria-labelledby="dp-plan"><div class="panel__head"><h2 id="dp-plan">"What will happen"</h2></div>
                    <div class="panel__body"><ul class="preview-list">{move || preview().into_iter().map(|(t, s)| view! { <li><span class="tag">{t}</span><span style="overflow-wrap:anywhere">{s}</span></li> }).collect_view()}</ul>
                    {move || problem().map(|p| view! { <p class="muted" style="margin-top:var(--s-4);font-size:14px">{p}</p> })}</div></section>
                {move || pre.get().map(|p| view! { <section class="panel panel__body" aria-label="Preflight checks"><PreflightView result=p/></section> })}
                {move || report.get().map(|r| view! { <ReportView r/> })}
            </aside>
        </div>
    }
}

#[component]
fn ReportView(r: DeployReport) -> impl IntoView {
    let host = r.hostname.clone();
    let tunnel_id = r.tunnel_id.clone();
    let created = r.tunnel_created;
    view! {
        <section class="panel" aria-labelledby="dp-result"><div class="panel__head"><h2 id="dp-result">"Result"</h2><Badge tone=if r.ok { "ok" } else { "bad" } text=if r.ok { "Deployed" } else { "Stopped" }/></div>
            <div class="panel__body stack">
                <div class="steps">{r.steps.iter().map(|s| { let cls = match s.status { StepStatus::Done => "step step--done", StepStatus::Failed => "step step--failed", _ => "step" }; let mark = match s.status { StepStatus::Done => "✓", StepStatus::Failed => "!", StepStatus::Skipped => "–", StepStatus::Pending => "·" }; view! {
                    <div class=cls><span class="step__mark">{mark}</span><div><b>{s.label.clone()}</b><span>{s.detail.clone()}</span>{s.resource_id.clone().map(|id| view! { <div class="cell-sub">{id}</div> })}</div></div> }}).collect_view()}</div>
                {r.ok.then(|| view! { <a class="btn btn--secondary" href=format!("https://{host}") target="_blank" rel="noopener noreferrer"><Icon name="external" small=true/>{format!("Open {host}")}</a> })}
                {(!r.ok).then(|| view! { <p class="muted" style="font-size:14px">"Nothing that already worked was rolled back and nothing that existed before was removed. Fix the failed step and press Deploy again; steps that already match are recognised."</p> })}
                {(created && tunnel_id.is_some()).then(|| view! { <div class="inline-note"><Icon name="info"/><div>"This tunnel is new and has no connector yet. Open Tunnels, choose it and use the Install tab to run cloudflared."<div style="margin-top:var(--s-2)"><a class="btn btn--primary btn--sm" href="/tunnels">"Go to Tunnels"</a></div></div></div> })}
            </div></section>
    }
}
