use crate::api::{
    list_tunnels, list_zones, remote_deploy, remote_devices, remote_edit_input, remote_preview,
    remote_remove, remote_remove_preview,
};
use crate::components::*;
use crate::i18n::{srv, t, ts};
use crate::model::*;
use crate::tx;
use crate::util::*;
use leptos::prelude::*;
use leptos_meta::Title;

fn method_label(code: &str) -> String {
    ts(match code {
        "rdp-browser" => "remote.method.rdp-browser",
        "rdp-native" => "remote.method.rdp-native",
        "ssh-browser" => "remote.method.ssh-browser",
        "ssh-native" => "remote.method.ssh-native",
        "vnc-browser" => "remote.method.vnc-browser",
        _ => "remote.method.vnc-native",
    })
}
fn method_help(code: &str) -> String {
    ts(match code {
        "rdp-browser" => "remote.method_help.rdp-browser",
        "rdp-native" => "remote.method_help.rdp-native",
        "ssh-browser" => "remote.method_help.ssh-browser",
        "ssh-native" => "remote.method_help.ssh-native",
        "vnc-browser" => "remote.method_help.vnc-browser",
        _ => "remote.method_help.vnc-native",
    })
}
fn os_label(os: RemoteOs) -> String {
    ts(match os {
        RemoteOs::Windows => "remote.os.windows",
        RemoteOs::Linux => "remote.os.linux",
        RemoteOs::Macos => "remote.os.macos",
        RemoteOs::Unknown => "remote.os.unknown",
    })
}
fn state_key(s: RemoteConfigState) -> &'static str {
    match s {
        RemoteConfigState::Ready => "remote.state.ready",
        RemoteConfigState::WaitingConnector => "remote.state.waiting",
        RemoteConfigState::Partial => "remote.state.partial",
        RemoteConfigState::Conflict => "remote.state.conflict",
        RemoteConfigState::Unknown => "remote.state.unknown",
    }
}
fn state_tone(s: RemoteConfigState) -> &'static str {
    match s {
        RemoteConfigState::Ready => "ok",
        RemoteConfigState::WaitingConnector | RemoteConfigState::Partial => "warn",
        RemoteConfigState::Conflict => "bad",
        RemoteConfigState::Unknown => "plain",
    }
}

#[component]
pub fn RemoteAccessPage() -> impl IntoView {
    let app = use_ap();
    let guidance = crate::onboarding::Tracker::new(app);
    let refresh = RwSignal::new(0u32);
    let screen = RwSignal::new("list".to_string());
    let devices = Resource::new(
        move || (app.account().get(), refresh.get()),
        move |_| {
            let c = app.ctx();
            async move { remote_devices(c).await }
        },
    );
    let zones = Resource::new(
        move || app.account().get(),
        move |_| {
            let c = app.ctx();
            async move {
                guidance
                    .capture_for(&c.account)
                    .observe("zones.available", list_zones(c), |value| {
                        if value.iter().any(|z| z.status == "active") {
                            crate::onboarding::state::TaskState::Satisfied
                        } else {
                            crate::onboarding::state::TaskState::Domain
                        }
                    })
                    .await
            }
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
        move || app.account().get(),
        move |_| {
            let c = app.ctx();
            async move {
                guidance
                    .capture_for(&c.account)
                    .observe("tunnels.exists", list_tunnels(c), |value| {
                        crate::onboarding::confirmed(!value.is_empty())
                    })
                    .await
            }
        },
    );
    crate::guidance_snapshot!(guidance, tunnels, "tunnels.exists", |value| {
        crate::onboarding::confirmed(!value.is_empty())
    });
    let name = RwSignal::new(String::new());
    let os = RwSignal::new(RemoteOs::Windows);
    let origin = RwSignal::new(String::new());
    let same = RwSignal::new(false);
    let emails = RwSignal::new(String::new());
    let zone = RwSignal::new(String::new());
    let tunnel = RwSignal::new("new".to_string());
    let new_tunnel = RwSignal::new(String::new());
    let duration = RwSignal::new("24h".to_string());
    let methods = RwSignal::new(vec!["rdp-browser".to_string()]);
    let gateway = RwSignal::new(false);
    let technical = RwSignal::new(false);
    let plan = RwSignal::new(None::<RemoteAccessPlan>);
    let report = RwSignal::new(None::<RemoteAccessReport>);
    let editing = RwSignal::new(None::<RemoteAccessInput>);
    let busy = RwSignal::new(false);
    let query = RwSignal::new(String::new());
    let reset = move || {
        name.set(String::new());
        os.set(RemoteOs::Windows);
        origin.set(String::new());
        same.set(false);
        emails.set(String::new());
        zone.set(String::new());
        tunnel.set("new".into());
        new_tunnel.set(String::new());
        duration.set("24h".into());
        methods.set(vec!["rdp-browser".into()]);
        gateway.set(false);
        editing.set(None);
        plan.set(None);
        report.set(None);
        screen.set("add".into());
    };
    let build_input = move || {
        let previous = editing.get();
        let method_inputs = methods
            .get()
            .into_iter()
            .filter_map(|code| {
                let (protocol, mode, origin_port, local_port) = match code.as_str() {
                    "rdp-browser" => (RemoteProtocol::Rdp, RemoteMode::Browser, 3389, 3390),
                    "rdp-native" => (RemoteProtocol::Rdp, RemoteMode::Native, 3389, 3390),
                    "ssh-browser" => (RemoteProtocol::Ssh, RemoteMode::Browser, 22, 2222),
                    "ssh-native" => (RemoteProtocol::Ssh, RemoteMode::Native, 22, 2222),
                    "vnc-browser" => (RemoteProtocol::Vnc, RemoteMode::Browser, 5900, 5901),
                    "vnc-native" => (RemoteProtocol::Vnc, RemoteMode::Native, 5900, 5901),
                    _ => return None,
                };
                let saved = previous.as_ref().and_then(|input| {
                    input.methods.iter().find(|m| {
                        crate::logic::remote_access::method_code(m.protocol, m.mode) == code
                    })
                });
                Some(RemoteMethodInput {
                    protocol,
                    mode,
                    hostname: saved.map(|m| m.hostname.clone()).unwrap_or_default(),
                    origin_port: saved.map(|m| m.origin_port).unwrap_or(origin_port),
                    local_port: saved.map(|m| m.local_port).unwrap_or(local_port),
                    username: saved.map(|m| m.username.clone()).unwrap_or_default(),
                })
            })
            .collect();
        RemoteAccessInput {
            group_id: previous.as_ref().and_then(|i| i.group_id.clone()),
            name: name.get(),
            os: os.get(),
            origin_host: origin.get(),
            same_machine: same.get(),
            emails: emails
                .get()
                .split([',', '\n', ';'])
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string)
                .collect(),
            zone_id: zone.get(),
            tunnel_id: (tunnel.get() != "new").then(|| tunnel.get()),
            new_tunnel_name: new_tunnel.get(),
            virtual_network_id: previous.and_then(|i| i.virtual_network_id),
            session_duration: duration.get(),
            methods: method_inputs,
            confirm_gateway: gateway.get(),
        }
    };
    let preview = move |_| {
        if busy.get_untracked() {
            return;
        }
        busy.set(true);
        plan.set(None);
        report.set(None);
        let c = app.ctx();
        let input = build_input();
        leptos::task::spawn_local(async move {
            match guidance
                .capture_action_for(&c.account)
                .observe("remote.checked", remote_preview(c, input), |v| {
                    crate::onboarding::confirmed(v.can_deploy)
                })
                .await
            {
                Ok(p) => plan.set(Some(p)),
                Err(e) => app.fail(&e),
            }
            busy.set(false);
        });
    };
    let deploy = move |_| {
        let Some(p) = plan.get_untracked() else {
            return;
        };
        if busy.get_untracked() {
            return;
        }
        busy.set(true);
        let c = app.ctx();
        leptos::task::spawn_local(async move {
            match guidance
                .capture_action_for(&c.account)
                .observe("remote.configured", remote_deploy(c, p.input), |value| {
                    crate::onboarding::confirmed(value.ok)
                })
                .await
            {
                Ok(r) => {
                    if r.ok {
                        app.ok(&ts("remote.deployed"));
                    }
                    report.set(Some(r));
                    refresh.update(|n| *n += 1);
                }
                Err(e) => app.fail(&e),
            }
            busy.set(false);
        });
    };
    Effect::new(move |_| {
        if zone.get().is_empty() {
            if let Some(Ok(rows)) = zones.get() {
                let active: Vec<_> = rows.into_iter().filter(|z| z.status == "active").collect();
                if active.len() == 1 {
                    zone.set(active[0].id.clone());
                }
            }
        }
    });
    let edit = Callback::new(move |group_id: String| {
        if busy.get_untracked() {
            return;
        }
        busy.set(true);
        let c = app.ctx();
        leptos::task::spawn_local(async move {
            match remote_edit_input(c, group_id).await {
                Ok(input) => {
                    name.set(input.name.clone());
                    os.set(input.os);
                    origin.set(input.origin_host.clone());
                    same.set(input.same_machine);
                    emails.set(input.emails.join("\n"));
                    zone.set(input.zone_id.clone());
                    tunnel.set(input.tunnel_id.clone().unwrap_or_else(|| "new".into()));
                    new_tunnel.set(input.new_tunnel_name.clone());
                    duration.set(input.session_duration.clone());
                    methods.set(
                        input
                            .methods
                            .iter()
                            .map(|m| {
                                crate::logic::remote_access::method_code(m.protocol, m.mode)
                                    .to_string()
                            })
                            .collect(),
                    );
                    gateway.set(input.confirm_gateway);
                    editing.set(Some(input));
                    technical.set(false);
                    plan.set(None);
                    report.set(None);
                    screen.set("add".into());
                }
                Err(e) => app.fail(&e),
            }
            busy.set(false);
        });
    });
    view! {
        <Title text=move||format!("{} | FlareArc",ts("remote.title"))/>
        <PageHead title=t("remote.title") sub=t("remote.sub") tooltip="tip.remote_access">
            <button class="btn btn--secondary" type="button" on:click=move |_|{refresh.update(|n|*n+=1)}><Icon name="refresh" small=true/>{t("common.refresh")}</button>
            <button data-tour="remote.add" class="btn btn--primary" type="button" on:click=move |_|reset()><Icon name="plus" small=true/>{t("remote.add_device")}</button>
        </PageHead>
        <Show when=move||screen.get()=="list" fallback=move||view!{<AddDevice zones tunnels name os origin same emails zone tunnel new_tunnel duration methods gateway technical plan report busy preview deploy on_close=Callback::new(move |_|screen.set("list".into()))/>}>
            <div class="remote-toolbar panel"><div class="remote-search"><Icon name="search"/><input class="input" aria-label=t("remote.search") placeholder=move||ts("remote.search") prop:value=move||query.get() on:input=move|e|query.set(event_target_value(&e))/></div><button class="btn btn--secondary" type="button" on:click=move |_|{refresh.update(|n|*n+=1)}><Icon name="link" small=true/>{t("remote.import")}</button></div>
            <Suspense fallback=||view!{<SkeletonRows n=5/>}>{move||devices.get().map(|r|match r{
                Err(e)=>view!{<ErrorState err=e on_retry=Callback::new(move |_|refresh.update(|n|*n+=1))/>}.into_any(),
                Ok(list)=>{let q=query.get().to_ascii_lowercase();let found:Vec<_>=list.into_iter().filter(|d|q.is_empty()||d.name.to_ascii_lowercase().contains(&q)||d.methods.iter().any(|m|m.method.hostname.contains(&q))).collect();if found.is_empty(){view!{<EmptyState icon="monitor" title=t("remote.empty_title") body=t("remote.empty_body")><button class="btn btn--primary" on:click=move |_|reset()>{t("remote.add_device")}</button></EmptyState>}.into_any()}else{view!{<div class="remote-grid">{found.into_iter().map(|d|view!{<DeviceCard device=d refresh edit/>}).collect_view()}</div>}.into_any()}}
            })}</Suspense>
        </Show>
    }
}

#[component]
fn DeviceCard(
    mut device: RemoteDevice,
    refresh: RwSignal<u32>,
    edit: Callback<String>,
) -> impl IntoView {
    for method in &mut device.methods {
        method.detail = srv(&method.detail);
    }
    let app = use_ap();
    let open = RwSignal::new(false);
    let diagnosing = RwSignal::new(false);
    let removing = RwSignal::new(false);
    let remove_plan = RwSignal::new(None::<RemoteRemovePlan>);
    let d = StoredValue::new(device);
    let remove_preview = move |_| {
        let id = d.with_value(|d| d.group_id.clone());
        let c = app.ctx();
        leptos::task::spawn_local(async move {
            match remote_remove_preview(c, id).await {
                Ok(mut p) => {
                    p.detail = srv(&p.detail);
                    for resource in &mut p.resources {
                        resource.detail = srv(&resource.detail);
                    }
                    remove_plan.set(Some(p));
                    removing.set(true)
                }
                Err(e) => app.fail(&e),
            }
        })
    };
    let remove = move |_| {
        let id = d.with_value(|d| d.group_id.clone());
        let c = app.ctx();
        leptos::task::spawn_local(async move {
            match remote_remove(c, id, true).await {
                Ok(_) => {
                    app.ok(&ts("remote.removed"));
                    removing.set(false);
                    refresh.update(|n| *n += 1)
                }
                Err(e) => app.fail(&e),
            }
        })
    };
    view! {<article class="remote-card panel" data-managed=d.with_value(|d|d.managed.to_string())>
        <div class="remote-card__head"><div class="remote-os"><Icon name="laptop"/></div><div><h2>{d.with_value(|d|d.name.clone())}</h2><p>{d.with_value(|d|os_label(d.os))}</p></div><Badge tone=String::from(if d.with_value(|d|d.managed){"accent"}else{"plain"}) text=Signal::derive(move||if d.with_value(|d|d.managed){ts("remote.managed")}else{ts("remote.imported")})/></div>
        <div class="remote-methods">{d.with_value(|d|d.methods.clone()).into_iter().map(|m|{let code=crate::logic::remote_access::method_code(m.method.protocol,m.method.mode);let link=m.connect_url.clone();let cmd=m.command.clone();view!{<div class="remote-method"><div><b>{method_label(code)}</b><span>{m.method.hostname.clone()}</span></div><Badge tone=state_tone(m.state).to_string() text=Signal::derive(move||ts(state_key(m.state)))/><div class="actions">{link.map(|u|view!{<a class="btn btn--primary btn--sm" href=u target="_blank" rel="noopener noreferrer">{t("remote.connect")}</a>})}{cmd.map(|c|view!{<CopyButton text=Signal::derive(move||c.clone()) label=Signal::derive(||ts("remote.copy_command"))/>})}</div></div>}}).collect_view()}</div>
        <div class="remote-card__foot"><button class="btn btn--secondary btn--sm" type="button" aria-expanded=move||open.get().to_string() on:click=move |_|open.update(|v|*v=!*v)><Icon name="settings" small=true/>{t("remote.manage")}</button><Show when=move||d.with_value(|d|d.managed)><button class="btn btn--secondary btn--sm" type="button" on:click=move |_|edit.run(d.with_value(|d|d.group_id.clone()))><Icon name="edit" small=true/>{t("remote.edit")}</button></Show><button class="btn btn--secondary btn--sm" type="button" aria-expanded=move||diagnosing.get().to_string() on:click=move |_|diagnosing.update(|v|*v=!*v)><Icon name="activity" small=true/>{t("remote.diagnose")}</button><button class="btn btn--ghost btn--sm" type="button" on:click=remove_preview><Icon name="trash" small=true/>{t("remote.remove")}</button></div>
        <Show when=move||open.get()><div class="remote-detail"><p>{d.with_value(|d|d.methods.first().map(|m|m.detail.clone()).unwrap_or_default())}</p><dl class="kv"><dt>{t("remote.tunnel")}</dt><dd>{d.with_value(|d|d.tunnel_name.clone().unwrap_or_else(||ts("common.unknown")))}</dd><dt>{t("common.status")}</dt><dd>{d.with_value(|d|d.tunnel_status.clone().unwrap_or_else(||ts("common.unknown")))}</dd></dl><div class="inline-note"><Icon name="info"/><div>{t("remote.credentials_note")}</div></div><Show when=move||d.with_value(|d|matches!(d.tunnel_status.as_deref(),Some("inactive"|"down"|"degraded")))>{d.with_value(|d|d.tunnel_id.clone()).map(|id|view!{<div class="remote-install"><h3>{t("remote.install_connector")}</h3><p>{t("remote.install_connector_help")}</p><crate::pages::tunnels::InstallPanel id/></div>})}</Show></div></Show>
        <Show when=move||diagnosing.get()>{d.with_value(|d|d.tunnel_id.clone().map(|id|{let hostname=d.methods.first().map(|m|m.method.hostname.clone()).unwrap_or_default();view!{<div class="remote-detail"><DiagnosePanel tunnel_id=id hostname autorun=true/></div>}}))}</Show>
        <Show when=move||removing.get()><div class="remote-remove" role="alertdialog" aria-label=t("remote.remove_title")>{move||remove_plan.get().map(|p|view!{<h3>{t("remote.remove_title")}</h3><p>{p.detail}</p><ul>{p.resources.into_iter().map(|r|view!{<li><b>{r.label}</b><span>{r.detail}</span></li>}).collect_view()}</ul><div class="actions"><button class="btn btn--secondary" on:click=move |_|removing.set(false)>{t("common.cancel")}</button><button class="btn btn--danger" disabled=!p.safe on:click=remove>{t("remote.confirm_remove")}</button></div>})}</div></Show>
    </article>}
}

#[component]
#[allow(clippy::too_many_arguments)]
fn AddDevice(
    zones: Resource<Result<Vec<ZoneInfo>, AppError>>,
    tunnels: Resource<Result<Vec<Tunnel>, AppError>>,
    name: RwSignal<String>,
    os: RwSignal<RemoteOs>,
    origin: RwSignal<String>,
    same: RwSignal<bool>,
    emails: RwSignal<String>,
    zone: RwSignal<String>,
    tunnel: RwSignal<String>,
    new_tunnel: RwSignal<String>,
    duration: RwSignal<String>,
    methods: RwSignal<Vec<String>>,
    gateway: RwSignal<bool>,
    technical: RwSignal<bool>,
    plan: RwSignal<Option<RemoteAccessPlan>>,
    report: RwSignal<Option<RemoteAccessReport>>,
    busy: RwSignal<bool>,
    preview: impl Fn(leptos::ev::MouseEvent) + 'static + Copy,
    deploy: impl Fn(leptos::ev::MouseEvent) + 'static + Copy,
    on_close: Callback<()>,
) -> impl IntoView {
    let options = [
        "rdp-browser",
        "rdp-native",
        "ssh-browser",
        "ssh-native",
        "vnc-browser",
        "vnc-native",
    ];
    let toggle = move |code: &'static str, on: bool| {
        methods.update(|v| {
            v.retain(|x| x != code);
            if on {
                v.push(code.into())
            }
        });
        plan.set(None)
    };
    view! {<div class="remote-compose">
        <form class="panel panel__body remote-form" on:submit=move|e|e.prevent_default()>
            <div class="remote-form__intro"><button class="btn btn--icon" type="button" aria-label=t("common.back") on:click=move |_|on_close.run(())><Icon name="chevron-left"/></button><div><h2>{t("remote.form_title")}</h2><p>{t("remote.form_sub")}</p></div></div>
            <div class="form-grid"><Field tour="remote.name" label=t("remote.device_name") hint=t("remote.device_name_hint")><input class="input" maxlength="64" autocomplete="off" prop:value=move||name.get() on:input=move|e|{name.set(event_target_value(&e));plan.set(None)}/></Field><Field help="remote.name" label=t("remote.os_label")><select class="select" prop:value=move||crate::logic::remote_access::os_code(os.get()) on:change=move|e|{let v=event_target_value(&e);let next=match v.as_str(){"linux"=>RemoteOs::Linux,"macos"=>RemoteOs::Macos,_=>RemoteOs::Windows};os.set(next);methods.set(match next{RemoteOs::Windows=>vec!["rdp-browser".into()],RemoteOs::Linux=>vec!["ssh-browser".into()],RemoteOs::Macos=>vec!["ssh-native".into()],_=>vec![]});plan.set(None)}><option value="windows">{t("remote.os.windows")}</option><option value="linux">{t("remote.os.linux")}</option><option value="macos">{t("remote.os.macos")}</option></select></Field></div>
            <Show when=move||methods.get().iter().any(|m|m.ends_with("-browser"))><crate::onboarding::readiness::RequirementCheck requirement=crate::readiness::Requirement::ZeroTrust/></Show><section data-tour="remote.methods" class="remote-block"><h3>{t("remote.methods_title")}</h3><p>{t("remote.methods_sub")}</p><div class="remote-choice-grid">{options.into_iter().map(|code|{let help=method_help(code);view!{<label class="remote-choice"><input type="checkbox" prop:checked=move||methods.get().iter().any(|m|m==code) on:change=move|e|toggle(code,event_target_checked(&e))/><span><b>{method_label(code)}</b><small>{help}</small></span></label>}}).collect_view()}</div></section>
            <section class="remote-block"><h3>{t("remote.origin_title")}</h3><crate::onboarding::HelpTrigger topic="remote.origin"/><p>{t("remote.origin_sub")}</p><label class="check"><input type="checkbox" prop:checked=move||same.get() on:change=move|e|{same.set(event_target_checked(&e));plan.set(None)}/>{t("remote.same_machine")}</label><Show when=move||!same.get()><Field tour="remote.origin" label=t("remote.origin_address") hint=Signal::derive(move||ts(match os.get(){RemoteOs::Windows=>"remote.origin_hint.windows",RemoteOs::Linux=>"remote.origin_hint.linux",RemoteOs::Macos=>"remote.origin_hint.macos",_=>"remote.origin_hint.other"}))><input class="input" autocomplete="off" spellcheck="false" prop:value=move||origin.get() on:input=move|e|{origin.set(event_target_value(&e));plan.set(None)}/></Field></Show></section>
            <section class="remote-block"><h3>{t("remote.access_title")}</h3><crate::onboarding::HelpTrigger topic="remote.name"/><p>{t("remote.access_sub")}</p><Field help="publish.access" label=t("remote.allowed_emails") hint=t("remote.allowed_emails_hint")><textarea class="textarea" rows="3" prop:value=move||emails.get() on:input=move|e|{emails.set(event_target_value(&e));plan.set(None)}></textarea></Field></section>
            <section class="remote-block"><button class="remote-disclosure" type="button" aria-expanded=move||technical.get().to_string() on:click=move |_|technical.update(|v|*v=!*v)><span>{t("remote.advanced")}</span><Icon name="chevron-right" small=true/></button><Show when=move||technical.get()><div class="form-grid remote-advanced"><Field label=t("common.zone")><Suspense>{move||zones.get().map(|r|match r{Ok(z)=>view!{<select class="select" prop:value=move||zone.get() on:change=move|e|{zone.set(event_target_value(&e));plan.set(None)}><option value="">{t("remote.choose_zone")}</option>{z.into_iter().filter(|z|z.status=="active").map(|z|view!{<option value=z.id>{z.name}</option>}).collect_view()}</select>}.into_any(),Err(e)=>view!{<span>{e.text()}</span>}.into_any()})}</Suspense></Field><Field help="publish.tunnel" label=t("remote.tunnel")><Suspense>{move||tunnels.get().map(|r|match r{Ok(rows)=>view!{<select class="select" prop:value=move||tunnel.get() on:change=move|e|{tunnel.set(event_target_value(&e));plan.set(None)}><option value="new">{t("remote.create_tunnel")}</option>{rows.into_iter().filter(|t|t.config_src=="cloudflare").map(|t|view!{<option value=t.id>{t.name}</option>}).collect_view()}</select>}.into_any(),Err(e)=>view!{<span>{e.text()}</span>}.into_any()})}</Suspense></Field><Show when=move||tunnel.get()=="new"><Field label=t("remote.tunnel_name")><input class="input" autocomplete="off" prop:value=move||new_tunnel.get() on:input=move|e|{new_tunnel.set(event_target_value(&e));plan.set(None)}/></Field></Show><Field label=t("remote.session_duration")><select class="select" prop:value=move||duration.get() on:change=move|e|{duration.set(event_target_value(&e));plan.set(None)}>{["1h","6h","12h","24h","168h"].into_iter().map(|v|view!{<option value=v>{v}</option>}).collect_view()}</select></Field><label class="check span-2"><input type="checkbox" prop:checked=move||gateway.get() on:change=move|e|{gateway.set(event_target_checked(&e));plan.set(None)}/><span><b>{t("remote.gateway_confirm")}</b><small>{t("remote.gateway_help")}</small></span></label></div></Show></section>
            <div class="remote-form__actions"><button data-tour="remote.preview" class="btn btn--secondary btn--xl" type="button" class:is-busy=move||busy.get() on:click=preview disabled=move||busy.get()>{t("remote.preview")}</button><button data-tour="remote.deploy" class="btn btn--primary btn--xl" type="button" class:is-busy=move||busy.get() on:click=deploy disabled=move||busy.get()||plan.get().is_none_or(|p|!p.can_deploy)><Icon name="rocket"/>{t("remote.deploy")}</button></div>
        </form>
        <aside class="remote-preview panel" aria-live="polite">{move||if let Some(r)=report.get(){view!{<ReportView report=r/>}.into_any()}else if let Some(p)=plan.get(){view!{<PlanView plan=p/>}.into_any()}else{view!{<div class="state"><div class="remote-orbit" aria-hidden="true"><span></span><span></span><span></span></div><h3>{t("remote.preview_empty_title")}</h3><p>{t("remote.preview_empty_body")}</p></div>}.into_any()}}</aside>
    </div>}
}

#[component]
fn PlanView(mut plan: RemoteAccessPlan) -> impl IntoView {
    for resource in &mut plan.resources {
        resource.detail = srv(&resource.detail);
    }
    for risk in &mut plan.risks {
        *risk = srv(risk);
    }
    let ready = plan.can_deploy;
    view! {<div data-tour="remote.plan" class="panel__head"><div><h2>{t("remote.plan_title")}</h2><p>{tx!("remote.plan_for",name=plan.input.name.clone())}</p></div><Badge tone=String::from(if ready{"ok"}else{"bad"}) text=Signal::derive(move||if ready{ts("remote.plan_ready")}else{ts("remote.plan_blocked")})/></div><div class="panel__body stack">{plan.resources.into_iter().map(|r|{let tone=String::from(match r.action{RemoteAction::Create=>"accent",RemoteAction::Reuse=>"ok",RemoteAction::Update=>"info",RemoteAction::Conflict=>"bad",_=>"warn"});let text=Signal::derive(move || ts(match r.action{RemoteAction::Create=>"remote.action.create",RemoteAction::Reuse=>"remote.action.reuse",RemoteAction::Update=>"remote.action.update",RemoteAction::Conflict=>"remote.action.conflict",RemoteAction::Skip=>"remote.action.skip",RemoteAction::Manual=>"remote.action.manual"}));view!{<div class="remote-plan-row"><Badge tone=tone text=text/><div><b>{r.label}</b><p>{r.detail}</p></div></div>}}).collect_view()}{plan.risks.into_iter().map(|risk|view!{<div class="inline-note inline-note--warn"><Icon name="alert"/><div>{risk}</div></div>}).collect_view()}<details><summary>{t("remote.technical_details")}</summary><dl class="kv"><dt>{t("remote.fingerprint")}</dt><dd class="mono">{plan.fingerprint}</dd><dt>{t("remote.tunnel")}</dt><dd>{plan.tunnel_name}</dd><dt>{t("common.zone")}</dt><dd>{plan.zone.name}</dd></dl></details></div>}
}
#[component]
fn ReportView(mut report: RemoteAccessReport) -> impl IntoView {
    for step in &mut report.steps {
        step.detail = srv(&step.detail);
    }
    if let Some(device) = &mut report.device {
        for method in &mut device.methods {
            method.detail = srv(&method.detail);
        }
    }
    let ok_report = report.ok;
    view! {<div data-tour="remote.instructions" class="panel__head"><div><h2>{if ok_report{t("remote.report_done")}else{t("remote.report_stopped")}}</h2><p>{t("remote.report_sub")}</p></div><Badge tone=String::from(if ok_report{"ok"}else{"warn"}) text=Signal::derive(move||if ok_report{ts("remote.configured")}else{ts("remote.needs_action")})/></div><div class="panel__body"><ol class="step-list">{report.steps.into_iter().map(|s|{let ok=matches!(s.state,RemoteStepState::Created|RemoteStepState::Reused|RemoteStepState::Updated);view!{<li class:step--done=ok><span class="step__mark">{if ok{"✓"}else{"!"}}</span><div><b>{s.label}</b><p>{s.detail}</p></div></li>}}).collect_view()}</ol>{report.device.and_then(|d|d.methods.first().cloned()).map(|m|view!{<div class="inline-note"><Icon name="info"/><div>{m.detail}</div></div>})}</div>}
}
