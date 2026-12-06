use crate::api::*;
use crate::components::{default_zone, CopyBox, PageHead, SkeletonRows};
use crate::i18n::{t, ts};
use crate::model::*;
use crate::tx;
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
        "sent" => ts("mail.status.sent"),
        "queued" => ts("mail.status.queued"),
        "delivered" => ts("mail.status.delivered"),
        "deliveryFailed" => ts("mail.status.delivery_failed"),
        "rejected" => ts("mail.status.rejected"),
        "failed" => ts("mail.status.failed"),
        "forwarded" => ts("mail.status.forwarded"),
        "handled" => ts("mail.status.handled"),
        "dropped" => ts("mail.status.dropped"),
        "error" => ts("mail.status.error"),
        _ => raw,
    }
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
            message.set(ts("mail.file.too_many"));
            return;
        }
        leptos::task::spawn_local(async move {
            let mut next = Vec::with_capacity(picked.len());
            for file in picked {
                let filename = file.name();
                let content_type = file.type_();
                let Ok(buffer) = JsFuture::from(file.array_buffer()).await else {
                    message.set(tx!("mail.file.read_error", filename = filename));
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
                message.set(ts("mail.file.too_large"));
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
    let tab = RwSignal::new(String::from("overview"));
    let state = Resource::new(
        move || (app.ctx(), zone.get()),
        move |(c, z)| async move {
            if z.is_empty() {
                Ok(Value::Null)
            } else {
                mail_overview(c, z).await
            }
        },
    );
    let dests = Resource::new(
        move || app.ctx(),
        move |c| {
            guidance.capture_for(&c.account).observe(
                "mail.verified",
                mail_destinations(c),
                |value| {
                    crate::onboarding::confirmed(
                        value
                            .iter()
                            .any(|r| r["verified"].as_str().is_some_and(|s| !s.is_empty())),
                    )
                },
            )
        },
    );
    crate::guidance_snapshot!(guidance, dests, "mail.verified", |value| {
        crate::onboarding::confirmed(
            value
                .iter()
                .any(|r| r["verified"].as_str().is_some_and(|v| !v.is_empty())),
        )
    });
    let workers = Resource::new(
        move || (app.ctx(), tab.get()),
        move |(c, section)| async move {
            if section == "routing" {
                mail_workers(c).await
            } else {
                Ok(vec![])
            }
        },
    );
    let rules = Resource::new(
        move || (app.ctx(), zone.get()),
        move |(c, z)| async move {
            if z.is_empty() {
                Ok(vec![])
            } else {
                guidance
                    .capture_for(&c.account)
                    .observe("mail.routed", mail_rules(c, z), |value| {
                        crate::onboarding::confirmed(value.iter().any(|r| {
                            r["enabled"] == true
                                && r["actions"]
                                    .as_array()
                                    .is_some_and(|a| a.iter().any(|v| v["type"] == "forward"))
                        }))
                    })
                    .await
            }
        },
    );
    crate::guidance_snapshot!(guidance, rules, "mail.routed", |value| {
        crate::onboarding::confirmed(value.iter().any(|r| {
            r["enabled"] == true
                && r["actions"]
                    .as_array()
                    .is_some_and(|a| a.iter().any(|v| v["type"] == "forward"))
        }))
    });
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
                        guidance
                            .capture_action_for(&c.account)
                            .observe(
                                "mail.routed",
                                mail_add_rule(
                                    c,
                                    z,
                                    local.get_untracked(),
                                    rule_action.get_untracked(),
                                    destination.get_untracked(),
                                ),
                                |value| crate::onboarding::confirmed(value["enabled"] == true),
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
                    app.ok(&ts("mail.toast.change_ok"));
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
        <Title text=ts("mail.title")/>
        <PageHead title=t("mail.head") sub=t("mail.sub") tooltip="tip.mail">
            <button class="btn btn--secondary" on:click=move |_|{state.refetch();dests.refetch();rules.refetch();}>{t("mail.refresh")}</button>
        </PageHead>
        <div data-tour="mail.zone-bar" class="mail-toolbar">
            <label for="mail-zone">{t("mail.domain_label")}</label><crate::onboarding::HelpTrigger topic="mail.dns"/>
            <select id="mail-zone" class="select" prop:value=move ||zone.get() on:change=move |e|zone.set(event_target_value(&e))>
                {move ||zones.get().and_then(|r|r.ok()).unwrap_or_default().into_iter().map(|z|view!{<option value=z.id>{z.name}</option>}).collect_view()}
            </select>
        </div>
        <nav class="mail-tabs" aria-label=t("mail.sections") role="tablist">
            { ["overview","routing","sending","activity","integrations","settings"].into_iter().map(|tab_key|{
                let label = match tab_key {
                    "overview"     => ts("mail.tab.overview"),
                    "routing"      => ts("mail.tab.routing"),
                    "sending"      => ts("mail.tab.sending"),
                    "activity"     => ts("mail.tab.activity"),
                    "integrations" => ts("mail.tab.integrations"),
                    "settings"     => ts("mail.tab.settings"),
                    _              => tab_key.to_uppercase(),
                };
                view!{
                    <button data-tour=match tab_key {"routing"=>"mail.tab.routing","sending"=>"mail.tab.sending","integrations"=>"mail.tab.integrations",_=>""} type="button" role="tab" aria-selected=move ||(tab.get()==tab_key).to_string() class:active=move ||tab.get()==tab_key on:click=move |_|tab.set(tab_key.to_string())>{label}</button>
                }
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
                            <section class="panel mail-feature"><div class="panel__body"><span class="mail-kicker">{ts("mail.overview.kicker_receive")}</span><h2>{t("mail.overview.h2_receive")}</h2><p>{t("mail.overview.p_receive")}</p><strong>{if routing_error=="—" {status_overview.clone()} else {routing_error.clone()}}</strong><small>{move ||tx!("mail.overview.rules_dests", rules = rules.get().and_then(Result::ok).map_or(0,|items|items.len()), dests = dests.get().and_then(Result::ok).map_or(0,|items|items.len()))}</small><button class="btn btn--primary" on:click=move |_|tab.set("routing".into())>{t("mail.overview.btn_routing")}</button></div></section>
                            <section class="panel mail-feature"><div class="panel__body"><span class="mail-kicker">{ts("mail.overview.kicker_send")}</span><h2>{t("mail.overview.h2_send")}</h2><p>{t("mail.overview.p_send")}</p><strong>{if sending_error=="—" {tx!("mail.overview.send_count", n = send_count)} else {sending_error.clone()}}</strong><button class="btn btn--primary" on:click=move |_|tab.set("sending".into())>{t("mail.overview.btn_sending")}</button></div></section>
                        </div>
                        <section class="panel"><div class="panel__body"><h2>{t("mail.overview.h2_health")}</h2><p>{tx!("mail.overview.zone_dns", zone = zone_health, status = field(&v,"zone_status"))}</p><p>{tx!("mail.overview.mx_count", n = mx_count)}</p></div></section>
                    </Show>
                    <Show when=move ||tab.get()=="routing">
                        <div class="mail-grid">
                            <section class="panel"><div class="panel__body"><span class="mail-kicker">{ts("mail.routing.kicker_domain")}</span><h2>{t("mail.routing.h2_receive")}</h2><p>{tx!("mail.routing.routing_status", status = status_routing)}</p><p>{t("mail.routing.p_activate")}</p><button class="btn btn--secondary" disabled=move ||busy.get() || status_ready on:click=move |_|action("routing")>{t("mail.routing.btn_activate")}</button><Show when=move ||status_ready><MailRoutingDeactivate app=app zone=zone state=state/></Show></div></section>
                            <section class="panel"><div class="panel__body"><span class="mail-kicker">{ts("mail.routing.kicker_dests")}</span><h2>{t("mail.routing.h2_dests")}</h2><crate::onboarding::HelpTrigger topic="mail.routing"/><Suspense fallback=||view!{<SkeletonRows n=2/>}>{move ||dests.get().map(|r|match r{Ok(rows)=>view!{<ul class="mail-list">{rows.into_iter().map(|d|{let id=field(&d,"id");let id_check=id.clone();let address=field(&d,"email");let verified=d["verified"].as_str().is_some();view!{<li><span>{address.clone()}</span><small>{if verified{ts("mail.dest.verified")}else{ts("mail.dest.check_inbox")}}</small><Show when=move ||!verified><button type="button" class="btn btn--ghost btn--sm" on:click=move |_|dests.refetch()>{ts("mail.dest.btn_refresh")}</button></Show><Show when=move ||id_check!="—"><MailDestinationRemove app=app dests=dests id=id.clone() address=address.clone()/></Show></li>}}).collect_view()}</ul>}.into_any(),Err(e)=>view!{<p role="alert">{e.text()}</p>}.into_any()})}</Suspense>
                                <form on:submit=move |e|{e.prevent_default();action("destination")}><label for="mail-dest">{t("mail.routing.btn_add_dest")}</label><crate::onboarding::HelpTrigger topic="mail.routing"/><div class="mail-inline"><input data-tour="mail.destination" id="mail-dest" class="input" type="email" required placeholder=ts("mail.routing.dest_placeholder") prop:value=move ||new_dest.get() on:input=move |e|new_dest.set(event_target_value(&e))/><button data-tour="mail.destination.add" class="btn btn--secondary" disabled=move ||busy.get()>{t("mail.routing.btn_add_dest")}</button></div></form>
                            </div></section>
                        </div>
                        <section class="panel"><div class="panel__body"><h2>{t("mail.routing.h2_addresses")}</h2><crate::onboarding::HelpTrigger topic="mail.routing"/><form data-tour="mail.rule.form" on:submit=move |e|{e.prevent_default();action("rule")}><div class="mail-inline"><label for="mail-local">{t("mail.routing.label_name")}</label><input id="mail-local" class="input" required placeholder=ts("mail.routing.name_ph") prop:value=move ||local.get() on:input=move |e|local.set(event_target_value(&e))/><span>{format!("@{zone_alias}")}</span><label data-tour="mail.rule" for="mail-rule-action">{t("mail.routing.label_action")}</label><select id="mail-rule-action" class="select" prop:value=move ||rule_action.get() on:change=move |e|{rule_action.set(event_target_value(&e));destination.set(String::new());}><option value="forward">{ts("mail.routing.action_forward")}</option><option value="worker">{ts("mail.routing.action_worker")}</option><option value="drop">{ts("mail.routing.action_drop")}</option></select><Show when=move ||rule_action.get()=="forward"><label for="mail-forward">{t("mail.routing.label_forward_to")}</label><select id="mail-forward" class="select" required prop:value=move ||destination.get() on:change=move |e|destination.set(event_target_value(&e))><option value="">{ts("mail.routing.dest_ph")}</option>{move ||dests.get().and_then(|r|r.ok()).unwrap_or_default().into_iter().filter(|d|d["verified"].as_str().is_some()).map(|d|{let e=field(&d,"email");let ev=e.clone();view!{<option value=ev>{e}</option>}}).collect_view()}</select></Show><Show when=move ||rule_action.get()=="worker"><label for="mail-worker">{t("mail.routing.label_worker")}</label><select id="mail-worker" class="select" required prop:value=move ||destination.get() on:change=move |e|destination.set(event_target_value(&e))><option value="">{ts("mail.routing.worker_ph")}</option>{move ||workers.get().and_then(|r|r.ok()).unwrap_or_default().into_iter().filter_map(|w|w["id"].as_str().map(str::to_string)).map(|name|{let n=name.clone();view!{<option value=n>{name}</option>}}).collect_view()}</select><small>{t("mail.routing.worker_hint")}</small></Show><Show when=move ||rule_action.get()=="drop"><small>{t("mail.routing.drop_hint")}</small></Show><button data-tour="mail.rule.save" class="btn btn--primary" disabled=move ||busy.get()>{t("mail.routing.btn_create")}</button></div></form><div class="mail-inline"><label for="mail-rule-search">{t("mail.routing.label_find")}</label><input id="mail-rule-search" class="input" type="search" placeholder=ts("mail.routing.find_ph") prop:value=move ||rule_search.get() on:input=move |event|rule_search.set(event_target_value(&event))/><label for="mail-rule-state">{t("mail.routing.label_status")}</label><select id="mail-rule-state" class="select" prop:value=move ||rule_state.get() on:change=move |event|rule_state.set(event_target_value(&event))><option value="">{ts("mail.routing.filter_all")}</option><option value="active">{ts("mail.routing.filter_active")}</option><option value="disabled">{ts("mail.routing.filter_disabled")}</option><option value="managed">{ts("mail.routing.filter_managed")}</option></select></div>
                            <Show when=move ||!status_ready><div class="mail-notice"><b>{t("mail.routing.notice_inactive_title")}</b><p>{t("mail.routing.notice_inactive_body")}</p><label class="check"><input type="checkbox" prop:checked=move ||activate_with_rule.get() on:change=move |event|activate_with_rule.set(event_target_checked(&event))/>{t("mail.routing.notice_activate_check")}</label></div></Show>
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
                                    if visible.is_empty(){view!{<p>{t("mail.routing.empty")}</p>}.into_any()}else{view!{<ul class="mail-list">{visible.into_iter().map(|rule|{
                                        let label=rule["matchers"].as_array().and_then(|items|items.first()).map(|matcher|field(matcher,"value")).unwrap_or_else(||field(&rule,"name"));
                                        let first_action=rule["actions"].as_array().and_then(|items|items.first()).cloned().unwrap_or(Value::Null);
                                        let action_kind=field(&first_action,"type");
                                        let target=first_action["value"].as_array().and_then(|values|values.first()).and_then(Value::as_str).unwrap_or("").to_string();
                                        let action_summary=if target.is_empty(){action_kind.clone()}else{tx!("mail.routing.action_summary", action = action_kind, target = target)};
                                        let rule_id=field(&rule,"id");
                                        let rule_id_check=rule_id.clone();
                                        let rule_enabled=rule["enabled"]==true;
                                        let managed=rule["source"]=="wrangler";
                                        let editable=rule["matchers"].is_array()&&rule["actions"].as_array().map_or(0,Vec::len)==1&&matches!(action_kind.as_str(),"forward"|"worker"|"drop");
                                        view!{<li><span><b>{label}</b><small>{action_summary}</small></span><small>{if rule_enabled{ts("mail.routing.rule_active")}else{ts("mail.routing.rule_disabled")}}</small><Show when=move ||!managed && editable && rule_id_check!="—"><MailRuleActions app=app zone=zone rules=rules dests=dests workers=workers id=rule_id.clone() enabled=rule_enabled action=action_kind.clone() target=target.clone()/></Show><Show when=move ||managed><small>{ts("mail.routing.rule_managed")}</small></Show><Show when=move ||!managed && !editable><small>{ts("mail.routing.rule_advanced")}</small></Show></li>}
                                    }).collect_view()}</ul>}.into_any()}
                                }
                            })}</Suspense>
                        </div></section>
                        <MailRoutingSettings app=app zone=zone dests=dests/>
                    </Show>
                    <Show when=move ||tab.get()=="sending">
                        <section class="panel"><div class="panel__body"><span class="mail-kicker">{ts("mail.sending.kicker")}</span><h2>{t("mail.sending.h2")}</h2><crate::onboarding::HelpTrigger topic="mail.sending"/><p>{t("mail.sending.p")}</p><form on:submit=move |e|{e.prevent_default();action("sending")}><label data-tour="mail.sending-domain" for="mail-send-domain">{t("mail.sending.label_domain")}</label><div class="mail-inline"><input id="mail-send-domain" class="input" required placeholder=zone_placeholder.clone() prop:value=move ||send_domain.get() on:input=move |e|send_domain.set(event_target_value(&e))/><button class="btn btn--primary" disabled=move ||busy.get()>{t("mail.sending.btn_setup")}</button></div></form><ul class="mail-list">{sending_send.clone().into_iter().map(|d|{let tag=field(&d,"tag");let tag_check=tag.clone();let return_path=field(&d,"return_path");let selector=field(&d,"dkim_selector");let suppressed=if d["drop_suppressed_recipients"]==true{ts("mail.sending.suppressed_drop")}else{ts("mail.sending.suppressed_reject")};view!{<li><span><b>{field(&d,"name")}</b><small>{tx!("mail.sending.dkim_summary", selector = selector, return_path = return_path)}</small><small>{tx!("mail.sending.suppressed", suppressed = suppressed)}</small></span><small>{if d["enabled"]==true{ts("mail.sending.state_enabled")}else{ts("mail.sending.state_pending")}}</small><Show when=move ||tag_check!="—"><MailSendingRemove app=app zone=zone state=state tag=tag.clone()/></Show></li>}}).collect_view()}</ul></div></section>
                        <MailSendingPreferences app=app zone=zone state=state domains=sending_send.clone()/>
                        <MailSendingDns app=app zone=zone domains=sending_send.clone()/>
                        <MailComposer app=app zone=zone domains=sending_send.clone()/>
                    </Show>
                    <Show when=move ||tab.get()=="activity"><MailActivity app=app zone=zone/></Show>
                    <Show when=move ||tab.get()=="integrations"><section class="panel"><div class="panel__body"><span class="mail-kicker">{ts("mail.int.kicker_connect")}</span><h2>{t("mail.int.h2_smtp")}</h2><crate::onboarding::HelpTrigger topic="mail.credentials"/><p>{t("mail.int.p_smtp")}</p><dl class="mail-config"><dt>{t("mail.int.smtp_host")}</dt><dd>"smtp.mx.cloudflare.net"</dd><dt>{t("mail.int.port")}</dt><dd>{t("mail.int.port_value")}</dd><dt>{t("mail.int.username")}</dt><dd>"api_token"</dd><dt>{t("mail.int.password")}</dt><dd>{t("mail.int.password_value")}</dd><dt>{t("mail.int.rest")}</dt><dd>"POST /accounts/{account_id}/email/sending/send"</dd></dl><a class="btn btn--secondary" href="https://dash.cloudflare.com/profile/api-tokens" target="_blank" rel="noopener noreferrer">{t("mail.int.btn_token")}</a></div></section><MailCredentials app=app/><MailConnectionGuide/><section class="panel"><div class="panel__body"><span class="mail-kicker">{ts("mail.int.kicker_workers")}</span><h2>{t("mail.int.h2_workers")}</h2><crate::onboarding::HelpTrigger topic="mail.sending"/><p>{t("mail.int.p_workers")}</p><div class="mail-notice"><b>{t("mail.int.notice_title")}</b><p>{t("mail.int.notice_body")}</p></div><div class="mail-inline"><button type="button" class="btn btn--secondary" on:click=move |_|tab.set("routing".into())>{t("mail.int.btn_routing")}</button><a class="btn btn--secondary" href="https://developers.cloudflare.com/queues/event-subscriptions/manage-event-subscriptions/" target="_blank" rel="noopener noreferrer">{t("mail.int.btn_guide")}</a><a class="btn btn--secondary" href="https://developers.cloudflare.com/email-service/reference/event-subscriptions/" target="_blank" rel="noopener noreferrer">{t("mail.int.btn_schemas")}</a></div></div></section></Show>
                    <Show when=move ||tab.get()=="settings"><MailDiagnostics app=app zone=zone/><section class="panel"><div class="panel__body"><h2>{t("mail.settings.h2_dns")}</h2><p>{t("mail.settings.dns_mx")}</p><ul class="mail-list">{mx.clone().into_iter().map(|m|view!{<li>{field(&m,"content")}</li>}).collect_view()}</ul><p>{t("mail.settings.dns_note")}</p><Show when=move ||plus.is_some()><p>{tx!("mail.settings.plus_status", status = if plus==Some(true){ts("mail.settings.plus_on")}else{ts("mail.settings.plus_off")})}</p><button class="btn btn--secondary" on:click=move |_|action(if plus==Some(true){"plus_off"}else{"plus_on"})>{t("mail.settings.btn_plus")}</button></Show></div></section><MailSuppressions app=app zone=zone domains=sending_settings.clone()/><MailLimits/></Show>
                </div>}.into_any()
            }})}
        </Suspense>
    }
}

#[component]
fn MailComposer(app: Ap, zone: RwSignal<String>, domains: Vec<Value>) -> impl IntoView {
    let guidance = crate::onboarding::Tracker::new(app);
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
            outcome.set(ts("mail.toast.compose_confirm"));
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
            match guidance
                .capture_action_for(&c.account)
                .observe("mail.accepted", mail_send(c, input), |value| {
                    crate::onboarding::confirmed(
                        value["message_id"].as_str().is_some()
                            || value["queued"].as_array().is_some_and(|v| !v.is_empty())
                            || value["delivered"].as_array().is_some_and(|v| !v.is_empty()),
                    )
                })
                .await
            {
                Ok(v) => {
                    outcome.set(tx!(
                        "mail.compose.result",
                        message_id = field(&v, "message_id"),
                        n_delivered = v["delivered"].as_array().map_or(0, Vec::len),
                        delivered = field(&v, "delivered"),
                        n_queued = v["queued"].as_array().map_or(0, Vec::len),
                        queued = field(&v, "queued"),
                        n_bounced = v["permanent_bounces"].as_array().map_or(0, Vec::len),
                        bounced = field(&v, "permanent_bounces"),
                        n_suppressed = v["suppressed_recipients"].as_array().map_or(0, Vec::len),
                        suppressed = field(&v, "suppressed_recipients"),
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
    view! {<section data-tour="mail.composer" class="panel"><div class="panel__body"><span class="mail-kicker">{ts("mail.compose.kicker")}</span><h2>{t("mail.compose.h2")}</h2><crate::onboarding::HelpTrigger topic="mail.sending"/><p>{t("mail.compose.p")}</p>
        <form on:submit=submit class="mail-compose">
            <label for="mail-from-local">{t("mail.compose.label_from")}</label><div class="mail-sender"><input id="mail-from-local" class="input" required maxlength="64" prop:value=move ||from_local.get() on:input=move |event|from_local.set(event_target_value(&event)) placeholder="notifications"/><span>"@"</span><select id="mail-from-domain" class="select" required prop:value=move ||from_domain.get() on:change=move |event|from_domain.set(event_target_value(&event))><option value="">{ts("mail.compose.domain_ph")}</option>{domain_options.into_iter().map(|domain|{let d=domain.clone();view!{<option value=domain>{d}</option>}}).collect_view()}</select></div>
            <small>{tx!("mail.compose.enabled_domains", domains = enabled_domains.join(", "))}</small>
            <label for="mail-to">{t("mail.compose.label_to")}</label><input id="mail-to" class="input" required prop:value=move ||to.get() on:input=move |e|to.set(event_target_value(&e)) placeholder="recipient@example.com"/><small>{t("mail.compose.to_hint")}</small>
            <button type="button" class="btn btn--ghost mail-advanced" aria-expanded=move ||advanced.get() on:click=move |_|advanced.set(!advanced.get_untracked())>{move ||if advanced.get(){ts("mail.compose.hide_advanced")}else{ts("mail.compose.show_advanced")}}</button>
            <Show when=move ||advanced.get()><div class="mail-compose__advanced"><label for="mail-cc">{t("mail.compose.label_cc")}</label><input id="mail-cc" class="input" prop:value=move ||cc.get() on:input=move |e|cc.set(event_target_value(&e))/><label for="mail-bcc">{t("mail.compose.label_bcc")}</label><input id="mail-bcc" class="input" prop:value=move ||bcc.get() on:input=move |e|bcc.set(event_target_value(&e))/><label for="mail-reply">{t("mail.compose.label_reply_to")}</label><input id="mail-reply" class="input" type="email" prop:value=move ||reply_to.get() on:input=move |e|reply_to.set(event_target_value(&e))/></div></Show>
            <label for="mail-subject">{t("mail.compose.label_subject")}</label><input id="mail-subject" class="input" required maxlength="998" prop:value=move ||subject.get() on:input=move |e|subject.set(event_target_value(&e))/>
            <label for="mail-body">{t("mail.compose.label_text")}</label><textarea id="mail-body" class="input" rows="8" prop:value=move ||text.get() on:input=move |e|text.set(event_target_value(&e))></textarea>
            <label for="mail-html">{t("mail.compose.label_html")}</label><textarea id="mail-html" class="input mail-code" rows="6" prop:value=move ||html.get() on:input=move |e|html.set(event_target_value(&e))></textarea><small>{t("mail.compose.html_hint")}</small>
            <Show when=move ||!html.get().is_empty()><details><summary>{ts("mail.compose.html_preview")}</summary><pre class="mail-html-source">{move ||html.get()}</pre></details></Show>
            <label for="mail-attachments">{t("mail.compose.label_attachments")}</label><input id="mail-attachments" class="input" type="file" multiple on:change=move |event|load_mail_files(event,attachments,outcome)/><small>{t("mail.compose.attachments_hint")}</small>
            <Show when=move ||!attachments.get().is_empty()><ul class="mail-list">{move ||attachments.get().into_iter().enumerate().map(|(index,item)|{let size=item.content.len()*3/4;let ct=if item.content_type.is_empty(){"application/octet-stream".to_string()}else{item.content_type.clone()};view!{<li><span><b>{item.filename}</b><small>{tx!("mail.compose.attach_detail", content_type = ct, size = size.div_ceil(1024))}</small></span><button type="button" class="btn btn--ghost btn--sm" on:click=move |_|attachments.update(|items|{if index<items.len(){items.remove(index);}})>{ts("mail.compose.btn_remove")}</button></li>}}).collect_view()}</ul></Show>
            <label class="check"><input type="checkbox" prop:checked=move ||confirmed.get() on:change=move |e|confirmed.set(event_target_checked(&e))/>{t("mail.compose.check_confirm")}</label>
            <button data-tour="mail.send" class="btn btn--primary" disabled=move ||busy.get() || !confirmed.get()>{move ||if busy.get(){ts("mail.compose.btn_sending")}else{ts("mail.compose.btn_send")}}</button>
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
        move |(c, z)| async move {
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
                    message.set(ts("mail.catchall.saved"));
                    rule.refetch();
                }
                Err(e) => message.set(e.text()),
            }
            busy.set(false);
        });
    };
    view! {<section class="panel"><div class="panel__body"><span class="mail-kicker">{ts("mail.catchall.kicker")}</span><h2>{t("mail.catchall.h2")}</h2><crate::onboarding::HelpTrigger topic="mail.catchall"/><p>{t("mail.catchall.p")}</p>
        <Suspense fallback=||view!{<SkeletonRows n=2/>}>{move ||rule.get().map(|r|match r {Ok(v)=>view!{<p>{tx!("mail.catchall.cf_status", status = if v["enabled"]==true{ts("mail.catchall.status_active")}else{ts("mail.catchall.status_disabled")})}</p>}.into_any(),Err(e)=>view!{<p role="alert">{e.text()}</p>}.into_any()})}</Suspense>
        <form on:submit=save class="mail-compose">
            <label><input type="checkbox" prop:checked=move ||enabled.get() on:change=move |e|enabled.set(event_target_checked(&e))/>{t("mail.catchall.check_enable")}</label>
            <label for="mail-catch-action">{t("mail.catchall.label_action")}</label><select id="mail-catch-action" class="select" prop:value=move ||action_type.get() on:change=move |e|{action_type.set(event_target_value(&e));target.set(String::new());}><option value="forward">{ts("mail.catchall.action_forward")}</option><option value="worker">{ts("mail.catchall.action_worker")}</option><option value="drop">{ts("mail.catchall.action_drop")}</option></select>
            <Show when=move ||action_type.get()=="forward"><label for="mail-catch-target">{t("mail.catchall.label_dest")}</label><select id="mail-catch-target" class="select" required prop:value=move ||target.get() on:change=move |e|target.set(event_target_value(&e))><option value="">{ts("mail.catchall.dest_ph")}</option>{move ||dests.get().and_then(|result|result.ok()).unwrap_or_default().into_iter().filter(|item|item["verified"].as_str().is_some()).map(|item|{let address=field(&item,"email");let a=address.clone();view!{<option value=a>{address}</option>}}).collect_view()}</select></Show>
            <Show when=move ||action_type.get()=="worker"><label for="mail-catch-worker">{t("mail.catchall.label_worker")}</label><select id="mail-catch-worker" class="select" required prop:value=move ||target.get() on:change=move |e|target.set(event_target_value(&e))><option value="">{ts("mail.catchall.worker_ph")}</option>{move ||workers.get().and_then(|r|r.ok()).unwrap_or_default().into_iter().filter_map(|w|w["id"].as_str().map(str::to_string)).map(|name|{let n=name.clone();view!{<option value=n>{name}</option>}}).collect_view()}</select><small>{t("mail.catchall.worker_hint")}</small></Show>
            <button class="btn btn--secondary" disabled=move ||busy.get()>{t("mail.catchall.btn_save")}</button>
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
                    message.set(ts("mail.toast.suppression_added"));
                    address.set(String::new());
                    note.set(String::new());
                }
                Err(e) => message.set(e.text()),
            }
            busy.set(false);
        });
    };
    view! {<section class="panel"><div class="panel__body"><span class="mail-kicker">{ts("mail.suppress.kicker")}</span><h2>{t("mail.suppress.h2")}</h2><crate::onboarding::HelpTrigger topic="mail.activity"/><p>{t("mail.suppress.p")}</p>
        <div class="mail-inline"><label for="mail-suppress-filter">{t("mail.suppress.label_filter")}</label><input id="mail-suppress-filter" class="input" prop:value=move ||filter_email.get() on:input=move |event|filter_email.set(event_target_value(&event))/><label for="mail-suppress-filter-scope">{t("mail.suppress.label_scope")}</label><select id="mail-suppress-filter-scope" class="select" prop:value=move ||filter_scope.get() on:change=move |event|filter_scope.set(event_target_value(&event))><option value="">{ts("mail.suppress.scope_all")}</option><option value="account">{ts("mail.suppress.scope_account")}</option><option value="sending_domain">{ts("mail.suppress.scope_domain")}</option></select></div>
        <Suspense fallback=||view!{<SkeletonRows n=3/>}>{move ||rows.get().map(|r|match r{Ok(items)=>{let query=filter_email.get().to_ascii_lowercase();let scope_query=filter_scope.get();view!{<ul class="mail-list">{items.into_iter().filter(|item|{let text=format!("{} {}",field(item,"email"),field(item,"reason")).to_ascii_lowercase();let scope=item["scope"]["type"].as_str().unwrap_or("");(query.is_empty()||text.contains(&query))&&(scope_query.is_empty()||scope==scope_query.as_str())}).map(|item|{let id=field(&item,"id");let removable=item["read_only"]==false && id!="—";let note=field(&item,"note");let expiry=field(&item,"expires_at");let scope=match item["scope"]["type"].as_str(){Some("sending_domain")=>tx!("mail.suppress.scope_domain_display", value = field(&item["scope"],"value")),Some("account")=>ts("mail.suppress.scope_account_display"),_=>ts("mail.suppress.scope_unknown_display")};view!{<li><span><b>{field(&item,"email")}</b><small>{tx!("mail.suppress.item_detail", scope = scope, reason = field(&item,"reason"), expires = expiry.clone())}</small></span><small>{if item["read_only"]==true{ts("mail.suppress.readonly")}else if item["read_only"]==false{ts("mail.suppress.customer")}else{ts("mail.suppress.unknown")}}</small><Show when=move ||removable><MailSuppressionAction app=app rows=rows id=id.clone() note=note.clone() expires_at=expiry.clone()/></Show></li>}}).collect_view()}</ul>}.into_any()},Err(e)=>view!{<p role="alert">{e.text()}</p>}.into_any()})}</Suspense>
        <form class="mail-compose" on:submit=add><label for="mail-suppress-address">{t("mail.suppress.label_recipient")}</label><input id="mail-suppress-address" class="input" type="email" required prop:value=move ||address.get() on:input=move |e|address.set(event_target_value(&e))/><label for="mail-suppress-scope">{t("mail.suppress.label_scope_add")}</label><select id="mail-suppress-scope" class="select" prop:value=move ||scope_type.get() on:change=move |e|scope_type.set(event_target_value(&e))><option value="account">{ts("mail.suppress.scope_account_add")}</option><option value="sending_domain">{ts("mail.suppress.scope_domain_add")}</option></select><Show when=move ||scope_type.get()=="sending_domain"><label for="mail-suppress-domain">{t("mail.suppress.label_exact_domain")}</label><select id="mail-suppress-domain" class="select" required prop:value=move ||scope_value.get() on:change=move |e|scope_value.set(event_target_value(&e))><option value="">{ts("mail.suppress.domain_ph")}</option>{domains.clone().into_iter().map(|domain|{let name=field(&domain,"name");let n=name.clone();view!{<option value=n>{name}</option>}}).collect_view()}</select></Show><label for="mail-suppress-expiry">{t("mail.suppress.label_expiry")}</label><input id="mail-suppress-expiry" class="input" placeholder="2027-01-01T00:00:00Z" prop:value=move ||expires_at.get() on:input=move |e|expires_at.set(event_target_value(&e))/><label for="mail-suppress-note">{t("mail.suppress.label_note")}</label><input id="mail-suppress-note" class="input" maxlength="1000" prop:value=move ||note.get() on:input=move |e|note.set(event_target_value(&e))/><button class="btn btn--secondary" disabled=move ||busy.get()>{t("mail.suppress.btn_add")}</button></form>
        <Show when=move ||!message.get().is_empty()><p role="status">{move ||message.get()}</p></Show>
    </div></section>}
}

#[component]
fn MailDiagnostics(app: Ap, zone: RwSignal<String>) -> impl IntoView {
    let requested = RwSignal::new(false);
    let report = Resource::new(
        move || (app.ctx(), zone.get(), requested.get()),
        move |(c, z, enabled)| async move {
            if !enabled || z.is_empty() {
                Ok(Value::Null)
            } else {
                mail_diagnose(c, z).await
            }
        },
    );
    view! {<section class="panel"><div class="panel__body"><span class="mail-kicker">{ts("mail.diag.kicker")}</span><h2>{t("mail.diag.h2")}</h2><p>{t("mail.diag.p")}</p><button type="button" class="btn btn--secondary" on:click=move |_|{requested.set(true);report.refetch();}>{t("mail.diag.btn_run")}</button><Show when=move ||requested.get()><Suspense fallback=||view!{<SkeletonRows n=4/>}>{move ||report.get().map(|result|match result{Err(error)=>view!{<p role="alert">{error.text()}</p>}.into_any(),Ok(value)=>view!{<p class="muted">{tx!("mail.diag.checked", checked_at = field(&value,"checked_at"))}</p><ul class="mail-list">{value["checks"].as_array().cloned().unwrap_or_default().into_iter().map(|check|view!{<li><span><b>{field(&check,"label")}</b><small>{field(&check,"detail")}</small></span><span><small class=format!("mail-status mail-status--{}",field(&check,"status"))>{field(&check,"status")}</small><small>{field(&check,"cta")}</small></span></li>}).collect_view()}</ul>}.into_any()})}</Suspense></Show></div></section>}
}

#[component]
fn MailLimits() -> impl IntoView {
    view! {<section class="panel"><div class="panel__body"><span class="mail-kicker">{ts("mail.limits.kicker")}</span><h2>{t("mail.limits.h2")}</h2><p>{t("mail.limits.p")}</p><dl class="mail-config"><dt>{t("mail.limits.recipients_label")}</dt><dd>{t("mail.limits.recipients")}</dd><dt>{t("mail.limits.size_label")}</dt><dd>{t("mail.limits.size")}</dd><dt>{t("mail.limits.subject_label")}</dt><dd>{t("mail.limits.subject")}</dd><dt>{t("mail.limits.headers_label")}</dt><dd>{t("mail.limits.headers")}</dd><dt>{t("mail.limits.routing_label")}</dt><dd>{t("mail.limits.routing")}</dd><dt>{t("mail.limits.domains_label")}</dt><dd>{t("mail.limits.domains")}</dd><dt>{t("mail.limits.free_label")}</dt><dd>{t("mail.limits.free")}</dd><dt>{t("mail.limits.paid_label")}</dt><dd>{t("mail.limits.paid")}</dd><dt>{t("mail.limits.daily_label")}</dt><dd>{t("mail.limits.daily")}</dd></dl><p class="muted">{t("mail.limits.note")}</p><div class="mail-inline"><a class="btn btn--secondary" href="https://developers.cloudflare.com/email-service/platform/limits/" target="_blank" rel="noopener noreferrer">{t("mail.limits.btn_limits")}</a><a class="btn btn--secondary" href="https://developers.cloudflare.com/email-service/platform/pricing/" target="_blank" rel="noopener noreferrer">{t("mail.limits.btn_pricing")}</a></div></div></section>}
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
    view! {<section class="panel"><div class="panel__body"><span class="mail-kicker">{ts("mail.guide.kicker")}</span><h2>{t("mail.guide.h2")}</h2><p>{t("mail.guide.p")}</p><h3>{t("mail.guide.h3_smtp")}</h3><CopyBox text=env/><h3>{t("mail.guide.h3_rest")}</h3><CopyBox text=curl/><div class="mail-inline"><label for="mail-code-language">{t("mail.guide.label_lang")}</label><select id="mail-code-language" class="select" prop:value=move ||language.get() on:change=move |event|language.set(event_target_value(&event))><option value="node">{ts("mail.guide.lang_node")}</option><option value="python">{ts("mail.guide.lang_python")}</option><option value="rust">{ts("mail.guide.lang_rust")}</option><option value="php">{ts("mail.guide.lang_php")}</option></select></div><CopyBox text=code/><details class="mail-integration-presets"><summary>{t("mail.guide.presets_summary")}</summary><dl class="mail-config"><dt>{t("mail.guide.preset_n8n_label")}</dt><dd>{t("mail.guide.preset_n8n_value")}</dd><dt>{t("mail.guide.preset_authentik_label")}</dt><dd>{t("mail.guide.preset_authentik_value")}</dd><dt>{t("mail.guide.preset_grafana_label")}</dt><dd>{t("mail.guide.preset_grafana_value")}</dd></dl><p class="muted">{t("mail.guide.presets_note")}</p></details><h3>{t("mail.guide.h3_worker")}</h3><CopyBox text=worker/><p class="muted">{t("mail.guide.worker_note")}</p></div></section>}
}

#[component]
fn MailCredentials(app: Ap) -> impl IntoView {
    let token_scope = app.with_value(|ctx| ctx.optional_scopes_granted || ctx.dev_fixture);
    let tokens = Resource::new(
        move || (app.ctx(), token_scope),
        move |(c, enabled)| async move {
            if enabled {
                mail_token_inventory(c).await
            } else {
                Ok(MailTokenInventoryState {
                    available: false,
                    reason: None,
                    items: vec![],
                })
            }
        },
    );
    let can_provision = move || {
        tokens
            .get()
            .is_some_and(|result| result.is_ok_and(|inventory| inventory.available))
    };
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
        if busy.get_untracked()
            || !tokens
                .get_untracked()
                .is_some_and(|result| result.is_ok_and(|inventory| inventory.available))
        {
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
                    message.set(ts("mail.toast.token_revoked"));
                    pending_revoke.set(String::new());
                }
                Err(e) => message.set(e.text()),
            }
            busy.set(false);
        });
    };
    view! {<section data-tour="mail.integrations" class="panel"><div class="panel__body"><span class="mail-kicker">{ts("mail.creds.kicker")}</span><h2>{t("mail.creds.h2")}</h2><crate::onboarding::HelpTrigger topic="mail.credentials"/><p>{t("mail.creds.p")}</p>
        <Show when=move ||!token_scope><div class="mail-notice"><b>{t("mail.creds.notice_title")}</b><p>{t("mail.creds.notice_body")}</p><a class="btn btn--secondary" href="/auth/login?access=mail" rel="external">{t("mail.creds.btn_reconnect")}</a></div></Show>
        <Show when=move ||token_scope>
        <Suspense fallback=||view!{<SkeletonRows n=2/>}>
        <Show when=can_provision>
        <form class="mail-compose" on:submit=create><label for="mail-token-name">{t("mail.creds.label_name")}</label><input id="mail-token-name" class="input" required maxlength="80" prop:value=move ||name.get() on:input=move |e|name.set(event_target_value(&e))/><label for="mail-token-days">{t("mail.creds.label_expires")}</label><select id="mail-token-days" class="select" prop:value=move ||days.get().to_string() on:change=move |e|days.set(event_target_value(&e).parse().unwrap_or(30))><option value="1">{ts("mail.creds.expire_1d")}</option><option value="7">{ts("mail.creds.expire_7d")}</option><option value="30" selected>{ts("mail.creds.expire_30d")}</option><option value="90">{ts("mail.creds.expire_90d")}</option><option value="365">{ts("mail.creds.expire_1y")}</option></select><label class="check"><input type="checkbox" prop:checked=move ||consent.get() on:change=move |e|consent.set(event_target_checked(&e))/>{t("mail.creds.check_consent")}</label><button data-tour="mail.credential.create" class="btn btn--primary" disabled=move ||busy.get() || !consent.get()>{t("mail.creds.btn_create")}</button></form>
        </Show>
        <Show when=move ||secret.get().is_some()><div class="mail-secret" role="region" aria-label=ts("mail.creds.region_aria")><h3>{t("mail.creds.secret_h3")}</h3><p>{t("mail.creds.secret_p")}</p><input class="input" aria-label=ts("mail.creds.secret_aria") readonly type=move ||if reveal.get(){"text"}else{"password"} prop:value=move ||secret.get().map(|s|s.value).unwrap_or_default()/><div class="mail-inline"><button type="button" class="btn btn--secondary" on:click=move |_|reveal.set(!reveal.get_untracked())>{move ||if reveal.get(){ts("mail.creds.btn_hide")}else{ts("mail.creds.btn_reveal")}}</button><button type="button" class="btn btn--secondary" on:click=move |_|{if let Some(s)=secret.get_untracked(){crate::util::copy_text(s.value);}}>{t("mail.creds.btn_copy")}</button><button type="button" class="btn btn--secondary" on:click=move |_|{secret.set(None);reveal.set(false);}>{t("mail.creds.btn_close")}</button></div></div></Show>
        {move ||tokens.get().map(|r|match r{Ok(inventory) if !inventory.available=>view!{<div class="mail-notice" role="status" data-mail-token-state="unavailable"><b>{t("mail.creds.unavailable_title")}</b><p>{t("mail.creds.unavailable_body")}</p>{inventory.reason.map(|reason|view!{<details><summary>{t("mail.creds.unavailable_details")}</summary><p>{reason}</p></details>})}<div class="mail-inline"><a class="btn btn--secondary" href="https://dash.cloudflare.com/profile/api-tokens" target="_blank" rel="noopener noreferrer">{t("mail.creds.btn_manage")}</a><button type="button" class="btn btn--ghost" on:click=move |_|tokens.refetch()>{t("common.refresh")}</button></div></div>}.into_any(),Ok(inventory)=>view!{<ul class="mail-list">{inventory.items.into_iter().map(|item|{let id=field(&item,"id");let token_managed=item["managed"]==true;let id_check=StoredValue::new(id.clone());let id_other=StoredValue::new(id.clone());let id_set=StoredValue::new(id.clone());let revoke_id=StoredValue::new(id.clone());let do_revoke=StoredValue::new(move |_:leptos::ev::MouseEvent|{if busy.get_untracked(){return;}busy.set(true);message.set(String::new());let c=app.ctx();let token_id=revoke_id.get_value();leptos::task::spawn_local(async move{match mail_revoke_token(c,token_id).await{Ok(())=>{tokens.refetch();message.set(ts("mail.toast.token_revoked"));pending_revoke.set(String::new());}Err(e)=>{message.set(e.text());}}busy.set(false);});});view!{<li><span><b>{field(&item,"name")}</b><small>{tx!("mail.creds.token_summary", status = field(&item,"status"), expires = field(&item,"expires_on"))}</small></span><Show when=move ||token_managed && pending_revoke.get()==id_check.get_value()><button class="btn btn--danger btn--sm" on:click=move |e| do_revoke.with_value(|f| f(e))>{ts("mail.creds.btn_confirm_revoke")}</button></Show><Show when=move ||token_managed && pending_revoke.get()!=id_other.get_value()><button class="btn btn--ghost btn--sm" on:click=move |_|pending_revoke.set(id_set.get_value())>{ts("mail.creds.btn_revoke")}</button></Show></li>}}).collect_view()}</ul>}.into_any(),Err(e)=>view!{<p role="alert">{e.text()}<a href="https://dash.cloudflare.com/profile/api-tokens" target="_blank" rel="noopener noreferrer">{t("mail.creds.btn_manage")}</a></p>}.into_any()})}</Suspense>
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
                    message.set(ts("mail.prefs.saved"));
                    state.refetch();
                    confirmed.set(false);
                }
                Err(error) => message.set(error.text()),
            }
            busy.set(false);
        });
    };
    view! {<section class="panel"><div class="panel__body"><span class="mail-kicker">{ts("mail.prefs.kicker")}</span><h2>{t("mail.prefs.h2")}</h2><p>{t("mail.prefs.p")}</p><form class="mail-compose" on:submit=save><label for="mail-pref-domain">{t("mail.prefs.label_domain")}</label><select id="mail-pref-domain" class="select" required prop:value=move ||selected.get() on:change=select><option value="">{ts("mail.prefs.domain_ph")}</option>{domains.into_iter().filter_map(|domain|{let tag=domain["tag"].as_str()?.to_string();let name=field(&domain,"name");Some(view!{<option value=tag>{name}</option>})}).collect_view()}</select><label class="check"><input type="checkbox" prop:checked=move ||preview.get() on:change=move |e|preview.set(event_target_checked(&e))/>{t("mail.prefs.check_preview")}</label><small>{t("mail.prefs.preview_hint")}</small><label class="check"><input type="checkbox" prop:checked=move ||drop_suppressed.get() on:change=move |e|drop_suppressed.set(event_target_checked(&e))/>{t("mail.prefs.check_drop")}</label><small>{t("mail.prefs.drop_hint")}</small><label class="check"><input type="checkbox" prop:checked=move ||confirmed.get() on:change=move |e|confirmed.set(event_target_checked(&e))/>{t("mail.prefs.check_confirm")}</label><button class="btn btn--secondary" disabled=move ||busy.get() || selected.get().is_empty() || !confirmed.get()>{t("mail.prefs.btn_save")}</button></form><Show when=move ||!message.get().is_empty()><p role="status">{move ||message.get()}</p></Show></div></section>}
}

#[component]
fn MailSendingDns(app: Ap, zone: RwSignal<String>, domains: Vec<Value>) -> impl IntoView {
    let selected = RwSignal::new(String::new());
    let records = Resource::new(
        move || (app.ctx(), zone.get(), selected.get()),
        move |(c, z, tag)| async move {
            if z.is_empty() || tag.is_empty() {
                Ok(Value::Null)
            } else {
                mail_sending_dns(c, z, tag).await
            }
        },
    );
    view! {<section data-tour="mail.sending-dns" class="panel"><div class="panel__body"><span class="mail-kicker">{ts("mail.dns.kicker")}</span><h2>{t("mail.dns.h2")}</h2><crate::onboarding::HelpTrigger topic="mail.dns"/><p>{t("mail.dns.p")}</p>
        <label for="mail-dns-domain">{t("mail.dns.label_domain")}</label><select id="mail-dns-domain" class="select" prop:value=move ||selected.get() on:change=move |e|selected.set(event_target_value(&e))><option value="">{ts("mail.dns.domain_ph")}</option>{domains.into_iter().filter_map(|d|{let tag=d["tag"].as_str()?.to_string();let name=field(&d,"name");Some(view!{<option value=tag>{name}</option>})}).collect_view()}</select>
        <button type="button" class="btn btn--ghost" on:click=move |_|records.refetch()>{t("mail.dns.btn_refresh")}</button>
        <Suspense fallback=||view!{<SkeletonRows n=3/>}>{move ||records.get().map(|result|match result{
            Err(error)=>view!{<p role="alert">{error.text()}</p>}.into_any(),
            Ok(value)=>view!{<ul class="mail-list">{value.as_array().cloned().unwrap_or_default().into_iter().map(|check|{
                let observed=check["actual"].as_array().cloned().unwrap_or_default().into_iter().map(|record|field(&record,"content")).collect::<Vec<_>>().join(", ");
                let observed_check=observed.clone();
                let reason=field(&check,"reason");
                let reason_check=reason.clone();
                let status_text = match check["expected"]["priority"].as_u64() {
                    Some(priority) => tx!("mail.dns.status_with_priority", status = field(&check,"status"), priority = priority),
                    None => field(&check,"status"),
                };
                view!{<li><span><b>{format!("{} {}",field(&check["expected"],"type"),field(&check["expected"],"name"))}</b><small>{tx!("mail.dns.expected", expected = field(&check["expected"],"content"))}</small><Show when=move ||!observed_check.is_empty()><small>{tx!("mail.dns.observed", observed = observed)}</small></Show><Show when=move ||reason_check!="—"><small>{reason.clone()}</small></Show></span><small>{status_text}</small></li>}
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
    view! {<span class="mail-row-actions"><button class="btn btn--ghost btn--sm" disabled=move ||busy.get() on:click=toggle>{if enabled{ts("mail.rule.btn_disable")}else{ts("mail.rule.btn_enable")}}</button><button type="button" class="btn btn--ghost btn--sm" on:click=move |_|editing.set(!editing.get_untracked())>{ts("mail.rule.btn_edit")}</button><Show when=move ||!pending.get()><button class="btn btn--ghost btn--sm" on:click=move |_|pending.set(true)>{ts("mail.rule.btn_delete")}</button></Show><Show when=move ||pending.get()><button class="btn btn--danger btn--sm" disabled=move ||busy.get() on:click=move |e| remove.with_value(|f| f(e))>{ts("mail.rule.btn_confirm_delete")}</button><button class="btn btn--ghost btn--sm" on:click=move |_|pending.set(false)>{ts("mail.rule.btn_cancel")}</button></Show><Show when=move ||editing.get()><form class="mail-rule-edit" on:submit=move |e| save.with_value(|f| f(e))><select class="select" aria-label=ts("mail.rule.aria_action") prop:value=move ||edit_action.get() on:change=move |e|{edit_action.set(event_target_value(&e));edit_target.set(String::new());}><option value="forward">{ts("mail.rule.action_forward")}</option><option value="worker">{ts("mail.rule.action_worker")}</option><option value="drop">{ts("mail.rule.action_drop")}</option></select><Show when=move ||edit_action.get()=="forward"><select class="select" required aria-label=ts("mail.rule.aria_forward") prop:value=move ||edit_target.get() on:change=move |e|edit_target.set(event_target_value(&e))><option value="">{ts("mail.rule.dest_ph")}</option>{move ||dests.get().and_then(|result|result.ok()).unwrap_or_default().into_iter().filter(|item|item["verified"].as_str().is_some()).map(|item|{let value=field(&item,"email");let v=value.clone();view!{<option value=v>{value}</option>}}).collect_view()}</select></Show><Show when=move ||edit_action.get()=="worker"><select class="select" required aria-label=ts("mail.rule.aria_worker") prop:value=move ||edit_target.get() on:change=move |e|edit_target.set(event_target_value(&e))><option value="">{ts("mail.rule.worker_ph")}</option>{move ||workers.get().and_then(|result|result.ok()).unwrap_or_default().into_iter().filter_map(|item|item["id"].as_str().map(str::to_string)).map(|value|{let v=value.clone();view!{<option value=v>{value}</option>}}).collect_view()}</select></Show><button class="btn btn--secondary btn--sm" disabled=move ||busy.get()>{ts("mail.rule.btn_save")}</button></form></Show><Show when=move ||!error.get().is_empty()><small role="alert">{move ||error.get()}</small></Show></span>}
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
                    app.ok(&ts("mail.toast.dest_removed"));
                    dests.refetch();
                }
                Err(error) => message.set(error.text()),
            }
            busy.set(false);
        });
    };
    let remove = StoredValue::new(remove);
    view! {<span class="mail-row-actions"><Show when=move ||!confirm.get()><button type="button" class="btn btn--ghost btn--sm" on:click=move |_|confirm.set(true)>{ts("mail.dest.btn_remove")}</button></Show><Show when=move ||confirm.get()><small>{tx!("mail.dest.confirm_msg", address = address_copy)}</small><button type="button" class="btn btn--danger btn--sm" disabled=move ||busy.get() on:click=move |e| remove.with_value(|f| f(e))>{ts("mail.dest.btn_confirm")}</button><button type="button" class="btn btn--ghost btn--sm" on:click=move |_|confirm.set(false)>{ts("mail.dest.btn_cancel")}</button></Show><Show when=move ||!message.get().is_empty()><small role="alert">{move ||message.get()}</small></Show></span>}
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
                    app.ok(&ts("mail.toast.routing_disabled"));
                    confirm.set(false);
                    state.refetch();
                }
                Err(error) => message.set(error.text()),
            }
            busy.set(false);
        });
    };
    view! {<div data-tour="mail.routing-dns" class="mail-danger"><Show when=move ||!confirm.get()><button type="button" class="btn btn--ghost" on:click=move |_|confirm.set(true)>{t("mail.routing.btn_disable")}</button></Show><Show when=move ||confirm.get()><p>{t("mail.routing.disable_body")}</p><button type="button" class="btn btn--danger" disabled=move ||busy.get() on:click=remove>{t("mail.routing.btn_confirm_disable")}</button><button type="button" class="btn btn--ghost" on:click=move |_|confirm.set(false)>{t("mail.routing.btn_cancel")}</button></Show><Show when=move ||!message.get().is_empty()><small role="alert">{move ||message.get()}</small></Show></div>}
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
                    app.ok(&ts("mail.toast.sending_removed"));
                    state.refetch();
                }
                Err(error) => message.set(error.text()),
            }
            busy.set(false);
        });
    };
    let remove = StoredValue::new(remove);
    view! {<span class="mail-row-actions"><Show when=move ||!confirm.get()><button type="button" class="btn btn--ghost btn--sm" on:click=move |_|confirm.set(true)>{ts("mail.sending.btn_remove")}</button></Show><Show when=move ||confirm.get()><button type="button" class="btn btn--danger btn--sm" disabled=move ||busy.get() on:click=move |e| remove.with_value(|f| f(e))>{ts("mail.sending.btn_confirm_remove")}</button><button type="button" class="btn btn--ghost btn--sm" on:click=move |_|confirm.set(false)>{ts("mail.sending.btn_cancel")}</button></Show><Show when=move ||!message.get().is_empty()><small role="alert">{move ||message.get()}</small></Show></span>}
}

#[component]
fn MailActivity(app: Ap, zone: RwSignal<String>) -> impl IntoView {
    let kind = RwSignal::new(String::from("sending"));
    let days = RwSignal::new(1u8);
    let status_filter = RwSignal::new(String::new());
    let verified_only = RwSignal::new(false);
    let rows = Resource::new(
        move || (app.ctx(), zone.get(), kind.get(), days.get()),
        move |(c, z, k, d)| async move {
            if z.is_empty() {
                Ok(vec![])
            } else {
                mail_activity(c, z, k, d).await
            }
        },
    );
    let metrics = Resource::new(
        move || (app.ctx(), zone.get(), kind.get(), days.get()),
        move |(c, z, k, d)| async move {
            if z.is_empty() {
                Ok(vec![])
            } else {
                mail_metrics(c, z, k, d).await
            }
        },
    );
    view! {<section class="panel"><div class="panel__body"><span class="mail-kicker">{ts("mail.activity.kicker")}</span><h2>{t("mail.activity.h2")}</h2><p>{t("mail.activity.p")}</p><div class="mail-inline"><label for="mail-activity-service">{t("mail.activity.label_service")}</label><select id="mail-activity-service" class="select" prop:value=move ||kind.get() on:change=move |e|kind.set(event_target_value(&e))><option value="sending">{ts("mail.activity.outgoing")}</option><option value="routing">{ts("mail.activity.incoming")}</option></select><label for="mail-activity-range">{t("mail.activity.label_range")}</label><select id="mail-activity-range" class="select" prop:value=move ||days.get().to_string() on:change=move |e|days.set(event_target_value(&e).parse().unwrap_or(1))><option value="1">{ts("mail.activity.range_1d")}</option><option value="7">{ts("mail.activity.range_7d")}</option><option value="30">{ts("mail.activity.range_30d")}</option></select><button type="button" class="btn btn--ghost" on:click=move |_|{rows.refetch();metrics.refetch();}>{t("mail.activity.btn_refresh")}</button></div>
        <div class="mail-inline"><label for="mail-activity-status">{t("mail.activity.label_status")}</label><select id="mail-activity-status" class="select" prop:value=move ||status_filter.get() on:change=move |event|status_filter.set(event_target_value(&event))><option value="">{ts("mail.activity.all_statuses")}</option><option value="delivered">{ts("mail.status.delivered")}</option><option value="sent_or_queued">{ts("mail.activity.sent_queued")}</option><option value="deliveryFailed">{ts("mail.status.delivery_failed")}</option><option value="rejected">{ts("mail.status.rejected")}</option><option value="failed">{ts("mail.status.failed")}</option><option value="forwarded">{ts("mail.status.forwarded")}</option><option value="handled">{ts("mail.status.handled")}</option><option value="dropped">{ts("mail.status.dropped")}</option><option value="error">{ts("mail.status.error")}</option></select><Show when=move ||kind.get()=="sending"><label class="check"><input type="checkbox" prop:checked=move ||verified_only.get() on:change=move |event|verified_only.set(event_target_checked(&event))/>{t("mail.activity.check_verified")}</label></Show></div>
        <Suspense fallback=||view!{<SkeletonRows n=2/>}>{move ||metrics.get().map(|result|match result{Err(error)=>view!{<div class="mail-notice"><b>{ts("mail.activity.metrics_unavail")}</b><p>{error.text()}</p></div>}.into_any(),Ok(groups)=>{let delivered=metric_count(&groups,&["delivered"]);let failed=metric_count(&groups,&["deliveryFailed","rejected","failed","error"]);let routed=metric_count(&groups,&["forwarded","handled","dropped"]);let denominator=delivered+failed;let rate=(denominator>0).then(||format!("{:.1}%",delivered as f64*100.0/denominator as f64)).unwrap_or_else(||"—".into());view!{<div class="mail-metrics"><article><span>{t("mail.activity.metric_latest")}</span><strong>{denominator+routed}</strong><small>{t("mail.activity.metric_latest_note")}</small></article><article><span>{move ||if kind.get()=="sending"{ts("mail.activity.metric_delivered")}else{ts("mail.activity.metric_routed")}}</span><strong>{move ||if kind.get()=="sending"{delivered}else{routed}}</strong><small>{t("mail.activity.metric_provider")}</small></article><article><span>{t("mail.activity.metric_rate")}</span><strong>{move ||if kind.get()=="sending"{rate.clone()}else{ts("mail.activity.metric_rate_na")}}</strong><small>{t("mail.activity.metric_rate_note")}</small></article></div>}.into_any()}})}</Suspense>
        <Suspense fallback=||view!{<SkeletonRows n=5/>}>{move ||rows.get().map(|result|match result{
            Err(error)=>view!{<p role="alert">{error.text()}</p>}.into_any(),
            Ok(items)=>{
                let status=status_filter.get();
                let verified=verified_only.get()&&kind.get()=="sending";
                let visible=items.into_iter().filter(|event|{
                    (status.is_empty()||if status=="sent_or_queued"{matches!(event["status"].as_str(),Some("sent"|"queued"))}else{event["status"].as_str()==Some(status.as_str())})&&(!verified||event["isVerifiedRecipient"]==1||event["isVerifiedRecipient"]==true)
                }).collect::<Vec<_>>();
                if visible.is_empty(){view!{<p>{t("mail.activity.empty")}</p>}.into_any()}else{view!{<ul class="mail-list">{visible.into_iter().map(|event|{let error=field(&event,"errorDetail");let error_check=error.clone();let rule=field(&event,"ruleMatched");let rule_check=rule.clone();view!{<li><span><b>{format!("{} · {}",activity_status(&event),field(&event,"subject"))}</b><small>{format!("{} → {}",field(&event,"from"),field(&event,"to"))}</small><small>{tx!("mail.activity.item_msg_session", message_id = field(&event,"messageId"), session_id = field(&event,"sessionId"))}</small><small>{format!("SPF {} · DKIM {} · DMARC {} · ARC {}",field(&event,"spf"),field(&event,"dkim"),field(&event,"dmarc"),field(&event,"arc"))}</small><Show when=move ||rule_check!="—"><small>{tx!("mail.activity.item_rule", rule = rule)}</small></Show></span><span><small>{field(&event,"datetime")}</small><small>{tx!("mail.activity.item_final", is_last = field(&event,"isLastEvent"), verified = field(&event,"isVerifiedRecipient"))}</small><Show when=move ||error_check!="—"><small>{error.clone()}</small></Show></span></li>}}).collect_view()}</ul>}.into_any()}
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
    view! {<span class="mail-row-actions"><button type="button" class="btn btn--ghost btn--sm" on:click=move |_|editing.set(!editing.get_untracked())>{ts("mail.suppress.btn_edit")}</button><Show when=move ||!pending.get()><button type="button" class="btn btn--ghost btn--sm" on:click=move |_|pending.set(true)>{ts("mail.suppress.btn_remove")}</button></Show><Show when=move ||pending.get()><small>{t("mail.suppress.pending_msg")}</small><button type="button" class="btn btn--danger btn--sm" disabled=move ||busy.get() on:click=move |e| remove.with_value(|f| f(e))>{ts("mail.suppress.btn_confirm_remove")}</button><button type="button" class="btn btn--ghost btn--sm" on:click=move |_|pending.set(false)>{ts("mail.suppress.btn_cancel")}</button></Show><Show when=move ||editing.get()><form class="mail-rule-edit" on:submit=move |e| save.with_value(|f| f(e))><input class="input" aria-label=ts("mail.suppress.aria_note") maxlength="1000" placeholder=ts("mail.suppress.note_ph") prop:value=move ||edit_note.get() on:input=move |event|edit_note.set(event_target_value(&event))/><input class="input" aria-label=ts("mail.suppress.aria_expiry") placeholder=ts("mail.suppress.expiry_ph") prop:value=move ||edit_expiry.get() on:input=move |event|edit_expiry.set(event_target_value(&event))/><button class="btn btn--secondary btn--sm" disabled=move ||busy.get()>{ts("mail.suppress.btn_save")}</button></form></Show><Show when=move ||!error.get().is_empty()><small role="alert">{move ||error.get()}</small></Show></span>}
}
