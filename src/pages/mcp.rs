use crate::api::{mcp_dashboard, mcp_decide_plan, mcp_revoke_grant};
use crate::components::*;
use crate::i18n::{t, ts};
use crate::util::*;
use leptos::prelude::*;
use leptos_meta::Title;

#[derive(Clone, Copy)]
struct ClientGuide {
    id: &'static str,
    name: &'static str,
    kind: &'static str,
}
const CLIENTS: &[ClientGuide] = &[
    ClientGuide {
        id: "claude-code",
        name: "Claude Code",
        kind: "CLI",
    },
    ClientGuide {
        id: "cursor",
        name: "Cursor",
        kind: "Desktop",
    },
    ClientGuide {
        id: "opencode",
        name: "OpenCode",
        kind: "CLI",
    },
    ClientGuide {
        id: "codex",
        name: "Codex",
        kind: "CLI / IDE",
    },
    ClientGuide {
        id: "vscode",
        name: "VS Code / GitHub Copilot",
        kind: "Desktop",
    },
    ClientGuide {
        id: "kiro",
        name: "Kiro",
        kind: "Desktop",
    },
    ClientGuide {
        id: "claude-desktop",
        name: "Claude Desktop",
        kind: "Desktop",
    },
    ClientGuide {
        id: "generic",
        name: "MCP client",
        kind: "Streamable HTTP",
    },
];

fn setup(client: &str, endpoint: &str) -> (String, String) {
    match client{
    "claude-code"=>(format!("claude mcp add --transport http --scope user flarearc {endpoint}\nclaude mcp list"),String::new()),
    "opencode"=>(format!("opencode mcp add flarearc --url {endpoint}\nopencode mcp auth flarearc\nopencode mcp list"),format!("{{\n  \"$schema\": \"https://opencode.ai/config.json\",\n  \"mcp\": {{\n    \"servers\": {{\n      \"flarearc\": {{ \"type\": \"remote\", \"url\": \"{endpoint}\" }}\n    }}\n  }}\n}}")),
    "codex"=>(format!("codex mcp add flarearc --url {endpoint}\ncodex mcp login flarearc\ncodex mcp list"),format!("[mcp_servers.flarearc]\nurl = \"{endpoint}\"")),
    "cursor"=>(String::new(),format!("{{\n  \"mcpServers\": {{\n    \"flarearc\": {{ \"url\": \"{endpoint}\" }}\n  }}\n}}")),
    "vscode"=>(String::new(),format!("{{\n  \"servers\": {{\n    \"flarearc\": {{ \"type\": \"http\", \"url\": \"{endpoint}\" }}\n  }}\n}}")),
    "kiro"=>(String::new(),format!("{{\n  \"mcpServers\": {{\n    \"flarearc\": {{\n      \"serverUrl\": \"{endpoint}\"\n    }}\n  }}\n}}")),
    "claude-desktop"=>(String::new(),format!("Settings → Connectors → Add custom connector\nName: FlareArc\nRemote MCP URL: {endpoint}\nThen choose Connect / Authorize in Claude.")),
    _=>(endpoint.to_string(),format!("{{ \"name\": \"flarearc\", \"url\": \"{endpoint}\", \"transport\": \"streamable-http\" }}")),
}
}

#[component]
pub fn McpPage() -> impl IntoView {
    let app = use_ap();
    let guidance = crate::onboarding::Tracker::new(app);
    let refresh = RwSignal::new(0u32);
    let tab = RwSignal::new("overview".to_string());
    let selected = RwSignal::new("claude-code".to_string());
    let data = Resource::new(
        move || (app.account().get(), refresh.get()),
        move |_| {
            let c = app.ctx();
            {
                let receipt = guidance.capture_for(&c.account);
                async move {
                    let result = mcp_dashboard(c).await;
                    match &result {
                        Ok(value) => {
                            receipt.set(
                                "mcp.enabled",
                                if value.enabled {
                                    crate::onboarding::state::TaskState::Satisfied
                                } else {
                                    crate::onboarding::state::TaskState::Operator
                                },
                            );
                            receipt.set(
                                "mcp.granted",
                                crate::onboarding::confirmed(
                                    value.grants.iter().any(|g| !g.revoked),
                                ),
                            );
                        }
                        Err(error) => {
                            receipt.error("mcp.enabled", error);
                            receipt.error("mcp.granted", error);
                        }
                    }
                    result
                }
            }
        },
    );
    crate::guidance_snapshot!(guidance, data, "mcp.enabled", |value| if value.enabled {
        crate::onboarding::state::TaskState::Satisfied
    } else {
        crate::onboarding::state::TaskState::Operator
    });
    crate::guidance_snapshot!(guidance, data, "mcp.granted", |value| {
        crate::onboarding::confirmed(value.grants.iter().any(|g| !g.revoked))
    });
    let decide = move |id: String, approve: bool| {
        let c = app.ctx();
        leptos::task::spawn_local(async move {
            match mcp_decide_plan(c, id, approve).await {
                Ok(_) => {
                    app.ok(&ts("mcp.plan_decided"));
                    refresh.update(|x| *x += 1)
                }
                Err(e) => app.fail(&e),
            }
        })
    };
    let revoke = move |id: String| {
        let c = app.ctx();
        leptos::task::spawn_local(async move {
            match mcp_revoke_grant(c, id).await {
                Ok(_) => {
                    app.ok(&ts("mcp.revoked"));
                    refresh.update(|x| *x += 1)
                }
                Err(e) => app.fail(&e),
            }
        })
    };
    view! {
        <Title text=move||format!("{} · FlareArc",ts("mcp.title"))/>
        <header class="page-head mcp-head"><div><div class="row"><h1>{t("mcp.title")}<PageTooltip tip="tip.mcp"/></h1><Suspense fallback=||()>{move||data.get().and_then(Result::ok).map(|d|if d.enabled{view!{<Badge tone="ok" text=Signal::derive(||ts("mcp.status.available"))/>}.into_any()}else{view!{<Badge tone="warn" text=Signal::derive(||ts("mcp.status.disabled"))/>}.into_any()})}</Suspense></div><p>{t("mcp.subtitle")}</p></div><div class="actions"><crate::onboarding::GuideButton/><button data-tour="mcp.refresh" type="button" class="btn btn--ghost" on:click=move |_|refresh.update(|v|*v+=1)>{t("common.refresh")}</button><button class="btn btn--primary" on:click=move|_|tab.set("integrations".into())><Icon name="link"/>{t("mcp.connect")}</button></div></header>
        <crate::onboarding::readiness::RequirementCheck requirement=crate::readiness::Requirement::OperatorMcp/>
        <nav class="tabs mcp-tabs" aria-label=t("mcp.title")>{[("overview","mcp.tab.overview"),("integrations","mcp.tab.integrations"),("agents","mcp.tab.agents"),("approvals","mcp.tab.approvals"),("tools","mcp.tab.tools"),("activity","mcp.tab.activity")].into_iter().map(|(id,key)|view!{<button type="button" data-tour=match id {"agents"=>"mcp.tab.agents","approvals"=>"mcp.tab.approvals","activity"=>"mcp.tab.activity","integrations"=>"mcp.tab.integrations",_=>"mcp.tab"} aria-selected=move|| (tab.get()==id).to_string() on:click=move|_|tab.set(id.into())>{t(key)}</button>}).collect_view()}</nav>
        <Suspense fallback=||view!{<section class="panel"><SkeletonRows n=6/></section>}>
        {move || {
            data.get().map(|result| {
                match result {
                    Err(e) => view! { <section class="panel"><ErrorState err=e on_retry=Callback::new(move |_| refresh.update(|x| *x += 1))/></section> }.into_any(),
                    Ok(d) => {
            let endpoint=StoredValue::new(d.endpoint.clone());let disabled=!d.enabled;let grants_agents=d.grants.clone();let activity=d.activity.clone();
            view!{<div class="mcp-view">
                <Show when=move||disabled><div class="notice notice--bad"><Icon name="info"/><span>{t("mcp.disabled")}</span></div></Show>
                <Show when=move||tab.get()=="overview"><section class="mcp-overview"><div class="panel mcp-endpoint"><div class="panel__head"><div><h2>{t("mcp.endpoint")}</h2><crate::onboarding::HelpTrigger topic="mcp.grants"/><p>{t("mcp.overview.body")}</p></div></div><div class="panel__body"><CopyBox text=Signal::derive(move||endpoint.get_value()) label=Signal::derive(||ts("mcp.copy_endpoint"))/></div></div><div class="mcp-prompts"><h2>{t("mcp.prompt.title")}</h2>{["mcp.prompt.one","mcp.prompt.two","mcp.prompt.three"].into_iter().map(|k|view!{<div class="mcp-prompt"><p>{t(k)}</p><CopyButton text=Signal::derive(move||ts(k))/></div>}).collect_view()}</div></section></Show>
                <Show when=move||tab.get()=="integrations"><section data-tour="mcp.integrations" class="mcp-integrations"><div class="mcp-section-head"><h2>{t("mcp.integrations.title")}</h2><p>{t("mcp.integrations.body")}</p></div><div class="mcp-integration-layout"><div data-tour="mcp.client-picker" class="mcp-client-list" role="list">{CLIENTS.iter().copied().map(|c|view!{<button type="button" class="mcp-client" data-active=move||(selected.get()==c.id).to_string() on:click=move|_|selected.set(c.id.into())><span class="mcp-client__mark"><Icon name="link"/></span><span><b>{c.name}</b><small>{c.kind}</small></span><Icon name="chevron-right"/></button>}).collect_view()}</div><div data-tour="mcp.config" class="panel mcp-guide">{move||{let id=selected.get();let guide=CLIENTS.iter().find(|c|c.id==id).copied().unwrap_or(CLIENTS[0]);let(command,config)=setup(guide.id,&endpoint.get_value());view!{<div class="panel__head"><div><h2>{guide.name}</h2><p>{t("mcp.auth_note")}</p></div></div><div class="panel__body stack">{(!command.is_empty()).then(||view!{<div class="stack"><h3>{t("mcp.command")}</h3><CopyBox text=Signal::derive(move||command.clone())/></div>})}{(!config.is_empty()).then(||view!{<div class="stack"><h3>{t("mcp.config")}</h3><CopyBox text=Signal::derive(move||config.clone())/></div>})}</div>}}}</div></div></section></Show>
                <Show when=move||tab.get()=="agents"><section data-tour="mcp.agents"><div class="mcp-section-head"><h2>{t("mcp.agents.title")}</h2><crate::onboarding::HelpTrigger topic="mcp.grants"/></div>{if grants_agents.is_empty(){view!{<div class="panel state"><div class="icon-box"><Icon name="link"/></div><p>{t("mcp.agents.empty")}</p></div>}.into_any()}else{view!{<div class="mcp-list">{grants_agents.clone().into_iter().map(|g|{let id=g.id.clone();view!{<article class="panel mcp-agent"><div><h3>{g.client_name}</h3><p class="mono">{g.account_id}</p></div><div class="mcp-agent__scope"><Badge tone=if g.revoked{"bad"}else{"ok"} text=Signal::derive(move||if g.revoked{ts("mcp.status.revoked")}else{if g.mode=="approval"{ts("mcp.approval")}else{ts("mcp.read_only")}})/><span>{g.zones.join(", ")}</span></div><button class="btn btn--secondary" disabled=g.revoked on:click=move|_|revoke(id.clone())>{t("mcp.revoke")}</button></article>}}).collect_view()}</div>}.into_any()}}</section></Show>
                <Show when=move||tab.get()=="approvals"><section data-tour="mcp.approval.list"><div class="mcp-section-head"><h2>{t("mcp.approvals.title")}</h2></div>{if d.plans.is_empty(){view!{<div class="panel state"><div class="icon-box"><Icon name="check"/></div><p>{t("mcp.approvals.empty")}</p></div>}.into_any()}else{view!{<div class="mcp-list">{d.plans.clone().into_iter().map(|p|{let yes=p.id.clone();let no=p.id.clone();let details=serde_json::to_string_pretty(&p.details).unwrap_or_default();view!{<article class="panel mcp-plan"><div class="stack"><div class="row"><h3>{p.summary}</h3>{p.destructive.then(||view!{<Badge tone="bad" text=Signal::derive(||ts("mcp.destructive"))/>})}</div><p>{format!("{} · {}",p.client_name,p.account_id)}</p><pre tabindex="0"><code>{details}</code></pre><code>{p.id}</code></div><div class="actions"><button class="btn btn--primary" disabled=p.approved on:click=move|_|decide(yes.clone(),true)>{t("mcp.approve")}</button><button class="btn btn--secondary" on:click=move|_|decide(no.clone(),false)>{t("mcp.deny")}</button></div></article>}}).collect_view()}</div>}.into_any()}}</section></Show>
                <Show when=move||tab.get()=="tools"><section><div class="mcp-section-head"><h2>{t("mcp.tools.title")}</h2><p>{t("mcp.tools.body")}</p></div><div class="mcp-tools">{d.tools.clone().into_iter().map(|tool|view!{<article class="mcp-tool"><div><code>{tool.name}</code><span>{tool.group}</span></div><Badge tone=if tool.mutating{"warn"}else{"plain"} text=Signal::derive(move||if tool.mutating{ts("mcp.mutation")}else{ts("mcp.read")})/></article>}).collect_view()}</div></section></Show>
                <Show when=move||tab.get()=="activity"><section data-tour="mcp.activity"><div class="mcp-section-head"><h2>{t("mcp.activity.title")}</h2><p>{t("mcp.activity.body")}</p></div>{if activity.is_empty(){view!{<div class="panel state"><div class="icon-box"><Icon name="activity"/></div><p>{t("mcp.activity.empty")}</p></div>}.into_any()}else{view!{<div class="mcp-list">{activity.clone().into_iter().map(|event|view!{<article class="mcp-tool"><div><code>{event.action}</code><span>{format!("{} · {}",event.grant_id,event.status)}</span></div><span class="mono">{event.at}</span></article>}).collect_view()}</div>}.into_any()}}</section></Show>
            </div>}.into_any()
                    }
                }
            })
        }}
        </Suspense>
    }
}
