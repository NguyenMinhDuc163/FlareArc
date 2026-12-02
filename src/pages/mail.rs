use crate::api::*;
use crate::components::{default_zone, CopyBox, PageHead, SkeletonRows};
use crate::model::*;
use crate::util::*;
use leptos::prelude::*;
use leptos_meta::Title;
use serde_json::Value;

fn field(v: &Value, k: &str) -> String {
    match v.get(k) {
        None | Some(Value::Null) => "—".into(),
        Some(Value::String(value)) => value.clone(),
        Some(Value::Array(values)) => {
            let joined = values
                .iter()
                .filter_map(Value::as_str)
                .collect::<Vec<_>>()
                .join(", ");
            if joined.is_empty() {
                "—".into()
            } else {
                joined
            }
        }
        Some(value) => value.to_string(),
    }
}

fn addresses(value: String) -> Vec<String> {
    value
        .split([',', ';', '\n'])
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .collect()
}

fn activity_status(value: &Value) -> String {
    let raw = field(value, "status");
    match raw.as_str() {
        "sent" => "Sent",
        "queued" => "Queued",
        "delivered" => "Delivered",
        "deliveryFailed" => "Delivery failed",
        "rejected" => "Rejected",
        "failed" => "Failed",
        "forwarded" => "Forwarded",
        "handled" => "Handled",
        "dropped" => "Dropped",
        "error" => "Error",
        _ => return raw,
    }
    .into()
}

fn metric_count(rows: &[Value], statuses: &[&str]) -> u64 {
    rows.iter()
        .filter(|row| {
            row["dimensions"]["status"]
                .as_str()
                .is_some_and(|status| statuses.contains(&status))
        })
        .filter_map(|row| row["count"].as_u64())
        .sum()
}

#[cfg(feature = "hydrate")]
fn encode_base64(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let value = ((chunk[0] as u32) << 16)
            | (chunk.get(1).copied().unwrap_or(0) as u32) << 8
            | chunk.get(2).copied().unwrap_or(0) as u32;
        out.push(TABLE[((value >> 18) & 63) as usize] as char);
        out.push(TABLE[((value >> 12) & 63) as usize] as char);
        out.push(if chunk.len() > 1 {
            TABLE[((value >> 6) & 63) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            TABLE[(value & 63) as usize] as char
        } else {
            '='
        });
    }
    out
}

fn load_mail_files(
    event: leptos::ev::Event,
    attachments: RwSignal<Vec<MailAttachmentInput>>,
    message: RwSignal<String>,
) {
    #[cfg(feature = "hydrate")]
    {
        use wasm_bindgen_futures::JsFuture;
        let input = event_target::<web_sys::HtmlInputElement>(&event);
        let Some(files) = input.files() else { return };
        let picked = (0..files.length())
            .filter_map(|index| files.get(index))
            .collect::<Vec<_>>();
        let estimated_encoded = picked.iter().fold(0usize, |total, file| {
            total.saturating_add((file.size() as usize).div_ceil(3) * 4 + 2_048)
        });
        if picked.len() > 10 || estimated_encoded > 23 * 1024 * 1024 {
            message.set(
                "Choose at most 10 files whose encoded size, including MIME overhead, stays below 23 MiB."
                    .into(),
            );
            return;
        }
        leptos::task::spawn_local(async move {
            let mut next = Vec::with_capacity(picked.len());
            for file in picked {
                let filename = file.name();
                let content_type = file.type_();
                let Ok(buffer) = JsFuture::from(file.array_buffer()).await else {
                    message.set(format!("Could not read {filename}."));
                    return;
                };
                let bytes = js_sys::Uint8Array::new(&buffer).to_vec();
                next.push(MailAttachmentInput {
                    filename,
                    content_type,
                    content: encode_base64(&bytes),
                });
            }
            let encoded = next.iter().map(|item| item.content.len()).sum::<usize>();
            if next.len() > 10 || encoded > 24 * 1024 * 1024 {
                message.set(
                    "Choose at most 10 files with a combined encoded size below 24 MiB.".into(),
                );
            } else {
                attachments.set(next);
                message.set(String::new());
            }
        });
    }
    #[cfg(not(feature = "hydrate"))]
    let _ = (event, attachments, message);
}

#[component]
pub fn MailPage() -> impl IntoView {
    let app = use_ap();
    let zones = Resource::new(move || app.ctx(), |c| list_zones(c));
    let zone = RwSignal::new(String::new());
    default_zone(zone, zones);
    let tab = RwSignal::new(String::from("overview"));
    let state = Resource::new(
        move || (app.ctx(), zone.get()),
        |(c, z)| async move {
            if z.is_empty() {
                Ok(Value::Null)
            } else {
                mail_overview(c, z).await
            }
        },
    );
    let dests = Resource::new(move || app.ctx(), |c| mail_destinations(c));
    let workers = Resource::new(
        move || (app.ctx(), tab.get()),
        |(c, section)| async move {
            if section == "routing" {
                mail_workers(c).await
            } else {
                Ok(vec![])
            }
        },
    );
    let rules = Resource::new(
        move || (app.ctx(), zone.get()),
        |(c, z)| async move {
            if z.is_empty() {
                Ok(vec![])
            } else {
                mail_rules(c, z).await
            }
        },
    );
    let local = RwSignal::new(String::new());
    let destination = RwSignal::new(String::new());
    let rule_action = RwSignal::new(String::from("forward"));
    let new_dest = RwSignal::new(String::new());
    let send_domain = RwSignal::new(String::new());
    let rule_search = RwSignal::new(String::new());
    let rule_state = RwSignal::new(String::new());
    let activate_with_rule = RwSignal::new(false);
    let busy = RwSignal::new(false);
    let error = RwSignal::new(String::new());
    let action = move |kind: &'static str| {
        if busy.get_untracked() {
            return;
        }
        busy.set(true);
        error.set(String::new());
        let (c, z) = (app.ctx(), zone.get_untracked());
        leptos::task::spawn_local(async move {
            let result = match kind {
                "destination" => mail_add_destination(c, new_dest.get_untracked())
                    .await
                    .map(|_| ()),
                "rule" => {
                    let activation = if activate_with_rule.get_untracked() {
                        mail_activate_routing(c.clone(), z.clone())
                            .await
                            .map(|_| ())
                    } else {
                        Ok(())
                    };
                    if let Err(error) = activation {
                        Err(error)
                    } else {
                        mail_add_rule(
                            c,
                            z,
                            local.get_untracked(),
                            rule_action.get_untracked(),
                            destination.get_untracked(),
                        )
                        .await
                        .map(|_| ())
                    }
                }
                "routing" => mail_activate_routing(c, z).await.map(|_| ()),
                "sending" => mail_create_sending(c, z, send_domain.get_untracked())
                    .await
                    .map(|_| ()),
                "plus_on" => mail_set_plus_addressing(c, z, true).await.map(|_| ()),
                "plus_off" => mail_set_plus_addressing(c, z, false).await.map(|_| ()),
                _ => Ok(()),
            };
            match result {
                Ok(()) => {
                    app.ok("Cloudflare accepted the change. Refresh to review status.");
                    match kind {
                        "destination" => new_dest.set(String::new()),
                        "rule" => {
                            local.set(String::new());
                            destination.set(String::new());
                            activate_with_rule.set(false);
                        }
                        "sending" => send_domain.set(String::new()),
                        _ => {}
                    }
                    state.refetch();
                    dests.refetch();
                    rules.refetch();
                }
                Err(e) => error.set(e.text()),
            }
            busy.set(false);
        });
    };
    view! {
        <Title text="Mail · FlareArc"/>
        <PageHead title="Mail" sub="Route incoming mail and send from your domains.">
            <button class="btn btn--secondary" on:click=move |_|{state.refetch();dests.refetch();rules.refetch();}>"Refresh status"</button>
        </PageHead>
        <div class="mail-toolbar">
            <label for="mail-zone">"Domain"</label>
            <select id="mail-zone" class="select" prop:value=move ||zone.get() on:change=move |e|zone.set(event_target_value(&e))>
                {move ||zones.get().and_then(|r|r.ok()).unwrap_or_default().into_iter().map(|z|view!{<option value=z.id>{z.name}</option>}).collect_view()}
            </select>
        </div>
        <nav class="mail-tabs" aria-label="Mail sections" role="tablist">
            { ["overview","routing","sending","activity","integrations","settings"].into_iter().map(|t|view!{
                <button type="button" role="tab" aria-selected=move ||(tab.get()==t).to_string() class:active=move ||tab.get()==t on:click=move |_|tab.set(t.to_string())>{t.to_uppercase()}</button>
            }).collect_view()}
        </nav>
        <Show when=move ||!error.get().is_empty()><p class="mail-error" role="alert">{move ||error.get()}</p></Show>
        <Suspense fallback=||view!{<SkeletonRows n=5/>}>
            {move ||state.get().map(|r|match r {Err(e)=>view!{<p class="mail-error" role="alert">{e.text()}</p>}.into_any(),Ok(v)=>{
                let status=field(&v["routing"]["value"],"status");
                let zone_name=field(&v,"zone");
                let sending=v["sending"]["value"].as_array().cloned().unwrap_or_default();
                let mx=v["mx"].as_array().cloned().unwrap_or_default();
                let sending_send= sending.clone();
                let sending_settings= sending.clone();
                let status_overview=status.clone();
                let routing_error=field(&v["routing"],"error");
                let sending_error=field(&v["sending"],"error");
                let status_routing=status.clone();
                let status_ready=status=="ready";
                let zone_health=zone_name.clone();
                let zone_alias=zone_name.clone();
                let zone_placeholder=zone_name.clone();
                let send_count=sending.len();
                let mx_count=mx.len();
                let plus=v["routing"]["value"]["support_subaddress"].as_bool();
                view!{<div class="mail-content">
                    <Show when=move ||tab.get()=="overview">
                        <div class="mail-grid">
                            <section class="panel mail-feature"><div class="panel__body"><span class="mail-kicker">"01 / RECEIVE"</span><h2>"Route incoming mail"</h2><p>"Forward addresses on your domain to a verified inbox. Cloudflare handles delivery."</p><strong>{if routing_error=="—" {status_overview.clone()} else {routing_error.clone()}}</strong><small>{move ||format!("{} rules · {} destinations",rules.get().and_then(Result::ok).map_or(0,|items|items.len()),dests.get().and_then(Result::ok).map_or(0,|items|items.len()))}</small><button class="btn btn--primary" on:click=move |_|tab.set("routing".into())>"Manage routing"</button></div></section>
                            <section class="panel mail-feature"><div class="panel__body"><span class="mail-kicker">"02 / SEND"</span><h2>"Send from your domain"</h2><p>"Connect an app through Cloudflare Email Sending. Routing is optional."</p><strong>{if sending_error=="—" {format!("{} sending domains",send_count)} else {sending_error.clone()}}</strong><button class="btn btn--primary" on:click=move |_|tab.set("sending".into())>"Manage sending"</button></div></section>
                        </div>
                        <section class="panel"><div class="panel__body"><h2>"Domain health"</h2><p>{format!("{} · DNS {}",zone_health,field(&v,"zone_status"))}</p><p>{format!("{} MX records at the zone apex",mx_count)}</p></div></section>
                    </Show>
                    <Show when=move ||tab.get()=="routing">
                        <div class="mail-grid">
                            <section class="panel"><div class="panel__body"><span class="mail-kicker">"DOMAIN"</span><h2>"Receive mail"</h2><p>{format!("Routing status: {status_routing}")}</p><p>"Activating Routing changes MX records. Existing mail provider MX records block this action."</p><button class="btn btn--secondary" disabled=move ||busy.get() || status_ready on:click=move |_|action("routing")>"Activate routing"</button><Show when=move ||status_ready><MailRoutingDeactivate app=app zone=zone state=state/></Show></div></section>
                            <section class="panel"><div class="panel__body"><span class="mail-kicker">"DESTINATIONS"</span><h2>"Verified inboxes"</h2><Suspense fallback=||view!{<SkeletonRows n=2/>}>{move ||dests.get().map(|r|match r{Ok(rows)=>view!{<ul class="mail-list">{rows.into_iter().map(|d|{let id=field(&d,"id");let id_check=id.clone();let address=field(&d,"email");let verified=d["verified"].as_str().is_some();view!{<li><span>{address.clone()}</span><small>{if verified{"Verified"}else{"Check inbox to verify"}}</small><Show when=move ||!verified><button type="button" class="btn btn--ghost btn--sm" on:click=move |_|dests.refetch()>"I've verified — refresh"</button></Show><Show when=move ||id_check!="—"><MailDestinationRemove app=app dests=dests id=id.clone() address=address.clone()/></Show></li>}}).collect_view()}</ul>}.into_any(),Err(e)=>view!{<p role="alert">{e.text()}</p>}.into_any()})}</Suspense>
                                <form on:submit=move |e|{e.prevent_default();action("destination")}><label for="mail-dest">"Add destination"</label><div class="mail-inline"><input id="mail-dest" class="input" type="email" required placeholder="you@example.com" prop:value=move ||new_dest.get() on:input=move |e|new_dest.set(event_target_value(&e))/><button class="btn btn--secondary" disabled=move ||busy.get()>"Add destination"</button></div></form>
                            </div></section>
                        </div>
                        <section class="panel"><div class="panel__body"><h2>"Addresses"</h2><form on:submit=move |e|{e.prevent_default();action("rule")}><div class="mail-inline"><label for="mail-local">"Address name"</label><input id="mail-local" class="input" required placeholder="hello" prop:value=move ||local.get() on:input=move |e|local.set(event_target_value(&e))/><span>{format!("@{zone_alias}")}</span><label for="mail-rule-action">"Action"</label><select id="mail-rule-action" class="select" prop:value=move ||rule_action.get() on:change=move |e|{rule_action.set(event_target_value(&e));destination.set(String::new());}><option value="forward">"Forward"</option><option value="worker">"Send to Worker"</option><option value="drop">"Drop message"</option></select><Show when=move ||rule_action.get()=="forward"><label for="mail-forward">"Forward to"</label><select id="mail-forward" class="select" required prop:value=move ||destination.get() on:change=move |e|destination.set(event_target_value(&e))><option value="">"Select verified inbox"</option>{move ||dests.get().and_then(|r|r.ok()).unwrap_or_default().into_iter().filter(|d|d["verified"].as_str().is_some()).map(|d|{let e=field(&d,"email");let ev=e.clone();view!{<option value=ev>{e}</option>}}).collect_view()}</select></Show><Show when=move ||rule_action.get()=="worker"><label for="mail-worker">"Existing Worker"</label><select id="mail-worker" class="select" required prop:value=move ||destination.get() on:change=move |e|destination.set(event_target_value(&e))><option value="">"Select Worker"</option>{move ||workers.get().and_then(|r|r.ok()).unwrap_or_default().into_iter().filter_map(|w|w["id"].as_str().map(str::to_string)).map(|name|{let n=name.clone();view!{<option value=n>{name}</option>}}).collect_view()}</select><small>"Confirm the selected Worker exports an email handler. FlareArc does not deploy or modify it."</small></Show><Show when=move ||rule_action.get()=="drop"><small>"Messages to this address will be accepted and discarded without forwarding."</small></Show><button class="btn btn--primary" disabled=move ||busy.get()>"Create address"</button></div></form><div class="mail-inline"><label for="mail-rule-search">"Find address"</label><input id="mail-rule-search" class="input" type="search" placeholder="Alias, destination or action" prop:value=move ||rule_search.get() on:input=move |event|rule_search.set(event_target_value(&event))/><label for="mail-rule-state">"Status"</label><select id="mail-rule-state" class="select" prop:value=move ||rule_state.get() on:change=move |event|rule_state.set(event_target_value(&event))><option value="">"All"</option><option value="active">"Active"</option><option value="disabled">"Disabled"</option><option value="managed">"Managed by Wrangler"</option></select></div>
                            <Show when=move ||!status_ready><div class="mail-notice"><b>"Routing is not active"</b><p>"Cloudflare will review the zone and add its native locked MX records before this address is created. Existing non-Cloudflare MX records block the change."</p><label class="check"><input type="checkbox" prop:checked=move ||activate_with_rule.get() on:change=move |event|activate_with_rule.set(event_target_checked(&event))/>" Activate Email Routing and create this address in one confirmed action"</label></div></Show>
                            <Suspense fallback=||view!{<SkeletonRows n=3/>}>{move ||rules.get().map(|result|match result {
                                Err(error)=>view!{<p role="alert">{error.text()}</p>}.into_any(),
                                Ok(rows)=>{
                                    let query=rule_search.get().to_ascii_lowercase();
                                    let state_filter=rule_state.get();
                                    let visible=rows.into_iter().filter(|rule|{
                                        let searchable=format!("{} {} {}",field(rule,"name"),rule["matchers"],rule["actions"]).to_ascii_lowercase();
                                        let enabled=rule["enabled"]==true;
                                        let managed=rule["source"]=="wrangler";
                                        (query.is_empty()||searchable.contains(&query))&&match state_filter.as_str(){"active"=>enabled,"disabled"=>!enabled,"managed"=>managed,_=>true}
                                    }).collect::<Vec<_>>();
                                    if visible.is_empty(){view!{<p>"No routing addresses match this filter."</p>}.into_any()}else{view!{<ul class="mail-list">{visible.into_iter().map(|rule|{
                                        let label=rule["matchers"].as_array().and_then(|items|items.first()).map(|matcher|field(matcher,"value")).unwrap_or_else(||field(&rule,"name"));
                                        let first_action=rule["actions"].as_array().and_then(|items|items.first()).cloned().unwrap_or(Value::Null);
                                        let action_kind=field(&first_action,"type");
                                        let target=first_action["value"].as_array().and_then(|values|values.first()).and_then(Value::as_str).unwrap_or("").to_string();
                                        let action_summary=if target.is_empty(){action_kind.clone()}else{format!("{} → {}",action_kind,target)};
                                        let rule_id=field(&rule,"id");
                                        let rule_id_check=rule_id.clone();
                                        let rule_enabled=rule["enabled"]==true;
                                        let managed=rule["source"]=="wrangler";
                                        let editable=rule["matchers"].is_array()&&rule["actions"].as_array().map_or(0,Vec::len)==1&&matches!(action_kind.as_str(),"forward"|"worker"|"drop");
                                        view!{<li><span><b>{label}</b><small>{action_summary}</small></span><small>{if rule_enabled{"Active"}else{"Disabled"}}</small><Show when=move ||!managed && editable && rule_id_check!="—"><MailRuleActions app=app zone=zone rules=rules dests=dests workers=workers id=rule_id.clone() enabled=rule_enabled action=action_kind.clone() target=target.clone()/></Show><Show when=move ||managed><small>"Managed by Wrangler"</small></Show><Show when=move ||!managed && !editable><small>"Advanced rule · read-only"</small></Show></li>}
                                    }).collect_view()}</ul>}.into_any()}
                                }
                            })}</Suspense>
                        </div></section>
                        <MailRoutingSettings app=app zone=zone dests=dests/>
                    </Show>
                    <Show when=move ||tab.get()=="sending">
                        <section class="panel"><div class="panel__body"><span class="mail-kicker">"SENDING DOMAINS"</span><h2>"Send from a domain"</h2><p>"Cloudflare will provide the required DNS records. Review existing SPF and DMARC before making changes."</p><form on:submit=move |e|{e.prevent_default();action("sending")}><label for="mail-send-domain">"Domain or subdomain"</label><div class="mail-inline"><input id="mail-send-domain" class="input" required placeholder=zone_placeholder.clone() prop:value=move ||send_domain.get() on:input=move |e|send_domain.set(event_target_value(&e))/><button class="btn btn--primary" disabled=move ||busy.get()>"Set up sending"</button></div></form><ul class="mail-list">{sending_send.clone().into_iter().map(|d|{let tag=field(&d,"tag");let tag_check=tag.clone();let return_path=field(&d,"return_path");let selector=field(&d,"dkim_selector");let suppressed=if d["drop_suppressed_recipients"]==true{"drop and continue"}else{"reject whole request"};view!{<li><span><b>{field(&d,"name")}</b><small>{format!("DKIM {selector} · return-path {return_path}")}</small><small>{format!("Suppressed recipient behavior: {suppressed}")}</small></span><small>{if d["enabled"]==true{"Enabled"}else{"Pending or disabled"}}</small><Show when=move ||tag_check!="—"><MailSendingRemove app=app zone=zone state=state tag=tag.clone()/></Show></li>}}).collect_view()}</ul></div></section>
                        <MailSendingPreferences app=app zone=zone state=state domains=sending_send.clone()/>
                        <MailSendingDns app=app zone=zone domains=sending_send.clone()/>
                        <MailComposer app=app zone=zone domains=sending_send.clone()/>
                    </Show>
                    <Show when=move ||tab.get()=="activity"><MailActivity app=app zone=zone/></Show>
                    <Show when=move ||tab.get()=="integrations"><section class="panel"><div class="panel__body"><span class="mail-kicker">"CONNECT AN APP"</span><h2>"SMTP and REST API"</h2><p>"Create an Email Sending API token in Cloudflare. Store it in your app's secret manager."</p><dl class="mail-config"><dt>"SMTP host"</dt><dd>"smtp.mx.cloudflare.net"</dd><dt>"Port"</dt><dd>"465 · implicit TLS"</dd><dt>"Username"</dt><dd>"api_token"</dd><dt>"Password"</dt><dd>"Your Email Sending API token"</dd><dt>"REST"</dt><dd>"POST /accounts/{account_id}/email/sending/send"</dd></dl><a class="btn btn--secondary" href="https://dash.cloudflare.com/profile/api-tokens" target="_blank" rel="noopener noreferrer">"Create API token in Cloudflare"</a></div></section><MailCredentials app=app/><MailConnectionGuide/><section class="panel"><div class="panel__body"><span class="mail-kicker">"WORKERS & QUEUES"</span><h2>"Email integrations"</h2><p>"Worker routing is available in the Routing tab and selects only Workers already in this account. Queue event delivery is at least once; consumers must deduplicate event IDs."</p><div class="mail-notice"><b>"Queue management is limited"</b><p>"Cloudflare documents Email Sending events, but its public Event Subscriptions OpenAPI source union does not yet expose the email.sending source. FlareArc will not invent that request schema. Configure the subscription with Cloudflare's supported Dashboard or Wrangler flow, scoped to one exact sending domain."</p></div><div class="mail-inline"><button type="button" class="btn btn--secondary" on:click=move |_|tab.set("routing".into())>"Configure Worker routing"</button><a class="btn btn--secondary" href="https://developers.cloudflare.com/queues/event-subscriptions/manage-event-subscriptions/" target="_blank" rel="noopener noreferrer">"Open event subscription guide"</a><a class="btn btn--secondary" href="https://developers.cloudflare.com/email-service/reference/event-subscriptions/" target="_blank" rel="noopener noreferrer">"Email event schemas"</a></div></div></section></Show>
                    <Show when=move ||tab.get()=="settings"><MailDiagnostics app=app zone=zone/><section class="panel"><div class="panel__body"><h2>"DNS records"</h2><p>"MX records at this zone apex"</p><ul class="mail-list">{mx.clone().into_iter().map(|m|view!{<li>{field(&m,"content")}</li>}).collect_view()}</ul><p>"Sending DNS is managed per exact domain. Routing changes incoming MX at the apex."</p><Show when=move ||plus.is_some()><p>{format!("Plus-addressing: {}",if plus==Some(true){"On"}else{"Off"})}</p><button class="btn btn--secondary" on:click=move |_|action(if plus==Some(true){"plus_off"}else{"plus_on"})>"Change plus-addressing"</button></Show></div></section><MailSuppressions app=app zone=zone domains=sending_settings.clone()/><MailLimits/></Show>
                </div>}.into_any()
            }})}
        </Suspense>
    }
}

#[component]
fn MailComposer(app: Ap, zone: RwSignal<String>, domains: Vec<Value>) -> impl IntoView {
    let from_local = RwSignal::new(String::new());
    let from_domain = RwSignal::new(String::new());
    let to = RwSignal::new(String::new());
    let cc = RwSignal::new(String::new());
    let bcc = RwSignal::new(String::new());
    let reply_to = RwSignal::new(String::new());
    let subject = RwSignal::new(String::new());
    let text = RwSignal::new(String::new());
    let html = RwSignal::new(String::new());
    let advanced = RwSignal::new(false);
    let attachments = RwSignal::new(Vec::<MailAttachmentInput>::new());
    let confirmed = RwSignal::new(false);
    let busy = RwSignal::new(false);
    let outcome = RwSignal::new(String::new());
    let submit = move |e: leptos::ev::SubmitEvent| {
        e.prevent_default();
        if busy.get_untracked() {
            return;
        }
        if !confirmed.get_untracked() {
            outcome.set("Review and confirm the recipients and content before sending.".into());
            return;
        }
        busy.set(true);
        outcome.set(String::new());
        let input = MailSendInput {
            zone: zone.get_untracked(),
            from: format!(
                "{}@{}",
                from_local.get_untracked(),
                from_domain.get_untracked()
            ),
            to: addresses(to.get_untracked()),
            cc: addresses(cc.get_untracked()),
            bcc: addresses(bcc.get_untracked()),
            reply_to: Option::from(reply_to.get_untracked()).filter(|value| !value.is_empty()),
            subject: subject.get_untracked(),
            text: text.get_untracked(),
            html: Option::from(html.get_untracked()).filter(|value| !value.is_empty()),
            attachments: attachments.get_untracked(),
        };
        let c = app.ctx();
        leptos::task::spawn_local(async move {
            match mail_send(c, input).await {
                Ok(v) => {
                    outcome.set(format!(
                        "Message {} · Delivered [{}]: {} · Queued [{}]: {} · Bounced [{}]: {} · Suppressed [{}]: {}",
                        field(&v, "message_id"),
                        v["delivered"].as_array().map_or(0, Vec::len),
                        field(&v, "delivered"),
                        v["queued"].as_array().map_or(0, Vec::len),
                        field(&v, "queued"),
                        v["permanent_bounces"].as_array().map_or(0, Vec::len),
                        field(&v, "permanent_bounces"),
                        v["suppressed_recipients"].as_array().map_or(0, Vec::len),
                        field(&v, "suppressed_recipients")
                    ));
                    confirmed.set(false);
                }
                Err(e) => outcome.set(e.text()),
            }
            busy.set(false);
        });
    };
    let enabled_domains = domains
        .iter()
        .filter(|domain| domain["enabled"] == true)
        .map(|domain| field(domain, "name"))
        .collect::<Vec<_>>();
    let domain_options = enabled_domains.clone();
    view! {<section class="panel"><div class="panel__body"><span class="mail-kicker">"COMPOSE"</span><h2>"Send an email"</h2><p>"Cloudflare may require an API token for sending. If your OAuth grant is rejected, connect your application through SMTP or REST."</p>
        <form on:submit=submit class="mail-compose">
            <label for="mail-from-local">"From"</label><div class="mail-sender"><input id="mail-from-local" class="input" required maxlength="64" prop:value=move ||from_local.get() on:input=move |event|from_local.set(event_target_value(&event)) placeholder="notifications"/><span>"@"</span><select id="mail-from-domain" class="select" required prop:value=move ||from_domain.get() on:change=move |event|from_domain.set(event_target_value(&event))><option value="">"Choose enabled domain"</option>{domain_options.into_iter().map(|domain|{let d=domain.clone();view!{<option value=domain>{d}</option>}}).collect_view()}</select></div>
            <small>{format!("Enabled domains: {}",enabled_domains.join(", "))}</small>
            <label for="mail-to">"To"</label><input id="mail-to" class="input" required prop:value=move ||to.get() on:input=move |e|to.set(event_target_value(&e)) placeholder="recipient@example.com"/><small>"Separate recipients with commas. Maximum 50."</small>
            <button type="button" class="btn btn--ghost mail-advanced" aria-expanded=move ||advanced.get() on:click=move |_|advanced.set(!advanced.get_untracked())>{move ||if advanced.get(){"Hide CC, BCC and Reply-To"}else{"Add CC, BCC or Reply-To"}}</button>
            <Show when=move ||advanced.get()><div class="mail-compose__advanced"><label for="mail-cc">"CC"</label><input id="mail-cc" class="input" prop:value=move ||cc.get() on:input=move |e|cc.set(event_target_value(&e))/><label for="mail-bcc">"BCC"</label><input id="mail-bcc" class="input" prop:value=move ||bcc.get() on:input=move |e|bcc.set(event_target_value(&e))/><label for="mail-reply">"Reply-To"</label><input id="mail-reply" class="input" type="email" prop:value=move ||reply_to.get() on:input=move |e|reply_to.set(event_target_value(&e))/></div></Show>
            <label for="mail-subject">"Subject"</label><input id="mail-subject" class="input" required maxlength="998" prop:value=move ||subject.get() on:input=move |e|subject.set(event_target_value(&e))/>
            <label for="mail-body">"Plain text message"</label><textarea id="mail-body" class="input" rows="8" prop:value=move ||text.get() on:input=move |e|text.set(event_target_value(&e))></textarea>
            <label for="mail-html">"HTML (optional)"</label><textarea id="mail-html" class="input mail-code" rows="6" prop:value=move ||html.get() on:input=move |e|html.set(event_target_value(&e))></textarea><small>"HTML is sent to Cloudflare as entered. FlareArc does not execute it or load remote images in this preview."</small>
            <Show when=move ||!html.get().is_empty()><details><summary>"Safe HTML source preview"</summary><pre class="mail-html-source">{move ||html.get()}</pre></details></Show>
            <label for="mail-attachments">"Attachments"</label><input id="mail-attachments" class="input" type="file" multiple on:change=move |event|load_mail_files(event,attachments,outcome)/><small>"Up to 10 files; total encoded message must remain below 24 MiB."</small>
            <Show when=move ||!attachments.get().is_empty()><ul class="mail-list">{move ||attachments.get().into_iter().enumerate().map(|(index,item)|{let size=item.content.len()*3/4;view!{<li><span><b>{item.filename}</b><small>{format!("{} · about {} KiB",if item.content_type.is_empty(){"application/octet-stream"}else{&item.content_type},size.div_ceil(1024))}</small></span><button type="button" class="btn btn--ghost btn--sm" on:click=move |_|attachments.update(|items|{if index<items.len(){items.remove(index);}})>"Remove"</button></li>}}).collect_view()}</ul></Show>
            <label class="check"><input type="checkbox" prop:checked=move ||confirmed.get() on:change=move |e|confirmed.set(event_target_checked(&e))/>" I reviewed the recipients and content and want to send this transactional email now."</label>
            <button class="btn btn--primary" disabled=move ||busy.get() || !confirmed.get()>{move ||if busy.get(){"Sending…"}else{"Send email"}}</button>
        </form><Show when=move ||!outcome.get().is_empty()><p role="status">{move ||outcome.get()}</p></Show>
    </div></section>}
}

#[component]
fn MailRoutingSettings(
    app: Ap,
    zone: RwSignal<String>,
    dests: Resource<Result<Vec<Value>, AppError>>,
) -> impl IntoView {
    let workers = Resource::new(move || app.ctx(), |c| mail_workers(c));
    let rule = Resource::new(
        move || (app.ctx(), zone.get()),
        |(c, z)| async move {
            if z.is_empty() {
                Ok(Value::Null)
            } else {
                mail_catch_all(c, z).await
            }
        },
    );
    let target = RwSignal::new(String::new());
    let enabled = RwSignal::new(false);
    let action_type = RwSignal::new(String::from("forward"));
    let message = RwSignal::new(String::new());
    let busy = RwSignal::new(false);
    Effect::new(move |_| {
        if let Some(Ok(current)) = rule.get() {
            enabled.set(current["enabled"] == true);
            if let Some(kind) = current["actions"]
                .as_array()
                .and_then(|a| a.first())
                .and_then(|a| a["type"].as_str())
            {
                if matches!(kind, "forward" | "worker" | "drop") {
                    action_type.set(kind.to_string());
                }
            }
            if let Some(address) = current["actions"]
                .as_array()
                .and_then(|a| a.first())
                .and_then(|a| a["value"].as_array())
                .and_then(|a| a.first())
                .and_then(Value::as_str)
            {
                target.set(address.to_string());
            }
        }
    });
    let save = move |e: leptos::ev::SubmitEvent| {
        e.prevent_default();
        if busy.get_untracked() {
            return;
        }
        busy.set(true);
        message.set(String::new());
        let (c, z) = (app.ctx(), zone.get_untracked());
        leptos::task::spawn_local(async move {
            match mail_set_catch_all(
                c,
                z,
                enabled.get_untracked(),
                action_type.get_untracked(),
                target.get_untracked(),
            )
            .await
            {
                Ok(_) => {
                    message.set("Catch-all updated on Cloudflare.".into());
                    rule.refetch();
                }
                Err(e) => message.set(e.text()),
            }
            busy.set(false);
        });
    };
    view! {<section class="panel"><div class="panel__body"><span class="mail-kicker">"ADVANCED ROUTING"</span><h2>"Catch-all"</h2><p>"Applies to unmatched mail at the zone apex. Forwarding all addresses may increase spam."</p>
        <Suspense fallback=||view!{<SkeletonRows n=2/>}>{move ||rule.get().map(|r|match r {Ok(v)=>view!{<p>{format!("Cloudflare status: {}",if v["enabled"]==true{"Active"}else{"Disabled"})}</p>}.into_any(),Err(e)=>view!{<p role="alert">{e.text()}</p>}.into_any()})}</Suspense>
        <form on:submit=save class="mail-compose">
            <label><input type="checkbox" prop:checked=move ||enabled.get() on:change=move |e|enabled.set(event_target_checked(&e))/>" Enable catch-all"</label>
            <label for="mail-catch-action">"Action"</label><select id="mail-catch-action" class="select" prop:value=move ||action_type.get() on:change=move |e|{action_type.set(event_target_value(&e));target.set(String::new());}><option value="forward">"Forward"</option><option value="worker">"Send to Worker"</option><option value="drop">"Drop"</option></select>
            <Show when=move ||action_type.get()=="forward"><label for="mail-catch-target">"Verified destination"</label><select id="mail-catch-target" class="select" required prop:value=move ||target.get() on:change=move |e|target.set(event_target_value(&e))><option value="">"Choose destination"</option>{move ||dests.get().and_then(|result|result.ok()).unwrap_or_default().into_iter().filter(|item|item["verified"].as_str().is_some()).map(|item|{let address=field(&item,"email");let a=address.clone();view!{<option value=a>{address}</option>}}).collect_view()}</select></Show>
            <Show when=move ||action_type.get()=="worker"><label for="mail-catch-worker">"Existing Worker"</label><select id="mail-catch-worker" class="select" required prop:value=move ||target.get() on:change=move |e|target.set(event_target_value(&e))><option value="">"Select Worker"</option>{move ||workers.get().and_then(|r|r.ok()).unwrap_or_default().into_iter().filter_map(|w|w["id"].as_str().map(str::to_string)).map(|name|{let n=name.clone();view!{<option value=n>{name}</option>}}).collect_view()}</select><small>"Confirm this Worker exports an email handler."</small></Show>
            <button class="btn btn--secondary" disabled=move ||busy.get()>"Save catch-all"</button>
        </form><Show when=move ||!message.get().is_empty()><p role="status">{move ||message.get()}</p></Show>
    </div></section>}
}

#[component]
fn MailSuppressions(app: Ap, zone: RwSignal<String>, domains: Vec<Value>) -> impl IntoView {
    let rows = Resource::new(move || app.ctx(), |c| mail_suppressions(c));
    let address = RwSignal::new(String::new());
    let note = RwSignal::new(String::new());
    let scope_type = RwSignal::new(String::from("account"));
    let scope_value = RwSignal::new(String::new());
    let expires_at = RwSignal::new(String::new());
    let filter_email = RwSignal::new(String::new());
    let filter_scope = RwSignal::new(String::new());
    let busy = RwSignal::new(false);
    let message = RwSignal::new(String::new());
    let add = move |e: leptos::ev::SubmitEvent| {
        e.prevent_default();
        if busy.get_untracked() {
            return;
        }
        busy.set(true);
        message.set(String::new());
        let c = app.ctx();
        leptos::task::spawn_local(async move {
            match mail_add_suppression(
                c,
                zone.get_untracked(),
                address.get_untracked(),
                note.get_untracked(),
                scope_type.get_untracked(),
                scope_value.get_untracked(),
                expires_at.get_untracked(),
            )
            .await
            {
                Ok(_) => {
                    rows.refetch();
                    message.set("Suppression added.".into());
                    address.set(String::new());
                    note.set(String::new());
                }
                Err(e) => message.set(e.text()),
            }
            busy.set(false);
        });
    };
    view! {<section class="panel"><div class="panel__body"><span class="mail-kicker">"SENDING SAFETY"</span><h2>"Suppressions"</h2><p>"Cloudflare blocks sending to these recipients. Provider-managed entries remain read-only."</p>
        <div class="mail-inline"><label for="mail-suppress-filter">"Filter email or reason"</label><input id="mail-suppress-filter" class="input" prop:value=move ||filter_email.get() on:input=move |event|filter_email.set(event_target_value(&event))/><label for="mail-suppress-filter-scope">"Scope"</label><select id="mail-suppress-filter-scope" class="select" prop:value=move ||filter_scope.get() on:change=move |event|filter_scope.set(event_target_value(&event))><option value="">"All scopes"</option><option value="account">"Account"</option><option value="sending_domain">"Sending domain"</option></select></div>
        <Suspense fallback=||view!{<SkeletonRows n=3/>}>{move ||rows.get().map(|r|match r{Ok(items)=>{let query=filter_email.get().to_ascii_lowercase();let scope_query=filter_scope.get();view!{<ul class="mail-list">{items.into_iter().filter(|item|{let text=format!("{} {}",field(item,"email"),field(item,"reason")).to_ascii_lowercase();let scope=item["scope"]["type"].as_str().unwrap_or("");(query.is_empty()||text.contains(&query))&&(scope_query.is_empty()||scope==scope_query.as_str())}).map(|item|{let id=field(&item,"id");let removable=item["read_only"]==false && id!="—";let note=field(&item,"note");let expiry=field(&item,"expires_at");let scope=match item["scope"]["type"].as_str(){Some("sending_domain")=>format!("domain {}",field(&item["scope"],"value")),Some("account")=>"entire account".into(),_=>"scope unknown".into()};view!{<li><span><b>{field(&item,"email")}</b><small>{format!("{} · reason: {} · expires: {}",scope,field(&item,"reason"),expiry)}</small></span><small>{if item["read_only"]==true{"Read-only"}else if item["read_only"]==false{"Customer managed"}else{"Management unknown"}}</small><Show when=move ||removable><MailSuppressionAction app=app rows=rows id=id.clone() note=note.clone() expires_at=expiry.clone()/></Show></li>}}).collect_view()}</ul>}.into_any()},Err(e)=>view!{<p role="alert">{e.text()}</p>}.into_any()})}</Suspense>
        <form class="mail-compose" on:submit=add><label for="mail-suppress-address">"Recipient to block"</label><input id="mail-suppress-address" class="input" type="email" required prop:value=move ||address.get() on:input=move |e|address.set(event_target_value(&e))/><label for="mail-suppress-scope">"Scope"</label><select id="mail-suppress-scope" class="select" prop:value=move ||scope_type.get() on:change=move |e|scope_type.set(event_target_value(&e))><option value="account">"Entire account"</option><option value="sending_domain">"One sending domain"</option></select><Show when=move ||scope_type.get()=="sending_domain"><label for="mail-suppress-domain">"Exact sending domain"</label><select id="mail-suppress-domain" class="select" required prop:value=move ||scope_value.get() on:change=move |e|scope_value.set(event_target_value(&e))><option value="">"Choose domain"</option>{domains.clone().into_iter().map(|domain|{let name=field(&domain,"name");let n=name.clone();view!{<option value=n>{name}</option>}}).collect_view()}</select></Show><label for="mail-suppress-expiry">"Expires at (optional RFC 3339)"</label><input id="mail-suppress-expiry" class="input" placeholder="2027-01-01T00:00:00Z" prop:value=move ||expires_at.get() on:input=move |e|expires_at.set(event_target_value(&e))/><label for="mail-suppress-note">"Note"</label><input id="mail-suppress-note" class="input" maxlength="1000" prop:value=move ||note.get() on:input=move |e|note.set(event_target_value(&e))/><button class="btn btn--secondary" disabled=move ||busy.get()>"Add suppression"</button></form>
        <Show when=move ||!message.get().is_empty()><p role="status">{move ||message.get()}</p></Show>
    </div></section>}
}

#[component]
fn MailDiagnostics(app: Ap, zone: RwSignal<String>) -> impl IntoView {
    let requested = RwSignal::new(false);
    let report = Resource::new(
        move || (app.ctx(), zone.get(), requested.get()),
        |(c, z, enabled)| async move {
            if !enabled || z.is_empty() {
                Ok(Value::Null)
            } else {
                mail_diagnose(c, z).await
            }
        },
    );
    view! {<section class="panel"><div class="panel__body"><span class="mail-kicker">"READ-ONLY CHECK"</span><h2>"Diagnose this domain"</h2><p>"Checks Cloudflare state and permissions without sending mail, changing DNS or probing SMTP."</p><button type="button" class="btn btn--secondary" on:click=move |_|{requested.set(true);report.refetch();}>"Run diagnostics"</button><Show when=move ||requested.get()><Suspense fallback=||view!{<SkeletonRows n=4/>}>{move ||report.get().map(|result|match result{Err(error)=>view!{<p role="alert">{error.text()}</p>}.into_any(),Ok(value)=>view!{<p class="muted">{format!("Checked {}",field(&value,"checked_at"))}</p><ul class="mail-list">{value["checks"].as_array().cloned().unwrap_or_default().into_iter().map(|check|view!{<li><span><b>{field(&check,"label")}</b><small>{field(&check,"detail")}</small></span><span><small class=format!("mail-status mail-status--{}",field(&check,"status"))>{field(&check,"status")}</small><small>{field(&check,"cta")}</small></span></li>}).collect_view()}</ul>}.into_any()})}</Suspense></Show></div></section>}
}

#[component]
fn MailLimits() -> impl IntoView {
    view! {<section class="panel"><div class="panel__body"><span class="mail-kicker">"PUBLISHED LIMITS"</span><h2>"Usage and limits"</h2><p>"FlareArc does not infer billing from Activity events. Your current plan, daily reputation quota and billable usage remain unknown unless Cloudflare exposes them authoritatively."</p><dl class="mail-config"><dt>"Recipients"</dt><dd>"50 per message across To, CC and BCC"</dd><dt>"Message size"</dt><dd>"25 MiB provider limit; FlareArc uses a 24 MiB encoded safety limit"</dd><dt>"Subject"</dt><dd>"998 characters"</dd><dt>"Custom headers"</dt><dd>"16 KiB provider limit; the FlareArc composer does not expose custom headers"</dd><dt>"Routing"</dt><dd>"200 rules per domain · 200 destinations per account"</dd><dt>"Domains"</dt><dd>"30 per zone across Email services"</dd><dt>"Free sending"</dt><dd>"Verified destinations only; those sends are free and do not consume included outbound quota"</dd><dt>"Paid sending"</dt><dd>"3,000 outbound emails per account per billing month included, then $0.35 per 1,000; Workers Paid base and taxes are separate"</dd><dt>"Daily quota"</dt><dd>"Dynamic by account reputation; 429 or SMTP 451 can indicate throttling"</dd></dl><p class="muted">"Published limits are documentation snapshots, not an account quota or invoice. Delivered means accepted by the recipient mail server, not guaranteed inbox placement."</p><div class="mail-inline"><a class="btn btn--secondary" href="https://developers.cloudflare.com/email-service/platform/limits/" target="_blank" rel="noopener noreferrer">"Cloudflare limits"</a><a class="btn btn--secondary" href="https://developers.cloudflare.com/email-service/platform/pricing/" target="_blank" rel="noopener noreferrer">"Pricing details"</a></div></div></section>}
}

#[component]
fn MailConnectionGuide() -> impl IntoView {
    let app = use_ap();
    let account = app.account();
    let env_account = account;
    let env = Signal::derive(move || {
        format!("SMTP_HOST=smtp.mx.cloudflare.net\nSMTP_PORT=465\nSMTP_SECURE=true\nSMTP_USER=api_token\nSMTP_PASSWORD=<CLOUDFLARE_EMAIL_SENDING_TOKEN>\nSMTP_FROM=notifications@your-sending-domain.example\nCLOUDFLARE_ACCOUNT_ID={}\nCLOUDFLARE_EMAIL_API_TOKEN=<CLOUDFLARE_EMAIL_SENDING_TOKEN>",env_account.get())
    });
    let curl = Signal::derive(move || {
        format!(
            concat!(
                "curl 'https://api.cloudflare.com/client/v4/accounts/{}/email/sending/send' \\\n",
                "  -H 'Authorization: Bearer <CLOUDFLARE_EMAIL_SENDING_TOKEN>' \\\n",
                "  -H 'Content-Type: application/json' \\\n",
                "  --data '{{\"from\":\"notifications@your-sending-domain.example\",\"to\":[\"recipient@example.net\"],\"subject\":\"Hello\",\"text\":\"Transactional message\"}}'"
            ),
            account.get()
        )
    });
    let worker = Signal::derive(|| {
        "// wrangler.jsonc — merge this binding; do not replace existing config\n{\n  \"send_email\": [{ \"name\": \"EMAIL\" }]\n}\n\n// Worker runtime\nawait env.EMAIL.send({\n  from: \"notifications@your-sending-domain.example\",\n  to: \"recipient@example.net\",\n  subject: \"Hello\",\n  text: \"Transactional message\"\n});".to_string()
    });
    let language = RwSignal::new(String::from("node"));
    let code_account = account;
    let code = Signal::derive(move || {
        let account = code_account.get();
        match language.get().as_str() {
            "python" => format!("import os, requests\n\nresponse = requests.post(\n    \"https://api.cloudflare.com/client/v4/accounts/{account}/email/sending/send\",\n    headers={{\"Authorization\": f\"Bearer {{os.environ['CLOUDFLARE_EMAIL_API_TOKEN']}}\"}},\n    json={{\"from\": \"notifications@your-sending-domain.example\", \"to\": [\"recipient@example.net\"], \"subject\": \"Hello\", \"text\": \"Transactional message\"}},\n    timeout=30,\n)\nresponse.raise_for_status()"),
            "rust" => format!("let client = reqwest::Client::new();\nlet response = client\n    .post(\"https://api.cloudflare.com/client/v4/accounts/{account}/email/sending/send\")\n    .bearer_auth(std::env::var(\"CLOUDFLARE_EMAIL_API_TOKEN\")?)\n    .json(&serde_json::json!({{\n        \"from\": \"notifications@your-sending-domain.example\",\n        \"to\": [\"recipient@example.net\"],\n        \"subject\": \"Hello\",\n        \"text\": \"Transactional message\"\n    }}))\n    .send().await?\n    .error_for_status()?;"),
            "php" => format!("<?php\n$ch = curl_init('https://api.cloudflare.com/client/v4/accounts/{account}/email/sending/send');\ncurl_setopt_array($ch, [\n  CURLOPT_POST => true,\n  CURLOPT_RETURNTRANSFER => true,\n  CURLOPT_HTTPHEADER => ['Authorization: Bearer '.getenv('CLOUDFLARE_EMAIL_API_TOKEN'), 'Content-Type: application/json'],\n  CURLOPT_POSTFIELDS => json_encode(['from'=>'notifications@your-sending-domain.example','to'=>['recipient@example.net'],'subject'=>'Hello','text'=>'Transactional message'])\n]);\n$response = curl_exec($ch);\nif ($response === false || curl_getinfo($ch, CURLINFO_RESPONSE_CODE) >= 400) {{ throw new RuntimeException(curl_error($ch)); }}"),
            _ => format!("const response = await fetch(\n  'https://api.cloudflare.com/client/v4/accounts/{account}/email/sending/send',\n  {{\n    method: 'POST',\n    headers: {{ Authorization: `Bearer ${{process.env.CLOUDFLARE_EMAIL_API_TOKEN}}`, 'Content-Type': 'application/json' }},\n    body: JSON.stringify({{ from: 'notifications@your-sending-domain.example', to: ['recipient@example.net'], subject: 'Hello', text: 'Transactional message' }})\n  }}\n);\nif (!response.ok) throw new Error(`Cloudflare Email API: ${{response.status}}`);"),
        }
    });
    view! {<section class="panel"><div class="panel__body"><span class="mail-kicker">"SERVER-SIDE CONFIG"</span><h2>"Connection snippets"</h2><p>"Keep tokens in a backend secret manager. Never paste them into browser JavaScript, a public repository or a mobile application."</p><h3>"SMTP environment"</h3><CopyBox text=env/><h3>"REST request"</h3><CopyBox text=curl/><div class="mail-inline"><label for="mail-code-language">"Application example"</label><select id="mail-code-language" class="select" prop:value=move ||language.get() on:change=move |event|language.set(event_target_value(&event))><option value="node">"Node / TypeScript"</option><option value="python">"Python"</option><option value="rust">"Rust"</option><option value="php">"PHP"</option></select></div><CopyBox text=code/><details class="mail-integration-presets"><summary>"Common application presets"</summary><dl class="mail-config"><dt>"n8n / WordPress"</dt><dd>"SMTP · host smtp.mx.cloudflare.net · port 465 · SSL/TLS · username api_token"</dd><dt>"Authentik / Vaultwarden"</dt><dd>"SMTP · implicit TLS · From must belong to an enabled sending domain"</dd><dt>"Grafana / Nextcloud"</dt><dd>"SMTP · port 465 · password from a backend secret · certificate verification enabled"</dd></dl><p class="muted">"Environment-variable names differ by application. Map these verified transport values in that application's own secret configuration; FlareArc never signs in to it."</p></details><h3>"Workers binding"</h3><CopyBox text=worker/><p class="muted">"The binding is native to code running on Cloudflare Workers. SMTP uses implicit TLS on port 465; do not substitute port 587 or disable certificate verification."</p></div></section>}
}

#[component]
fn MailCredentials(app: Ap) -> impl IntoView {
    let token_scope = app.with_value(|ctx| ctx.optional_scopes_granted || ctx.dev_fixture);
    let tokens = Resource::new(
        move || (app.ctx(), token_scope),
        |(c, enabled)| async move {
            if enabled {
                mail_tokens(c).await
            } else {
                Ok(Vec::<Value>::new())
            }
        },
    );
    let name = RwSignal::new(String::new());
    let days = RwSignal::new(30u32);
    let consent = RwSignal::new(false);
    let busy = RwSignal::new(false);
    let message = RwSignal::new(String::new());
    let secret = RwSignal::new(None::<MailTokenSecret>);
    let reveal = RwSignal::new(false);
    let pending_revoke = RwSignal::new(String::new());
    Effect::new(move |_| {
        app.account().track();
        secret.set(None);
        reveal.set(false);
    });
    let create = move |e: leptos::ev::SubmitEvent| {
        e.prevent_default();
        if busy.get_untracked() {
            return;
        }
        busy.set(true);
        message.set(String::new());
        let c = app.ctx();
        leptos::task::spawn_local(async move {
            match mail_create_token(
                c,
                name.get_untracked(),
                days.get_untracked(),
                consent.get_untracked(),
            )
            .await
            {
                Ok(value) => {
                    secret.set(Some(value));
                    tokens.refetch();
                    name.set(String::new());
                    consent.set(false);
                }
                Err(e) => message.set(e.text()),
            }
            busy.set(false);
        });
    };
    let revoke = move |id: String| {
        if busy.get_untracked() {
            return;
        }
        busy.set(true);
        message.set(String::new());
        let c = app.ctx();
        leptos::task::spawn_local(async move {
            match mail_revoke_token(c, id).await {
                Ok(()) => {
                    tokens.refetch();
                    message.set("Token revoked.".into());
                    pending_revoke.set(String::new());
                }
                Err(e) => message.set(e.text()),
            }
            busy.set(false);
        });
    };
    view! {<section class="panel"><div class="panel__body"><span class="mail-kicker">"CREDENTIALS"</span><h2>"Email Sending tokens"</h2><p>"An account-scoped token can send from every sending domain in this account. Copy its secret into your app when it appears; it cannot be shown again."</p>
        <Show when=move ||!token_scope><div class="mail-notice"><b>"Additional consent required"</b><p>"Token provisioning is optional and does not affect Routing or domain management."</p><a class="btn btn--secondary" href="/auth/login?access=mail" rel="external">"Reconnect to grant token creation"</a></div></Show>
        <Show when=move ||token_scope>
        <form class="mail-compose" on:submit=create><label for="mail-token-name">"Token name"</label><input id="mail-token-name" class="input" required maxlength="80" prop:value=move ||name.get() on:input=move |e|name.set(event_target_value(&e))/><label for="mail-token-days">"Expires after"</label><select id="mail-token-days" class="select" prop:value=move ||days.get().to_string() on:change=move |e|days.set(event_target_value(&e).parse().unwrap_or(30))><option value="1">"1 day"</option><option value="7">"7 days"</option><option value="30" selected>"30 days"</option><option value="90">"90 days"</option><option value="365">"1 year"</option></select><label class="check"><input type="checkbox" prop:checked=move ||consent.get() on:change=move |e|consent.set(event_target_checked(&e))/>" I understand this token can send from all configured domains in this account."</label><button class="btn btn--primary" disabled=move ||busy.get() || !consent.get()>"Create token"</button></form>
        <Show when=move ||secret.get().is_some()><div class="mail-secret" role="region" aria-label="One-time Email Sending token"><h3>"Copy this token now"</h3><p>"Cloudflare will not show the secret again."</p><input class="input" aria-label="One-time token value" readonly type=move ||if reveal.get(){"text"}else{"password"} prop:value=move ||secret.get().map(|s|s.value).unwrap_or_default()/><div class="mail-inline"><button type="button" class="btn btn--secondary" on:click=move |_|reveal.set(!reveal.get_untracked())>{move ||if reveal.get(){"Hide token"}else{"Reveal token"}}</button><button type="button" class="btn btn--secondary" on:click=move |_|{if let Some(s)=secret.get_untracked(){crate::util::copy_text(s.value);}}>"Copy token"</button><button type="button" class="btn btn--secondary" on:click=move |_|{secret.set(None);reveal.set(false);}>"Close"</button></div></div></Show>
        <Suspense fallback=||view!{<SkeletonRows n=2/>}>{move ||tokens.get().map(|r|match r{Ok(items)=>view!{<ul class="mail-list">{items.into_iter().map(|item|{let id=field(&item,"id");let token_managed=item["managed"]==true;let id_check=StoredValue::new(id.clone());let id_other=StoredValue::new(id.clone());let id_set=StoredValue::new(id.clone());let revoke_id=StoredValue::new(id.clone());let do_revoke=StoredValue::new(move |_:leptos::ev::MouseEvent|{if busy.get_untracked(){return;}busy.set(true);message.set(String::new());let c=app.ctx();let token_id=revoke_id.get_value();leptos::task::spawn_local(async move{match mail_revoke_token(c,token_id).await{Ok(())=>{tokens.refetch();message.set("Token revoked.".into());pending_revoke.set(String::new());}Err(e)=>{message.set(e.text());}}busy.set(false);});});view!{<li><span><b>{field(&item,"name")}</b><small>{format!("{} · expires {}",field(&item,"status"),field(&item,"expires_on"))}</small></span><Show when=move ||token_managed && pending_revoke.get()==id_check.get_value()><button class="btn btn--danger btn--sm" on:click=move |e| do_revoke.with_value(|f| f(e))>"Confirm revoke"</button></Show><Show when=move ||token_managed && pending_revoke.get()!=id_other.get_value()><button class="btn btn--ghost btn--sm" on:click=move |_|pending_revoke.set(id_set.get_value())>"Revoke"</button></Show></li>}}).collect_view()}</ul>}.into_any(),Err(e)=>view!{<p role="alert">{e.text()}<a href="https://dash.cloudflare.com/profile/api-tokens" target="_blank" rel="noopener noreferrer">"Manage tokens in Cloudflare"</a></p>}.into_any()})}</Suspense>
        </Show>
        <Show when=move ||!message.get().is_empty()><p role="status">{move ||message.get()}</p></Show>
    </div></section>}
}

#[component]
fn MailSendingPreferences(
    app: Ap,
    zone: RwSignal<String>,
    state: Resource<Result<Value, AppError>>,
    domains: Vec<Value>,
) -> impl IntoView {
    let selected = RwSignal::new(String::new());
    let preview = RwSignal::new(false);
    let drop_suppressed = RwSignal::new(false);
    let confirmed = RwSignal::new(false);
    let busy = RwSignal::new(false);
    let message = RwSignal::new(String::new());
    let choices = domains.clone();
    let select = move |event| {
        let tag = event_target_value(&event);
        if let Some(domain) = choices.iter().find(|domain| domain["tag"] == tag) {
            preview.set(domain["preview_enabled"] == true);
            drop_suppressed.set(domain["drop_suppressed_recipients"] == true);
        }
        confirmed.set(false);
        selected.set(tag);
    };
    let save = move |event: leptos::ev::SubmitEvent| {
        event.prevent_default();
        if busy.get_untracked() {
            return;
        }
        busy.set(true);
        message.set(String::new());
        let (c, z, tag) = (app.ctx(), zone.get_untracked(), selected.get_untracked());
        leptos::task::spawn_local(async move {
            match mail_set_sending_preferences(
                c,
                z,
                tag,
                preview.get_untracked(),
                drop_suppressed.get_untracked(),
                confirmed.get_untracked(),
            )
            .await
            {
                Ok(_) => {
                    message.set("Sending preferences updated on Cloudflare.".into());
                    state.refetch();
                    confirmed.set(false);
                }
                Err(error) => message.set(error.text()),
            }
            busy.set(false);
        });
    };
    view! {<section class="panel"><div class="panel__body"><span class="mail-kicker">"DELIVERY & PRIVACY"</span><h2>"Sending preferences"</h2><p>"These settings apply only to the exact sending domain selected below."</p><form class="mail-compose" on:submit=save><label for="mail-pref-domain">"Sending domain"</label><select id="mail-pref-domain" class="select" required prop:value=move ||selected.get() on:change=select><option value="">"Choose domain"</option>{domains.into_iter().filter_map(|domain|{let tag=domain["tag"].as_str()?.to_string();let name=field(&domain,"name");Some(view!{<option value=tag>{name}</option>})}).collect_view()}</select><label class="check"><input type="checkbox" prop:checked=move ||preview.get() on:change=move |e|preview.set(event_target_checked(&e))/>" Store sent-message previews in Cloudflare Activity"</label><small>"Off keeps message content out of Activity previews. Enabling it allows Cloudflare to retain preview content."</small><label class="check"><input type="checkbox" prop:checked=move ||drop_suppressed.get() on:change=move |e|drop_suppressed.set(event_target_checked(&e))/>" Drop suppressed recipients and deliver to the rest"</label><small>"When off, one suppressed recipient can reject the entire send request. When on, delivery may be partial."</small><label class="check"><input type="checkbox" prop:checked=move ||confirmed.get() on:change=move |e|confirmed.set(event_target_checked(&e))/>" I understand the retention and partial-delivery effects."</label><button class="btn btn--secondary" disabled=move ||busy.get() || selected.get().is_empty() || !confirmed.get()>"Save preferences"</button></form><Show when=move ||!message.get().is_empty()><p role="status">{move ||message.get()}</p></Show></div></section>}
}

#[component]
fn MailSendingDns(app: Ap, zone: RwSignal<String>, domains: Vec<Value>) -> impl IntoView {
    let selected = RwSignal::new(String::new());
    let records = Resource::new(
        move || (app.ctx(), zone.get(), selected.get()),
        |(c, z, tag)| async move {
            if z.is_empty() || tag.is_empty() {
                Ok(Value::Null)
            } else {
                mail_sending_dns(c, z, tag).await
            }
        },
    );
    view! {<section class="panel"><div class="panel__body"><span class="mail-kicker">"DNS HEALTH"</span><h2>"Required sending records"</h2><p>"Select a configured domain to read Cloudflare's current requirements. Review conflicts before editing DNS."</p>
        <label for="mail-dns-domain">"Sending domain"</label><select id="mail-dns-domain" class="select" prop:value=move ||selected.get() on:change=move |e|selected.set(event_target_value(&e))><option value="">"Choose domain"</option>{domains.into_iter().filter_map(|d|{let tag=d["tag"].as_str()?.to_string();let name=field(&d,"name");Some(view!{<option value=tag>{name}</option>})}).collect_view()}</select>
        <button type="button" class="btn btn--ghost" on:click=move |_|records.refetch()>"Refresh DNS"</button>
        <Suspense fallback=||view!{<SkeletonRows n=3/>}>{move ||records.get().map(|result|match result{
            Err(error)=>view!{<p role="alert">{error.text()}</p>}.into_any(),
            Ok(value)=>view!{<ul class="mail-list">{value.as_array().cloned().unwrap_or_default().into_iter().map(|check|{
                let observed=check["actual"].as_array().cloned().unwrap_or_default().into_iter().map(|record|field(&record,"content")).collect::<Vec<_>>().join(", ");
                let observed_check=observed.clone();
                let reason=field(&check,"reason");
                let reason_check=reason.clone();
                view!{<li><span><b>{format!("{} {}",field(&check["expected"],"type"),field(&check["expected"],"name"))}</b><small>{format!("Expected: {}",field(&check["expected"],"content"))}</small><Show when=move ||!observed_check.is_empty()><small>{format!("Observed: {observed}")}</small></Show><Show when=move ||reason_check!="—"><small>{reason.clone()}</small></Show></span><small>{format!("{}{}",field(&check,"status"),check["expected"]["priority"].as_u64().map(|priority|format!(" · priority {priority}")).unwrap_or_default())}</small></li>}
            }).collect_view()}</ul>}.into_any()
        })}</Suspense>
    </div></section>}
}

#[component]
fn MailRuleActions(
    app: Ap,
    zone: RwSignal<String>,
    rules: Resource<Result<Vec<Value>, AppError>>,
    dests: Resource<Result<Vec<Value>, AppError>>,
    workers: Resource<Result<Vec<Value>, AppError>>,
    id: String,
    enabled: bool,
    action: String,
    target: String,
) -> impl IntoView {
    let pending = RwSignal::new(false);
    let editing = RwSignal::new(false);
    let edit_action = RwSignal::new(action);
    let edit_target = RwSignal::new(target);
    let busy = RwSignal::new(false);
    let error = RwSignal::new(String::new());
    let toggle_id = id.clone();
    let delete_id = id.clone();
    let edit_id = id;
    let toggle = move |_| {
        if busy.get_untracked() {
            return;
        }
        busy.set(true);
        error.set(String::new());
        let (c, z, id) = (app.ctx(), zone.get_untracked(), toggle_id.clone());
        leptos::task::spawn_local(async move {
            match mail_set_rule_enabled(c, z, id, !enabled).await {
                Ok(_) => rules.refetch(),
                Err(e) => error.set(e.text()),
            }
            busy.set(false);
        });
    };
    let remove = move |_| {
        if busy.get_untracked() {
            return;
        }
        busy.set(true);
        error.set(String::new());
        let (c, z, id) = (app.ctx(), zone.get_untracked(), delete_id.clone());
        leptos::task::spawn_local(async move {
            match mail_remove_rule(c, z, id).await {
                Ok(()) => rules.refetch(),
                Err(e) => error.set(e.text()),
            }
            busy.set(false);
        });
    };
    let save = move |event: leptos::ev::SubmitEvent| {
        event.prevent_default();
        if busy.get_untracked() {
            return;
        }
        busy.set(true);
        error.set(String::new());
        let (c, z, id) = (app.ctx(), zone.get_untracked(), edit_id.clone());
        leptos::task::spawn_local(async move {
            match mail_update_rule_action(
                c,
                z,
                id,
                edit_action.get_untracked(),
                edit_target.get_untracked(),
            )
            .await
            {
                Ok(_) => {
                    editing.set(false);
                    rules.refetch();
                }
                Err(value) => error.set(value.text()),
            }
            busy.set(false);
        });
    };
    let remove = StoredValue::new(remove);
    let save = StoredValue::new(save);
    view! {<span class="mail-row-actions"><button class="btn btn--ghost btn--sm" disabled=move ||busy.get() on:click=toggle>{if enabled{"Disable"}else{"Enable"}}</button><button type="button" class="btn btn--ghost btn--sm" on:click=move |_|editing.set(!editing.get_untracked())>"Edit action"</button><Show when=move ||!pending.get()><button class="btn btn--ghost btn--sm" on:click=move |_|pending.set(true)>"Delete"</button></Show><Show when=move ||pending.get()><button class="btn btn--danger btn--sm" disabled=move ||busy.get() on:click=move |e| remove.with_value(|f| f(e))>"Confirm delete"</button><button class="btn btn--ghost btn--sm" on:click=move |_|pending.set(false)>"Cancel"</button></Show><Show when=move ||editing.get()><form class="mail-rule-edit" on:submit=move |e| save.with_value(|f| f(e))><select class="select" aria-label="Routing action" prop:value=move ||edit_action.get() on:change=move |e|{edit_action.set(event_target_value(&e));edit_target.set(String::new());}><option value="forward">"Forward"</option><option value="worker">"Worker"</option><option value="drop">"Drop"</option></select><Show when=move ||edit_action.get()=="forward"><select class="select" required aria-label="Forwarding destination" prop:value=move ||edit_target.get() on:change=move |e|edit_target.set(event_target_value(&e))><option value="">"Choose destination"</option>{move ||dests.get().and_then(|result|result.ok()).unwrap_or_default().into_iter().filter(|item|item["verified"].as_str().is_some()).map(|item|{let value=field(&item,"email");let v=value.clone();view!{<option value=v>{value}</option>}}).collect_view()}</select></Show><Show when=move ||edit_action.get()=="worker"><select class="select" required aria-label="Email Worker" prop:value=move ||edit_target.get() on:change=move |e|edit_target.set(event_target_value(&e))><option value="">"Choose Worker"</option>{move ||workers.get().and_then(|result|result.ok()).unwrap_or_default().into_iter().filter_map(|item|item["id"].as_str().map(str::to_string)).map(|value|{let v=value.clone();view!{<option value=v>{value}</option>}}).collect_view()}</select></Show><button class="btn btn--secondary btn--sm" disabled=move ||busy.get()>"Save action"</button></form></Show><Show when=move ||!error.get().is_empty()><small role="alert">{move ||error.get()}</small></Show></span>}
}

#[component]
fn MailDestinationRemove(
    app: Ap,
    dests: Resource<Result<Vec<Value>, AppError>>,
    id: String,
    address: String,
) -> impl IntoView {
    let confirm = RwSignal::new(false);
    let busy = RwSignal::new(false);
    let message = RwSignal::new(String::new());
    let remove_id = id;
    let address_copy = address.clone();
    let remove = move |_| {
        if busy.get_untracked() {
            return;
        }
        busy.set(true);
        message.set(String::new());
        let (c, id) = (app.ctx(), remove_id.clone());
        leptos::task::spawn_local(async move {
            match mail_remove_destination(c, id).await {
                Ok(()) => {
                    app.ok("Destination removed after checking routing dependencies.");
                    dests.refetch();
                }
                Err(error) => message.set(error.text()),
            }
            busy.set(false);
        });
    };
    let remove = StoredValue::new(remove);
    view! {<span class="mail-row-actions"><Show when=move ||!confirm.get()><button type="button" class="btn btn--ghost btn--sm" on:click=move |_|confirm.set(true)>"Remove"</button></Show><Show when=move ||confirm.get()><small>{format!("Removing {address_copy} can also remove Free-plan recipient verification.")}</small><button type="button" class="btn btn--danger btn--sm" disabled=move ||busy.get() on:click=move |e| remove.with_value(|f| f(e))>"Confirm remove"</button><button type="button" class="btn btn--ghost btn--sm" on:click=move |_|confirm.set(false)>"Cancel"</button></Show><Show when=move ||!message.get().is_empty()><small role="alert">{move ||message.get()}</small></Show></span>}
}

#[component]
fn MailRoutingDeactivate(
    app: Ap,
    zone: RwSignal<String>,
    state: Resource<Result<Value, AppError>>,
) -> impl IntoView {
    let confirm = RwSignal::new(false);
    let busy = RwSignal::new(false);
    let message = RwSignal::new(String::new());
    let remove = move |_| {
        if busy.get_untracked() {
            return;
        }
        busy.set(true);
        let (c, z) = (app.ctx(), zone.get_untracked());
        leptos::task::spawn_local(async move {
            match mail_deactivate_routing(c, z, true).await {
                Ok(_) => {
                    app.ok("Email Routing was disabled. Review DNS before using another provider.");
                    confirm.set(false);
                    state.refetch();
                }
                Err(error) => message.set(error.text()),
            }
            busy.set(false);
        });
    };
    view! {<div class="mail-danger"><Show when=move ||!confirm.get()><button type="button" class="btn btn--ghost" on:click=move |_|confirm.set(true)>"Disable routing"</button></Show><Show when=move ||confirm.get()><p>"Incoming aliases and catch-all delivery for this domain will stop."</p><button type="button" class="btn btn--danger" disabled=move ||busy.get() on:click=remove>"Confirm disable routing"</button><button type="button" class="btn btn--ghost" on:click=move |_|confirm.set(false)>"Cancel"</button></Show><Show when=move ||!message.get().is_empty()><small role="alert">{move ||message.get()}</small></Show></div>}
}

#[component]
fn MailSendingRemove(
    app: Ap,
    zone: RwSignal<String>,
    state: Resource<Result<Value, AppError>>,
    tag: String,
) -> impl IntoView {
    let confirm = RwSignal::new(false);
    let busy = RwSignal::new(false);
    let message = RwSignal::new(String::new());
    let remove_tag = tag;
    let remove = move |_| {
        if busy.get_untracked() {
            return;
        }
        busy.set(true);
        let (c, z, tag) = (app.ctx(), zone.get_untracked(), remove_tag.clone());
        leptos::task::spawn_local(async move {
            match mail_remove_sending(c, z, tag).await {
                Ok(()) => {
                    app.ok("Sending domain removed. Applications using it can no longer send.");
                    state.refetch();
                }
                Err(error) => message.set(error.text()),
            }
            busy.set(false);
        });
    };
    let remove = StoredValue::new(remove);
    view! {<span class="mail-row-actions"><Show when=move ||!confirm.get()><button type="button" class="btn btn--ghost btn--sm" on:click=move |_|confirm.set(true)>"Remove"</button></Show><Show when=move ||confirm.get()><button type="button" class="btn btn--danger btn--sm" disabled=move ||busy.get() on:click=move |e| remove.with_value(|f| f(e))>"Confirm remove"</button><button type="button" class="btn btn--ghost btn--sm" on:click=move |_|confirm.set(false)>"Cancel"</button></Show><Show when=move ||!message.get().is_empty()><small role="alert">{move ||message.get()}</small></Show></span>}
}

#[component]
fn MailActivity(app: Ap, zone: RwSignal<String>) -> impl IntoView {
    let kind = RwSignal::new(String::from("sending"));
    let days = RwSignal::new(1u8);
    let status_filter = RwSignal::new(String::new());
    let verified_only = RwSignal::new(false);
    let rows = Resource::new(
        move || (app.ctx(), zone.get(), kind.get(), days.get()),
        |(c, z, k, d)| async move {
            if z.is_empty() {
                Ok(vec![])
            } else {
                mail_activity(c, z, k, d).await
            }
        },
    );
    let metrics = Resource::new(
        move || (app.ctx(), zone.get(), kind.get(), days.get()),
        |(c, z, k, d)| async move {
            if z.is_empty() {
                Ok(vec![])
            } else {
                mail_metrics(c, z, k, d).await
            }
        },
    );
    view! {<section class="panel"><div class="panel__body"><span class="mail-kicker">"CLOUDFLARE ANALYTICS"</span><h2>"Mail activity"</h2><p>"Recent Cloudflare events. Delivery can remain queued; this is not an inbox or billing record."</p><div class="mail-inline"><label for="mail-activity-service">"Service"</label><select id="mail-activity-service" class="select" prop:value=move ||kind.get() on:change=move |e|kind.set(event_target_value(&e))><option value="sending">"Outgoing"</option><option value="routing">"Incoming"</option></select><label for="mail-activity-range">"Range"</label><select id="mail-activity-range" class="select" prop:value=move ||days.get().to_string() on:change=move |e|days.set(event_target_value(&e).parse().unwrap_or(1))><option value="1">"24 hours"</option><option value="7">"7 days"</option><option value="30">"30 days"</option></select><button type="button" class="btn btn--ghost" on:click=move |_|{rows.refetch();metrics.refetch();}>"Refresh events"</button></div>
        <div class="mail-inline"><label for="mail-activity-status">"Status"</label><select id="mail-activity-status" class="select" prop:value=move ||status_filter.get() on:change=move |event|status_filter.set(event_target_value(&event))><option value="">"All statuses"</option><option value="delivered">"Delivered"</option><option value="sent_or_queued">"Sent / queued"</option><option value="deliveryFailed">"Delivery failed"</option><option value="rejected">"Rejected"</option><option value="failed">"Failed"</option><option value="forwarded">"Forwarded"</option><option value="handled">"Handled"</option><option value="dropped">"Dropped"</option><option value="error">"Error"</option></select><Show when=move ||kind.get()=="sending"><label class="check"><input type="checkbox" prop:checked=move ||verified_only.get() on:change=move |event|verified_only.set(event_target_checked(&event))/>" Verified recipients only"</label></Show></div>
        <Suspense fallback=||view!{<SkeletonRows n=2/>}>{move ||metrics.get().map(|result|match result{Err(error)=>view!{<div class="mail-notice"><b>"Aggregate metrics unavailable"</b><p>{error.text()}</p></div>}.into_any(),Ok(groups)=>{let delivered=metric_count(&groups,&["delivered"]);let failed=metric_count(&groups,&["deliveryFailed","rejected","failed","error"]);let routed=metric_count(&groups,&["forwarded","handled","dropped"]);let denominator=delivered+failed;let rate=(denominator>0).then(||format!("{:.1}%",delivered as f64*100.0/denominator as f64)).unwrap_or_else(||"—".into());view!{<div class="mail-metrics"><article><span>"Latest final outcomes"</span><strong>{denominator+routed}</strong><small>"One latest event per message-recipient"</small></article><article><span>{if kind.get()=="sending"{"Delivered"}else{"Forwarded / handled / dropped"}}</span><strong>{if kind.get()=="sending"{delivered}else{routed}}</strong><small>"Provider-reported events"</small></article><article><span>"Delivery rate"</span><strong>{if kind.get()=="sending"{rate}else{"Not applicable".into()}}</strong><small>"Delivered ÷ delivered + failed/rejected final outcomes"</small></article></div>}.into_any()}})}</Suspense>
        <Suspense fallback=||view!{<SkeletonRows n=5/>}>{move ||rows.get().map(|result|match result{
            Err(error)=>view!{<p role="alert">{error.text()}</p>}.into_any(),
            Ok(items)=>{
                let status=status_filter.get();
                let verified=verified_only.get()&&kind.get()=="sending";
                let visible=items.into_iter().filter(|event|{
                    (status.is_empty()||if status=="sent_or_queued"{matches!(event["status"].as_str(),Some("sent"|"queued"))}else{event["status"].as_str()==Some(status.as_str())})&&(!verified||event["isVerifiedRecipient"]==1||event["isVerifiedRecipient"]==true)
                }).collect::<Vec<_>>();
                if visible.is_empty(){view!{<p>"No events match this filter and range. Analytics being unavailable is reported separately."</p>}.into_any()}else{view!{<ul class="mail-list">{visible.into_iter().map(|event|{let error=field(&event,"errorDetail");let error_check=error.clone();let rule=field(&event,"ruleMatched");let rule_check=rule.clone();view!{<li><span><b>{format!("{} · {}",activity_status(&event),field(&event,"subject"))}</b><small>{format!("{} → {}",field(&event,"from"),field(&event,"to"))}</small><small>{format!("Message {} · session {}",field(&event,"messageId"),field(&event,"sessionId"))}</small><small>{format!("SPF {} · DKIM {} · DMARC {} · ARC {}",field(&event,"spf"),field(&event,"dkim"),field(&event,"dmarc"),field(&event,"arc"))}</small><Show when=move ||rule_check!="—"><small>{format!("Rule {rule}")}</small></Show></span><span><small>{field(&event,"datetime")}</small><small>{format!("Final event: {} · verified recipient: {}",field(&event,"isLastEvent"),field(&event,"isVerifiedRecipient"))}</small><Show when=move ||error_check!="—"><small>{error.clone()}</small></Show></span></li>}}).collect_view()}</ul>}.into_any()}
            }
        })}</Suspense>
    </div></section>}
}

#[component]
fn MailSuppressionAction(
    app: Ap,
    rows: Resource<Result<Vec<Value>, AppError>>,
    id: String,
    note: String,
    expires_at: String,
) -> impl IntoView {
    let pending = RwSignal::new(false);
    let editing = RwSignal::new(false);
    let edit_note = RwSignal::new(if note == "—" { String::new() } else { note });
    let edit_expiry = RwSignal::new(if expires_at == "—" {
        String::new()
    } else {
        expires_at
    });
    let busy = RwSignal::new(false);
    let error = RwSignal::new(String::new());
    let remove_id = id.clone();
    let edit_id = id;
    let remove = move |_| {
        if busy.get_untracked() {
            return;
        }
        busy.set(true);
        error.set(String::new());
        let (c, id) = (app.ctx(), remove_id.clone());
        leptos::task::spawn_local(async move {
            match mail_remove_suppression(c, id).await {
                Ok(()) => rows.refetch(),
                Err(e) => error.set(e.text()),
            }
            busy.set(false);
        });
    };
    let save = move |event: leptos::ev::SubmitEvent| {
        event.prevent_default();
        if busy.get_untracked() {
            return;
        }
        busy.set(true);
        error.set(String::new());
        let (c, id) = (app.ctx(), edit_id.clone());
        leptos::task::spawn_local(async move {
            match mail_update_suppression(
                c,
                id,
                edit_note.get_untracked(),
                edit_expiry.get_untracked(),
            )
            .await
            {
                Ok(_) => {
                    editing.set(false);
                    rows.refetch();
                }
                Err(value) => error.set(value.text()),
            }
            busy.set(false);
        });
    };
    let remove = StoredValue::new(remove);
    let save = StoredValue::new(save);
    view! {<span class="mail-row-actions"><button type="button" class="btn btn--ghost btn--sm" on:click=move |_|editing.set(!editing.get_untracked())>"Edit"</button><Show when=move ||!pending.get()><button type="button" class="btn btn--ghost btn--sm" on:click=move |_|pending.set(true)>"Remove"</button></Show><Show when=move ||pending.get()><small>"Only unblock a complaint or hard-bounce recipient after confirming the address is valid and the recipient has agreed to receive mail again."</small><button type="button" class="btn btn--danger btn--sm" disabled=move ||busy.get() on:click=move |e| remove.with_value(|f| f(e))>"Confirm removal"</button><button type="button" class="btn btn--ghost btn--sm" on:click=move |_|pending.set(false)>"Cancel"</button></Show><Show when=move ||editing.get()><form class="mail-rule-edit" on:submit=move |e| save.with_value(|f| f(e))><input class="input" aria-label="Suppression note" maxlength="1000" placeholder="Note" prop:value=move ||edit_note.get() on:input=move |event|edit_note.set(event_target_value(&event))/><input class="input" aria-label="Suppression expiry" placeholder="RFC 3339 expiry or empty for never" prop:value=move ||edit_expiry.get() on:input=move |event|edit_expiry.set(event_target_value(&event))/><button class="btn btn--secondary btn--sm" disabled=move ||busy.get()>"Save"</button></form></Show><Show when=move ||!error.get().is_empty()><small role="alert">{move ||error.get()}</small></Show></span>}
}
