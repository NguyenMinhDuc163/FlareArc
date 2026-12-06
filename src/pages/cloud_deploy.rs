use crate::api::*;
use crate::cloud_deploy::*;
use crate::components::*;
use crate::i18n::{fmt_datetime, t, ts};
use crate::model::AppError;
use crate::tx;
use crate::util::*;
use leptos::prelude::*;
use leptos_meta::Title;

fn platform_label(platform: DeployPlatform) -> &'static str {
    match platform {
        DeployPlatform::Pages => "Pages",
        DeployPlatform::Workers => "Workers",
    }
}

fn status_tone(status: &str) -> &'static str {
    match status.to_ascii_lowercase().as_str() {
        "success" | "active" | "live" | "deployed" => "ok",
        "failure" | "failed" | "error" | "blocked" | "cancelled" | "canceled" | "terminated" => {
            "bad"
        }
        "queued" | "initialize" | "initializing" | "running" | "pending" | "build" | "deploy" => {
            "warn"
        }
        _ => "neutral",
    }
}

fn elapsed(ms: Option<u64>) -> String {
    match ms {
        Some(v) if v >= 60_000 => format!("{}m {}s", v / 60_000, (v % 60_000) / 1000),
        Some(v) => format!("{:.1}s", v as f64 / 1000.0),
        None => "—".into(),
    }
}

#[component]
pub fn DeployPage() -> impl IntoView {
    let app = use_ap();
    let guidance = crate::onboarding::Tracker::new(app);
    let refresh = RwSignal::new(0u32);
    let selected = RwSignal::new(None::<(DeployPlatform, String)>);
    let importing = RwSignal::new(false);
    let search = RwSignal::new(String::new());
    let filter = RwSignal::new(String::from("all"));
    let sort = RwSignal::new(String::from("updated"));
    let projects = Resource::new(
        move || (app.account().get(), refresh.get()),
        move |_| {
            guidance.observe("pages.created", deploy_projects(app.ctx()), |value| {
                crate::onboarding::confirmed(
                    value
                        .projects
                        .iter()
                        .any(|p| p.platform == DeployPlatform::Pages),
                )
            })
        },
    );
    crate::guidance_snapshot!(guidance, projects, "pages.created", |value| {
        crate::onboarding::confirmed(
            value
                .projects
                .iter()
                .any(|v| v.platform == crate::cloud_deploy::DeployPlatform::Pages),
        )
    });

    view! {
        <Title text=t("cloud_deploy.title")/>
        <Show when=move || selected.get().is_some() fallback=move || view! {
            <Show when=move || importing.get() fallback=move || view! {
                <PageHead title=t("cloud_deploy.page_heading") sub=t("cloud_deploy.page_sub") tooltip="tip.pages">
                    <button data-tour="pages.new-project" class="btn btn--primary" on:click=move |_| importing.set(true)><Icon name="plus"/>{t("cloud_deploy.new_project")}</button>
                </PageHead>
                <section class="fd-projects">
                    <div class="fd-toolbar">
                        <div class="search"><Icon name="search"/><input class="input" aria-label=t("cloud_deploy.search") placeholder=ts("cloud_deploy.search") on:input=move |event| search.set(event_target_value(&event))/></div>
                        <div class="tabs fd-filter" role="group" aria-label=t("cloud_deploy.filter_aria")>
                            {[("all",ts("cloud_deploy.filter_all")),("pages","Pages".into()),("workers","Workers".into())].into_iter().map(|(key,label)| view! { <button class="tab" aria-pressed=move || (filter.get()==key).to_string() on:click=move |_| filter.set(key.into())>{label}</button> }).collect_view()}
                        </div>
                        <select class="select" aria-label=t("cloud_deploy.sort_aria") on:change=move |event| sort.set(event_target_value(&event))><option value="updated">{t("cloud_deploy.sort_updated")}</option><option value="name">{t("cloud_deploy.sort_name")}</option></select>
                        <button class="btn btn--icon" aria-label=t("cloud_deploy.refresh_aria") on:click=move |_| refresh.update(|v|*v+=1)><Icon name="refresh"/></button>
                    </div>
                    <Suspense fallback=move || view! { <SkeletonRows n=7/> }>
                        {move || projects.get().map(|result| match result {
                            Err(error) => view! { <ErrorState err=error on_retry=Callback::new(move |_|projects.refetch())/> }.into_any(),
                            Ok(data) => {
                                let issues=data.issues.clone(); let query=search.get().to_ascii_lowercase(); let selected_filter=filter.get();
                                let mut items=data.projects.into_iter().filter(|project| (selected_filter=="all"||project.platform.key()==selected_filter) && (query.is_empty()||project.name.to_ascii_lowercase().contains(&query)||project.repository.as_deref().is_some_and(|repo|repo.to_ascii_lowercase().contains(&query)))).collect::<Vec<_>>();
                                if sort.get()=="name" {items.sort_by(|a,b|a.name.cmp(&b.name));}
                                view! { <div class="stack fd-project-stack">
                                    {issues.into_iter().map(|issue| view! { <div class="inline-note inline-note--warn"><Icon name="alert"/><div><b>{platform_label(issue.platform)}{ts("cloud_deploy.platform_unavailable")}</b><p>{issue.message}</p></div></div> }).collect_view()}
                                    {if items.is_empty(){view!{<EmptyState icon="rocket" title=t("cloud_deploy.empty_title") body=t("cloud_deploy.empty_body")><button class="btn btn--primary" on:click=move |_|importing.set(true)>{t("cloud_deploy.import_git")}</button><a class="btn btn--secondary" href="https://developers.cloudflare.com/workers/static-assets/direct-upload/" target="_blank" rel="noopener noreferrer">{t("cloud_deploy.upload_static")}</a></EmptyState>}.into_any()}else{view!{<div data-tour="pages.project-list" data-tour-list="pages" class="fd-project-list" role="list">{items.into_iter().map(|project|{let platform=project.platform;let name=project.name.clone();let url=project.production_url.clone();view!{<article class="fd-project" role="listitem"><button data-tour="pages.project.select" data-tour-choice="" class="fd-project__main" on:click=move |_|selected.set(Some((platform,name.clone())))><span class="fd-project__mark"><Icon name=if platform==DeployPlatform::Pages{"cloud"}else{"code"}/></span><span class="fd-project__identity"><b>{project.name}</b><small>{project.repository.unwrap_or_else(||ts("cloud_deploy.cf_managed"))}</small></span><span class="fd-project__meta"><Badge tone=status_tone(&project.status) text=project.status/><small>{project.branch.unwrap_or_else(||ts("cloud_deploy.no_branch"))}</small></span><span class="fd-project__meta"><small>{platform_label(platform)}</small><strong>{project.modified_on.as_deref().map(fmt_datetime).unwrap_or_else(||ts("cloud_deploy.no_deploy_time"))}</strong></span><Icon name="chevron-right"/></button>{url.map(|href|view!{<a class="btn btn--icon" aria-label=t("cloud_deploy.open_prod_aria") href=href target="_blank" rel="noopener noreferrer"><Icon name="external"/></a>})}</article>}}).collect_view()}</div>}.into_any()}}
                                </div> }.into_any()
                            }
                        })}
                    </Suspense>
                </section>
            }>
                <ImportProject app=app on_close=Callback::new(move |_|{importing.set(false);refresh.update(|v|*v+=1)}) on_created=Callback::new(move |project:DeployProject|{importing.set(false);refresh.update(|v|*v+=1);selected.set(Some((project.platform,project.name)))})/>
            </Show>
        }>
            {move || selected.get().map(|(platform,name)| view! { <ProjectWorkspace app=app platform=platform name=name refresh=refresh on_back=Callback::new(move |_|selected.set(None)) on_deleted=Callback::new(move |_|{selected.set(None);refresh.update(|v|*v+=1)})/> })}
        </Show>
    }
}

#[component]
fn ImportProject(
    app: Ap,
    on_close: Callback<()>,
    on_created: Callback<DeployProject>,
) -> impl IntoView {
    let guidance = crate::onboarding::Tracker::new(app);
    let busy = RwSignal::new(false);
    let step = RwSignal::new(1u8);
    let repo_url = RwSignal::new(String::new());
    let root = RwSignal::new(String::new());
    let inspected = RwSignal::new(None::<RepoInspection>);
    let preflight = RwSignal::new(None::<DeployPreflight>);
    let create_error = RwSignal::new(None::<AppError>);
    let connection_required = RwSignal::new(false);
    let name = RwSignal::new(String::new());
    let platform = RwSignal::new(DeployPlatform::Pages);
    let branch = RwSignal::new(String::new());
    let build = RwSignal::new(String::new());
    let deploy = RwSignal::new(String::new());
    let output = RwSignal::new(String::new());
    let manager = RwSignal::new(String::new());
    let manager_version = RwSignal::new(String::new());
    let node_version = RwSignal::new(String::new());
    let auto_production = RwSignal::new(true);
    let auto_preview = RwSignal::new(true);
    let advanced = RwSignal::new(false);
    let config = move || {
        inspected.get().map(|inspection| ProjectConfig {
            package_manager: (!manager.get().is_empty()).then(|| manager.get()),
            package_manager_version: (!manager_version.get().trim().is_empty())
                .then(|| manager_version.get().trim().to_string()),
            node_version: (!node_version.get().trim().is_empty())
                .then(|| node_version.get().trim().to_string()),
            name: name.get(),
            platform: platform.get(),
            repository: inspection.repository,
            production_branch: branch.get(),
            root_dir: root.get(),
            build_command: build.get(),
            deploy_command: deploy.get(),
            output_dir: output.get(),
            production_deployments: auto_production.get(),
            preview_deployments: auto_preview.get(),
        })
    };
    let inspect = move || {
        let request = PublicRepoRequest {
            url: repo_url.get_untracked(),
            branch: None,
            root_dir: root.get_untracked(),
        };
        run(
            app,
            busy,
            deploy_inspect_public_repo(app.ctx(), request),
            move |value| {
                let suggested = value
                    .repository
                    .name
                    .to_ascii_lowercase()
                    .chars()
                    .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
                    .collect::<String>();
                name.set(suggested.trim_matches('-').into());
                platform.set(value.detection.platform);
                branch.set(value.repository.default_branch.clone());
                build.set(value.detection.build_command.clone());
                deploy.set(value.detection.deploy_command.clone());
                output.set(value.detection.output_dir.clone());
                manager.set(value.detection.package_manager.clone().unwrap_or_default());
                manager_version.set(
                    value
                        .detection
                        .package_manager_version
                        .clone()
                        .unwrap_or_default(),
                );
                node_version.set(
                    value
                        .detection
                        .node_version
                        .clone()
                        .filter(|version| {
                            version
                                .bytes()
                                .all(|byte| byte.is_ascii_digit() || byte == b'.')
                        })
                        .unwrap_or_default(),
                );
                inspected.set(Some(value));
                step.set(2);
            },
        );
    };
    let check = move || {
        let Some(value) = config() else { return };
        run(
            app,
            busy,
            validate_deploy_config(app.ctx(), value),
            move |result| {
                preflight.set(Some(result));
                step.set(3);
            },
        )
    };
    let create = move || {
        let Some(value) = config() else { return };
        if busy.get_untracked() {
            return;
        }
        busy.set(true);
        create_error.set(None);
        leptos::task::spawn_local(async move {
            match guidance
                .action(
                    "pages.created",
                    deploy_create_project(app.ctx(), value),
                    |v| crate::onboarding::confirmed(v.project.platform == DeployPlatform::Pages),
                )
                .await
            {
                Ok(result) => {
                    if let Some(note) = result.note.as_deref() {
                        app.toast(false, note);
                    } else {
                        app.ok(&ts("cloud_deploy.created_toast"));
                    }
                    on_created.run(result.project);
                }
                Err(error) => {
                    let message = error.to_string();
                    connection_required.set(
                        ["8000011", "8000010", "8000124"]
                            .iter()
                            .any(|code| message.contains(code)),
                    );
                    create_error.set(Some(error));
                }
            }
            busy.set(false);
        });
    };
    view! {<section class="fd-import"><div class="fd-work-head"><button class="btn btn--secondary" on:click=move |_|{if step.get_untracked()>1{step.update(|v|*v-=1)}else{on_close.run(())}}><Icon name="chevron-left"/>{t("cloud_deploy.back")}</button><div><h1>{t("cloud_deploy.import_title")}</h1><p>{t("cloud_deploy.import_sub")}</p></div></div><div class="fd-wizard"><nav class="fd-wizard__steps" aria-label=t("cloud_deploy.steps_aria")>{[(1,ts("cloud_deploy.step_repo")),(2,ts("cloud_deploy.step_configure")),(3,ts("cloud_deploy.step_review"))].into_iter().map(|(n,label)|view!{<span data-active=move||(step.get()==n).to_string() data-done=move||(step.get()>n).to_string()><i>{n}</i><b>{label}</b></span>}).collect_view()}</nav>
        <Show when=move||step.get()==1><div class="fd-wizard__body"><div class="fd-import-hero"><div><h2>{t("cloud_deploy.repo_hero_title")}</h2><p>{t("cloud_deploy.repo_hero_body")}</p></div><div class="fd-pipeline" role="img" aria-label=t("cloud_deploy.pipeline_aria")><span>"GitHub"</span><i></i><span>{t("cloud_deploy.detect")}</span><i></i><span>"Cloudflare"</span></div></div><div class="panel panel__body stack"><Field tour="pages.repo-url" label=t("cloud_deploy.url_label") hint=t("cloud_deploy.url_hint")><input class="input input--mono" placeholder="https://github.com/owner/repository" prop:value=move||repo_url.get() on:input=move|event|repo_url.set(event_target_value(&event))/></Field><Field help="pages.build" label=t("cloud_deploy.root_label") hint=t("cloud_deploy.root_hint")><input class="input input--mono" placeholder="apps/web" prop:value=move||root.get() on:input=move|event|root.set(event_target_value(&event))/></Field><div class="inline-note"><Icon name="lock"/><p>{t("cloud_deploy.security_note")}</p></div><button data-tour="pages.inspect" class="btn btn--primary" disabled=move||busy.get()||repo_url.get().trim().is_empty() class:is-busy=move||busy.get() on:click=move |_|inspect()>{t("cloud_deploy.inspect_btn")}</button></div></div></Show>
        <Show when=move||step.get()==2>{move||inspected.get().map(|inspection|{let detection=inspection.detection;view!{<div class="fd-wizard__body"><section data-tour="pages.detected-config" class="fd-detection"><div class="fd-detection__mark"><Icon name="code"/></div><div><span>{t("cloud_deploy.detected_config")}</span><h2>{detection.framework.clone()}</h2><p>{detection.evidence.join(" ")}</p></div><Badge tone=if detection.compatible{"ok"}else{"warn"} text=Signal::derive(move || if detection.compatible{ts("cloud_deploy.compatible")}else{ts("cloud_deploy.needs_work")})/></section>{detection.warnings.into_iter().map(|warning|view!{<div class="inline-note inline-note--warn"><Icon name="alert"/><p>{warning}</p></div>}).collect_view()}<div class="panel panel__body stack"><div class="form-grid"><Show when=move || !manager.get().is_empty()><Field label=t("cloud_deploy.pkg_manager") hint=t("cloud_deploy.pkg_manager_hint")><select class="select" prop:value=move || manager.get() on:change=move |event| { let next=event_target_value(&event); let previous=manager.get_untracked(); build.update(|command| { let prefix=format!("{previous} run "); if let Some(script)=command.strip_prefix(&prefix) { *command=format!("{next} run {script}"); } }); manager_version.set(if next=="yarn" { inspected.get_untracked().and_then(|inspection| inspection.detection.package_manager_version).unwrap_or_else(|| "1.22.22".into()) } else { String::new() }); manager.set(next); }><option value="npm">"npm"</option><option value="yarn">"Yarn"</option><option value="pnpm">"pnpm"</option><option value="bun">"Bun"</option></select></Field></Show><Field tour="pages.detected-config" label=t("cloud_deploy.project_name")><input class="input input--mono" prop:value=move||name.get() on:input=move|event|name.set(event_target_value(&event).to_ascii_lowercase())/></Field><Field label=t("cloud_deploy.platform")><select class="select" on:change=move|event|platform.set(if event_target_value(&event)=="workers"{DeployPlatform::Workers}else{DeployPlatform::Pages})><option value="pages" selected=move||platform.get()==DeployPlatform::Pages>"Pages"</option><option value="workers" selected=move||platform.get()==DeployPlatform::Workers>"Workers"</option></select></Field><Field help="pages.build" label=t("cloud_deploy.prod_branch")><input class="input input--mono" prop:value=move||branch.get() on:input=move|event|branch.set(event_target_value(&event))/></Field><Field help="pages.build" label=t("cloud_deploy.output_dir")><input class="input input--mono" prop:value=move||output.get() on:input=move|event|output.set(event_target_value(&event))/></Field><Field help="pages.build" label=t("cloud_deploy.build_cmd") class="span-2"><input class="input input--mono" prop:value=move||build.get() on:input=move|event|build.set(event_target_value(&event))/></Field></div><details class="fd-advanced" open=move||advanced.get() on:toggle=move|event|advanced.set(event_target_checked(&event))><summary>{t("cloud_deploy.advanced")}</summary><div class="stack"><Field label=t("cloud_deploy.pkg_version") hint=t("cloud_deploy.pkg_version_hint")><input class="input" prop:value=move || manager_version.get() on:input=move |event| manager_version.set(event_target_value(&event))/></Field><Field help="pages.build" label=t("cloud_deploy.node_version") hint=t("cloud_deploy.node_version_hint")><input class="input" prop:value=move || node_version.get() on:input=move |event| node_version.set(event_target_value(&event))/></Field><Field help="pages.build" label=t("cloud_deploy.deploy_cmd") hint=t("cloud_deploy.deploy_cmd_hint")><input class="input input--mono" prop:value=move||deploy.get() on:input=move|event|deploy.set(event_target_value(&event))/></Field><label class="check"><input type="checkbox" prop:checked=move||auto_production.get() on:change=move|event|auto_production.set(event_target_checked(&event))/>{t("cloud_deploy.auto_production")}</label><label class="check"><input type="checkbox" prop:checked=move||auto_preview.get() on:change=move|event|auto_preview.set(event_target_checked(&event))/>{t("cloud_deploy.auto_preview")}</label></div></details><div class="fd-publish-note"><Icon name="globe"/><p>{t("cloud_deploy.publish_note")}</p></div><button data-tour="pages.review" class="btn btn--primary" disabled=move||busy.get()||!detection.compatible class:is-busy=move||busy.get() on:click=move |_|check()>{t("cloud_deploy.review_btn")}</button></div></div>}})}</Show>
        <Show when=move || step.get() == 3>
            {move || preflight.get().map(|result| {
                let valid = result.valid;
                view! {
                    <div class="fd-wizard__body">
                        <section><h2>{t("cloud_deploy.deploy_review")}</h2></section>
                        <div data-tour="pages.preflight" class="fd-review">
                            {result.checks.into_iter().map(|(label, value)| view! {
                                <div><span>{label}</span><b>{value}</b></div>
                            }).collect_view()}
                        </div>
                        {result.blockers.into_iter().map(|message| view! {
                            <div class="inline-note inline-note--warn"><Icon name="alert"/><p>{message}</p></div>
                        }).collect_view()}
                        {result.warnings.into_iter().map(|message| view! {
                            <div class="inline-note"><Icon name="info"/><p>{message}</p></div>
                        }).collect_view()}
                        {move || create_error.get().map(|error| view! {
                            <div class="inline-note inline-note--warn" role="alert"><Icon name="alert"/><p>{error.text()}</p></div>
                        })}
                        <Show when=move || connection_required.get()>
                            <div class="fd-git-auth-panel">
                                <div class="fd-git-auth-header">
                                    <Icon name="link"/>
                                    <div>
                                        <b>{t("cloud_deploy.connect_github")}</b>
                                        <p class="muted">{t("cloud_deploy.connect_github_body")}</p>
                                    </div>
                                </div>
                                <ol class="fd-git-auth-steps">
                                    <li>
                                        <span class="fd-git-auth-step-num">"1"</span>
                                        <div>
                                            <b>{t("cloud_deploy.git_step1_title")}</b>
                                            <p>{t("cloud_deploy.git_step1_body")}</p>
                                        </div>
                                    </li>
                                    <li>
                                        <span class="fd-git-auth-step-num">"2"</span>
                                        <div>
                                            <b>{t("cloud_deploy.git_step2_title")}</b>
                                            <p>{t("cloud_deploy.git_step2_body")}</p>
                                        </div>
                                    </li>
                                    <li>
                                        <span class="fd-git-auth-step-num">"3"</span>
                                        <div>
                                            <b>{t("cloud_deploy.git_step3_title")}</b>
                                            <p>{t("cloud_deploy.git_step3_body")}</p>
                                        </div>
                                    </li>
                                    <li>
                                        <span class="fd-git-auth-step-num">"4"</span>
                                        <div>
                                            <b>{t("cloud_deploy.git_step4_title")}</b>
                                            <p>{t("cloud_deploy.git_step4_body")}</p>
                                        </div>
                                    </li>
                                </ol>
                                <div class="actions fd-git-auth-actions">
                                    <a data-tour="pages.git.authorize" class="btn btn--primary" href="https://dash.cloudflare.com/?to=/:account/workers-and-pages" target="_blank" rel="noopener noreferrer">
                                        <Icon name="external" small=true/>{t("cloud_deploy.setup_github")}
                                    </a>
                                    <button class="btn btn--secondary" disabled=move || busy.get() on:click=move |_| create()>
                                        <Icon name="refresh" small=true/>{t("cloud_deploy.retry_deploy")}
                                    </button>
                                </div>
                                <p class="hint muted">{t("cloud_deploy.git_auth_note")}</p>
                            </div>
                        </Show>
                        <button data-tour="pages.deploy" data-guide-blocker=move||if connection_required.get(){"setup.pages-git"}else{""} class="btn btn--primary btn--xl" disabled=move || busy.get() || !valid class:is-busy=move || busy.get() on:click=move |_| create()>
                            <Icon name="rocket"/>{t("cloud_deploy.deploy_btn")}
                        </button>
                    </div>
                }
            })}
        </Show>
    </div></section>}
}

#[component]
fn DeleteProjectButton(
    app: Ap,
    platform: DeployPlatform,
    project: String,
    on_deleted: Callback<()>,
) -> impl IntoView {
    let project = StoredValue::new(project);
    let open = RwSignal::new(false);
    let busy = RwSignal::new(false);
    let confirmation = RwSignal::new(String::new());
    view! {
        <button class="btn btn--danger" on:click=move |_| { confirmation.set(String::new()); open.set(true); }>{t("cloud_deploy.delete_btn")}</button>
        <Confirm open=open title=t("cloud_deploy.delete_title") confirm=t("cloud_deploy.delete_confirm") danger=true pending=Signal::derive(move || busy.get()) on_confirm=Callback::new(move |_| {
            run(app, busy, deploy_delete_project(app.ctx(), platform, project.get_value(), confirmation.get_untracked()), move |_| {
                open.set(false);
                app.ok(&ts("cloud_deploy.deleted_toast"));
                on_deleted.run(());
            });
        })>
            <p>{tx!("cloud_deploy.delete_body", platform=platform_label(platform), name=project.get_value())}</p>
            <Field label=t("cloud_deploy.type_name_label")>
                <input class="input input--mono" autocomplete="off" prop:value=move || confirmation.get() on:input=move |event| confirmation.set(event_target_value(&event))/>
            </Field>
            <p class="muted">{tx!("cloud_deploy.expected_name", name=project.get_value())}</p>
        </Confirm>
    }
}

#[component]
fn ProjectWorkspace(
    app: Ap,
    platform: DeployPlatform,
    name: String,
    refresh: RwSignal<u32>,
    on_back: Callback<()>,
    on_deleted: Callback<()>,
) -> impl IntoView {
    let guidance = crate::onboarding::Tracker::new(app);
    let reload = RwSignal::new(0u32);
    let tab = RwSignal::new(String::from("build"));
    let settings_tab = RwSignal::new(String::from("git"));
    let key_name = name.clone();
    let detail = Resource::new(
        move || (app.account().get(), reload.get(), key_name.clone()),
        move |(_, _, project)| {
            guidance.observe(
                "pages.domain",
                guidance.observe(
                    "pages.deployed",
                    fetch_deploy_project(app.ctx(), platform, project),
                    |value| {
                        crate::onboarding::confirmed(
                            value.project.platform == crate::cloud_deploy::DeployPlatform::Pages
                                && value
                                    .deployments
                                    .iter()
                                    .any(|v| v.live && v.status == "success"),
                        )
                    },
                ),
                |value| {
                    crate::onboarding::confirmed(
                        value.project.platform == DeployPlatform::Pages
                            && value.domains.iter().any(|d| d.status == "active"),
                    )
                },
            )
        },
    );
    crate::guidance_snapshot!(guidance, detail, "pages.deployed", |value| {
        crate::onboarding::confirmed(
            value.project.platform == crate::cloud_deploy::DeployPlatform::Pages
                && value
                    .deployments
                    .iter()
                    .any(|v| v.live && v.status == "success"),
        )
    });
    crate::guidance_snapshot!(guidance, detail, "pages.domain", |value| {
        crate::onboarding::confirmed(
            value.project.platform == DeployPlatform::Pages
                && value.domains.iter().any(|d| d.status == "active"),
        )
    });
    view! {<section data-tour="pages.project-list" class="fd-workspace"><div class="fd-work-head"><button class="btn btn--secondary" on:click=move |_|on_back.run(())><Icon name="chevron-left"/>{t("cloud_deploy.projects_back")}</button><div class="fd-work-head__identity"><span class="fd-project__mark"><Icon name=if platform==DeployPlatform::Pages{"cloud"}else{"code"}/></span><div><h1>{name.clone()}</h1><p>{platform_label(platform)}" "{t("cloud_deploy.project_on_account")}</p></div></div><DeleteProjectButton app=app platform=platform project=name.clone() on_deleted=on_deleted/><button class="btn btn--icon" aria-label=t("cloud_deploy.refresh_project_aria") on:click=move |_|reload.update(|v|*v+=1)><Icon name="refresh"/></button></div><nav data-tour="pages.project.tabs" class="tabs fd-tabs" aria-label=t("cloud_deploy.tabs_aria")>{[("build",ts("cloud_deploy.tab_build")),("overview",ts("cloud_deploy.tab_overview")),("deployments",ts("cloud_deploy.tab_deployments")),("settings",ts("cloud_deploy.tab_settings"))].into_iter().map(|(key,label)|view!{<button data-tour=match key {"overview"=>"pages.tab.overview","deployments"=>"pages.tab.deployments","settings"=>"pages.tab.settings",_=>""} class="tab" aria-pressed=move||(tab.get()==key).to_string() on:click=move |_|tab.set(key.into())>{label}</button>}).collect_view()}</nav><Suspense fallback=move||view!{<SkeletonRows n=8/>}>{move||detail.get().map(|result|match result{Err(error)=>view!{<ErrorState err=error on_retry=Callback::new(move |_|detail.refetch())/>}.into_any(),Ok(data)=>{let project_name=name.clone();match tab.get().as_str(){"build"=>view!{<BuildView app=app platform=platform project=project_name/>}.into_any(),"deployments"=>view!{<DeploymentsView app=app platform=platform project=project_name data=data reload=reload/>}.into_any(),"settings"=>view!{<SettingsView app=app platform=platform project=project_name data=data reload=reload selected=settings_tab on_deleted=on_deleted/>}.into_any(),_=>view!{<OverviewView data=data on_deployments=Callback::new(move |_|tab.set("deployments".into())) on_settings=Callback::new(move |_|tab.set("settings".into()))/>}.into_any()}}})}</Suspense></section>}
}

#[component]
fn BuildView(app: Ap, platform: DeployPlatform, project: String) -> impl IntoView {
    let guidance = crate::onboarding::Tracker::new(app);
    let project = StoredValue::new(project);
    let account = app.account().get_untracked();
    let tick = RwSignal::new(0u32);
    let following = RwSignal::new(true);
    let busy = RwSignal::new(false);
    let query = RwSignal::new(String::new());
    let visible_detail = RwSignal::new(None::<DeployProjectDetail>);
    let visible_logs = RwSignal::new(None::<DeployLog>);
    let refresh_error = RwSignal::new(None::<AppError>);
    let account = StoredValue::new(account);
    let updating = RwSignal::new(false);
    Effect::new(move |_| {
        let generation = tick.get();
        let current_account = app.account().get();
        if Some(current_account) != account.try_get_value() {
            return;
        }
        updating.set(true);
        leptos::task::spawn_local(async move {
            let result = guidance
                .observe(
                    "pages.domain",
                    guidance.observe(
                        "pages.deployed",
                        fetch_deploy_project(app.ctx(), platform, project.get_value()),
                        |value| {
                            crate::onboarding::confirmed(
                                value.project.platform
                                    == crate::cloud_deploy::DeployPlatform::Pages
                                    && value
                                        .deployments
                                        .iter()
                                        .any(|v| v.live && v.status == "success"),
                            )
                        },
                    ),
                    |value| {
                        crate::onboarding::confirmed(
                            value.project.platform == DeployPlatform::Pages
                                && value.domains.iter().any(|d| d.status == "active"),
                        )
                    },
                )
                .await;
            let still_current = move || {
                tick.try_get_untracked() == Some(generation)
                    && app.account().try_get_untracked().as_ref()
                        == account.try_get_value().as_ref()
            };
            if !still_current() {
                return;
            }
            match result {
                Ok(value) => {
                    let deployment_id = value
                        .deployments
                        .first()
                        .map(|deployment| deployment.id.clone());
                    if visible_detail.get_untracked().as_ref() != Some(&value) {
                        visible_detail.set(Some(value));
                    }
                    refresh_error.set(None);
                    if let Some(id) = deployment_id {
                        let result =
                            deploy_logs(app.ctx(), platform, project.get_value(), id, None).await;
                        if !still_current() {
                            return;
                        }
                        match result {
                            Ok(value) => {
                                if visible_logs.get_untracked().as_ref() != Some(&value) {
                                    visible_logs.set(Some(value));
                                }
                            }
                            Err(error) => refresh_error.set(Some(error)),
                        }
                    }
                }
                Err(error) => refresh_error.set(Some(error)),
            }
            updating.set(false);
        });
    });
    Effect::new(move |_| {
        let generation = tick.get();
        if following.get() && !updating.get() {
            later(5_000, move || {
                if tick.try_get_untracked() == Some(generation)
                    && following.try_get_untracked() == Some(true)
                    && app.account().try_get_untracked().as_ref()
                        == account.try_get_value().as_ref()
                {
                    tick.update(|value| *value += 1);
                }
            });
        }
    });
    view! {
        <section data-tour="pages.build-logs" class="stack">
            <div class="fd-section-head">
                <div><h2>{t("cloud_deploy.latest_build")}</h2><p>{t("cloud_deploy.latest_build_sub")}</p></div>
                <div class="actions">
                    <button class="btn btn--secondary" on:click=move |_| following.update(|value| *value = !*value)>
                        {move || if following.get() { t("cloud_deploy.pause_updates") } else { t("cloud_deploy.resume_updates") }}
                    </button>
                    <button class="btn btn--secondary" disabled=move || updating.get() on:click=move |_| tick.update(|value| *value += 1)>{t("cloud_deploy.refresh")}</button>
                </div>
            </div>
            {move || refresh_error.get().map(|error| view! {
                <div class="inline-note inline-note--warn" role="status"><p>{error.text()}</p><button class="btn btn--secondary" on:click=move |_| tick.update(|value| *value += 1)>{t("cloud_deploy.retry_update")}</button></div>
            })}
            <Show when=move || visible_detail.get().is_some() fallback=move || view! { <SkeletonRows n=3/> }>
                {move || visible_detail.get().map(|value| match value.deployments.first().cloned() {
                        None => view! {
                            <div class="panel panel__body stack">
                                <h3>{t("cloud_deploy.no_build")}</h3>
                                <p>{t("cloud_deploy.no_build_body")}</p>
                                <Show when=move || platform == DeployPlatform::Pages>
                                    <button class="btn btn--primary" disabled=move || busy.get() on:click=move |_| {
                                        run(app, busy, deploy_start_initial_build(app.ctx(), project.get_value()), move |_| tick.update(|value| *value += 1));
                                    }>{t("cloud_deploy.start_build")}</button>
                                </Show>
                            </div>
                        }.into_any(),
                        Some(deployment) => {
                            let retry = deployment.clone();
                            view! {
                                <div class="panel panel__body stack">
                                    <div class="row"><Badge tone=status_tone(&deployment.status) text=move || deployment.status.clone()/><b>{deployment.commit.message.clone().unwrap_or_else(|| ts("cloud_deploy.commit_fallback"))}</b></div>
                                    <p class="mono">{deployment.commit.branch.clone().unwrap_or(deployment.environment.clone())}" · "{deployment.id.clone()}</p>
                                    <div class="fd-settings-list">
                                        {deployment.stages.clone().into_iter().map(|(stage, status)| {
                                            let label = match stage.as_str() {
                                            "queued" => ts("cloud_deploy.stage_queued"),
                                            "initialize" => ts("cloud_deploy.stage_initialize"),
                                            "clone_repo" => ts("cloud_deploy.stage_clone"),
                                            "build" => ts("cloud_deploy.stage_build"),
                                            "deploy" => ts("cloud_deploy.stage_deploy"),
                                            _ => stage.clone(),
                                        };
                                            view! { <div><b>{label}</b><Badge tone=status_tone(&status) text=move || status.clone()/></div> }
                                        }).collect_view()}
                                    </div>
                                    <div class="actions">
                                        {deployment.url.clone().map(|url| view! { <a class="btn btn--secondary" href=url target="_blank" rel="noopener noreferrer">{t("cloud_deploy.open_deployment")}</a> })}
                                        {deployment.can_retry.then(move || view! {
                                            <button class="btn btn--primary" disabled=move || busy.get() on:click=move |_| {
                                                run(app, busy, deploy_run_action(app.ctx(), platform, project.get_value(), retry.id.clone(), DeploymentAction::Retry, retry.version_id.clone()), move |_| tick.update(|value| *value += 1));
                                            }>{t("cloud_deploy.retry_build")}</button>
                                        })}
                                    </div>
                                </div>
                            }.into_any()
                        }
                })}
            </Show>
            <div class="search"><Icon name="search"/><input class="input" aria-label=t("cloud_deploy.search_logs_aria") placeholder=ts("cloud_deploy.search_logs_ph") on:input=move |event| query.set(event_target_value(&event))/></div>
            <CopyButton text=Signal::derive(move || visible_logs.get().map(|value| value.lines.join("\n")).unwrap_or_default()) label=t("cloud_deploy.copy_logs")/>
            <Show when=move || visible_logs.get().is_none()>
                <p class="muted">{t("cloud_deploy.waiting_logs")}</p>
            </Show>
            <div class="fd-log" role="log" aria-live="off">
                <For
                    each=move || {
                        let filter = query.get().to_ascii_lowercase();
                        visible_logs.get().map(|value| value.lines).unwrap_or_default().into_iter().enumerate()
                            .filter(|(_, line)| filter.is_empty() || line.to_ascii_lowercase().contains(&filter))
                            .collect::<Vec<_>>()
                    }
                    key=|(index, line)| (*index, line.clone())
                    children=|(_, line)| view! { <div>{line}</div> }
                />
            </div>
            <Show when=move || visible_logs.get().is_some_and(|value| value.truncated)>
                <p class="muted">{t("cloud_deploy.truncated_logs")}</p>
            </Show>
        </section>
    }
}

#[component]
fn OverviewView(
    data: DeployProjectDetail,
    on_deployments: Callback<()>,
    on_settings: Callback<()>,
) -> impl IntoView {
    let latest = data.deployments.first().cloned();
    let url = data.project.production_url.clone();
    let copy = url.clone().unwrap_or_default();
    view! {<div data-tour="pages.deploy-status" class="fd-overview"><section class="fd-hero panel"><div><span class="fd-eyebrow">{t("cloud_deploy.production_eyebrow")}</span><h2>{data.project.name.clone()}</h2><p>{data.project.repository.clone().unwrap_or_else(||ts("cloud_deploy.cf_direct"))}</p><div class="actions">{url.map(|href|view!{<a class="btn btn--primary" href=href target="_blank" rel="noopener noreferrer"><Icon name="external"/>{t("cloud_deploy.visit_site")}</a>})}<CopyButton text=Signal::derive(move||copy.clone()) label=t("cloud_deploy.copy_url")/></div></div><div class="fd-live-orbit" aria-hidden="true"><span></span><i></i><b></b></div></section><div class="fd-metrics"><article><span>{t("cloud_deploy.live_state")}</span><strong>{data.project.status.clone()}</strong><small>{t("cloud_deploy.provider_reported")}</small></article><article><span>{t("cloud_deploy.last_deployment")}</span><strong>{latest.as_ref().and_then(|d|d.created_on.as_deref()).map(fmt_datetime).unwrap_or_else(||ts("cloud_deploy.unavailable"))}</strong><small>{latest.as_ref().map(|d|elapsed(d.duration_ms)).unwrap_or_else(||ts("cloud_deploy.no_duration"))}</small></article><article><span>{t("cloud_deploy.source")}</span><strong>{data.project.repository.unwrap_or_else(||ts("cloud_deploy.direct_unknown"))}</strong><small>{data.project.branch.unwrap_or_else(||ts("cloud_deploy.no_git_branch"))}</small></article></div><div class="fd-overview-grid"><section><div class="fd-section-head"><div><h2>{t("cloud_deploy.recent_deployments")}</h2><p>{t("cloud_deploy.deployments_note")}</p></div><button class="btn btn--secondary" on:click=move |_|on_deployments.run(())>{t("cloud_deploy.see_deployments")}</button></div><div class="fd-mini-list">{data.deployments.into_iter().take(4).map(|deployment|view!{<article><span class="fd-status-dot" data-tone=status_tone(&deployment.status)></span><div><b>{deployment.commit.message.unwrap_or_else(||tx!("cloud_deploy.deployment_id", short_id=deployment.id.chars().take(8).collect::<String>()))}</b><small>{deployment.commit.branch.unwrap_or_else(||deployment.environment.clone())}</small></div><Badge tone=status_tone(&deployment.status) text=deployment.status/><time>{deployment.created_on.as_deref().map(fmt_datetime).unwrap_or_else(||"—".into())}</time></article>}).collect_view()}</div></section><aside class="panel panel__body stack"><h2>{t("cloud_deploy.project_config")}</h2><dl class="kv"><dt>{t("cloud_deploy.platform")}</dt><dd>{platform_label(data.project.platform)}</dd><dt>{t("cloud_deploy.nav_domains")}</dt><dd>{data.domains.len()}</dd><dt>{t("cloud_deploy.nav_bindings")}</dt><dd>{data.bindings.len()}</dd><dt>{t("cloud_deploy.nav_hooks")}</dt><dd>{data.hooks.len()}</dd></dl><p class="muted">{data.usage_note}</p><button class="btn btn--secondary" on:click=move |_|on_settings.run(())>{t("cloud_deploy.open_settings")}</button></aside></div></div>}
}

#[component]
fn DeploymentsView(
    app: Ap,
    platform: DeployPlatform,
    project: String,
    data: DeployProjectDetail,
    reload: RwSignal<u32>,
) -> impl IntoView {
    let project = StoredValue::new(project);
    let busy = RwSignal::new(false);
    let logs_open = RwSignal::new(false);
    let logs_loading = RwSignal::new(false);
    let selected = RwSignal::new(None::<Deployment>);
    let logs = RwSignal::new(None::<Result<DeployLog, AppError>>);
    let search = RwSignal::new(String::new());
    let auto_scroll = RwSignal::new(true);
    let open_logs = move |deployment: Deployment| {
        selected.set(Some(deployment.clone()));
        logs.set(None);
        logs_open.set(true);
        logs_loading.set(true);
        let name = project.get_value();
        leptos::task::spawn_local(async move {
            logs.set(Some(
                deploy_logs(app.ctx(), platform, name, deployment.id, None).await,
            ));
            logs_loading.set(false);
        })
    };
    view! {<div data-tour="pages.deployments" class="fd-deployments"><div class="fd-section-head"><div><h2>{t("cloud_deploy.deployments_title")}</h2><p>{t("cloud_deploy.deployments_sub")}</p></div></div><div class="fd-deployment-list">{data.deployments.into_iter().map(|deployment|{let inspect=deployment.clone();let retry=deployment.clone();let rollback=deployment.clone();let cancel=deployment.clone();view!{<article class="fd-deployment"><span class="fd-status-dot" data-tone=status_tone(&deployment.status)></span><div class="fd-deployment__identity"><div class="row"><b>{deployment.commit.message.clone().unwrap_or_else(||tx!("cloud_deploy.env_deployment", environment=deployment.environment.clone()))}</b>{deployment.live.then(||view!{<Badge tone="ok" text=t("cloud_deploy.live_badge")/>})}</div><small class="mono">{deployment.commit.hash.clone().map(|sha|sha.chars().take(8).collect::<String>()).unwrap_or_else(||deployment.id.chars().take(12).collect::<String>())}" · "{deployment.commit.branch.clone().unwrap_or_else(||deployment.environment.clone())}</small></div><div class="fd-deployment__time"><b>{elapsed(deployment.duration_ms)}</b><small>{deployment.created_on.as_deref().map(fmt_datetime).unwrap_or_else(||"—".into())}</small></div><Badge tone=status_tone(&deployment.status) text=Signal::derive(move || deployment.outcome.clone().unwrap_or_else(||deployment.status.clone()))/><div class="actions"><button class="btn btn--secondary btn--sm" on:click=move |_|open_logs(inspect.clone())>{t("cloud_deploy.view_logs")}</button>{deployment.can_cancel.then(||{let item=cancel.clone();view!{<button class="btn btn--secondary btn--sm" disabled=move||busy.get() on:click=move |_|{let id=item.id.clone();let name=project.get_value();run(app,busy,deploy_run_action(app.ctx(),platform,name,id,DeploymentAction::Cancel,item.version_id.clone()),move|_|reload.update(|v|*v+=1))}>{t("cloud_deploy.cancel")}</button>}})}{deployment.can_retry.then(||{let item=retry.clone();view!{<button class="btn btn--secondary btn--sm" disabled=move||busy.get() on:click=move |_|{let id=item.id.clone();let name=project.get_value();run(app,busy,deploy_run_action(app.ctx(),platform,name,id,DeploymentAction::Retry,item.version_id.clone()),move|_|reload.update(|v|*v+=1))}>{t("cloud_deploy.retry")}</button>}})}{deployment.can_rollback.then(||{let item=rollback.clone();view!{<button class="btn btn--danger btn--sm" disabled=move||busy.get() on:click=move |_|{let id=item.id.clone();let name=project.get_value();run(app,busy,deploy_run_action(app.ctx(),platform,name,id,DeploymentAction::Rollback,item.version_id.clone()),move|_|reload.update(|v|*v+=1))}>{t("cloud_deploy.rollback")}</button>}})}</div></article>}}).collect_view()}</div><Drawer open=logs_open title=Signal::derive(move||selected.get().map(|d|tx!("cloud_deploy.deployment_id", short_id=d.id.chars().take(8).collect::<String>())).unwrap_or_else(||ts("cloud_deploy.logs_drawer_fallback"))) wide=true><div class="fd-log-tools"><div class="search"><Icon name="search"/><input class="input" placeholder=ts("cloud_deploy.find_in_logs") on:input=move|event|search.set(event_target_value(&event))/></div><label class="check"><input type="checkbox" prop:checked=move||auto_scroll.get() on:change=move|event|auto_scroll.set(event_target_checked(&event))/>{t("cloud_deploy.auto_scroll")}</label>{move||logs.get().and_then(Result::ok).map(|value|{let text=value.lines.join("\n");view!{<CopyButton text=Signal::derive(move||text.clone()) label=t("cloud_deploy.copy_redacted")/>}})}</div><Show when=move||logs_loading.get() fallback=move||logs.get().map(|result|match result{Err(error)=>view!{<ErrorState err=error/>}.into_any(),Ok(value)=>{let query=search.get().to_ascii_lowercase();let lines=value.lines.into_iter().filter(|line|query.is_empty()||line.to_ascii_lowercase().contains(&query)).collect::<Vec<_>>();view!{<div class="fd-log" role="log" aria-live="polite">{lines.into_iter().map(|line|view!{<div>{line}</div>}).collect_view()}</div>{value.truncated.then(||view!{<p class="muted">{t("cloud_deploy.logs_truncated")}</p>})}}.into_any()}})><SkeletonRows n=8/></Show></Drawer></div>}
}

#[component]
fn SettingsView(
    app: Ap,
    platform: DeployPlatform,
    project: String,
    data: DeployProjectDetail,
    reload: RwSignal<u32>,
    selected: RwSignal<String>,
    on_deleted: Callback<()>,
) -> impl IntoView {
    let guidance = crate::onboarding::Tracker::new(app);
    let project = StoredValue::new(project);
    let busy = RwSignal::new(false);
    let domain = RwSignal::new(String::new());
    let variable_name = RwSignal::new(String::new());
    let variable_value = RwSignal::new(String::new());
    let variable_env = RwSignal::new(String::from("production"));
    let variable_secret = RwSignal::new(true);
    let hook_name = RwSignal::new(String::new());
    let hook_branch = RwSignal::new(data.project.branch.clone().unwrap_or_else(|| "main".into()));
    let delete_open = RwSignal::new(false);
    let confirmation = RwSignal::new(String::new());
    view! {<div class="fd-settings"><nav class="fd-settings-nav" aria-label=t("cloud_deploy.settings_nav_aria")>{[("git",ts("cloud_deploy.nav_git")),("environment",ts("cloud_deploy.nav_env")),("domains",ts("cloud_deploy.nav_domains")),("bindings",ts("cloud_deploy.nav_bindings")),("hooks",ts("cloud_deploy.nav_hooks")),("danger",ts("cloud_deploy.nav_danger"))].into_iter().map(|(key,label)|view!{<button data-tour=if key=="domains"{"pages.tab.domains"}else{""} data-active=move||(selected.get()==key).to_string() on:click=move |_|selected.set(key.into())>{label}</button>}).collect_view()}</nav><div class="fd-settings-main"><Show when=move||selected.get()=="git"><section class="stack"><div class="fd-section-head"><div><h2>{t("cloud_deploy.git_title")}</h2><p>{t("cloud_deploy.git_sub")}</p></div></div><dl class="fd-settings-list"><div><dt>{t("cloud_deploy.git_repo")}</dt><dd>{data.project.repository.clone().unwrap_or_else(||ts("cloud_deploy.git_repo_none"))}</dd></div><div><dt>{t("cloud_deploy.git_prod_branch")}</dt><dd>{data.project.branch.clone().unwrap_or_else(||ts("cloud_deploy.git_branch_none"))}</dd></div><div><dt>{t("cloud_deploy.git_auto")}</dt><dd>{if data.project.git_connected{ts("cloud_deploy.git_connected")}else{ts("cloud_deploy.git_none")}}</dd></div></dl><div class="inline-note"><Icon name="info"/><p>{t("cloud_deploy.git_note")}</p></div><a class="btn btn--secondary" href="https://dash.cloudflare.com/?to=/:account/workers-and-pages" target="_blank" rel="noopener noreferrer"><Icon name="external"/>{t("cloud_deploy.git_open")}</a></section></Show>
    <Show when=move||selected.get()=="environment"><section class="stack"><div class="fd-section-head"><div><h2>{t("cloud_deploy.env_title")}</h2><crate::onboarding::HelpTrigger topic="pages.settings"/><p>{t("cloud_deploy.env_sub")}</p></div></div>{if data.environment_capability.available{view!{<div class="fd-settings-list">{data.variables.clone().into_iter().map(|variable|view!{<div><dt><code>{variable.name}</code></dt><dd><Badge tone=if variable.secret{"warn"}else{"neutral"} text=Signal::derive({let s=variable.secret; move || if s{ts("cloud_deploy.var_type_secret")}else{ts("cloud_deploy.var_type_plain")}})/><span>{variable.environment}</span><span>{variable.value.unwrap_or_else(||"••••••••".into())}</span></dd></div>}).collect_view()}</div><div class="panel panel__body stack"><div class="form-grid"><Field label=t("cloud_deploy.var_name")><input class="input input--mono" prop:value=move||variable_name.get() on:input=move|event|variable_name.set(event_target_value(&event).to_ascii_uppercase())/></Field><Field help="pages.settings" label=t("cloud_deploy.var_env")><select class="select" on:change=move|event|variable_env.set(event_target_value(&event))><option value="production">{t("cloud_deploy.var_production")}</option><option value="preview">{t("cloud_deploy.var_preview")}</option></select></Field><Field help="pages.settings" label=t("cloud_deploy.var_value") class="span-2"><input class="input input--mono" type=move||if variable_secret.get(){"password"}else{"text"} autocomplete="new-password" prop:value=move||variable_value.get() on:input=move|event|variable_value.set(event_target_value(&event))/></Field></div><label class="check"><input type="checkbox" prop:checked=move||variable_secret.get() on:change=move|event|variable_secret.set(event_target_checked(&event))/>{t("cloud_deploy.var_secret")}</label><button class="btn btn--primary" disabled=move||busy.get()||variable_name.get().is_empty()||variable_value.get().is_empty() on:click=move |_|{let input=VariableInput{name:variable_name.get_untracked(),value:variable_value.get_untracked(),environment:variable_env.get_untracked(),secret:variable_secret.get_untracked()};let name=project.get_value();run(app,busy,deploy_save_variable(app.ctx(),platform,name,input),move |_|{variable_value.set(String::new());reload.update(|v|*v+=1);app.ok(&ts("cloud_deploy.var_saved"))})}>{t("cloud_deploy.save_var")}</button></div>}.into_any()}else{view!{<CapabilityNote value=data.environment_capability.clone()/>}.into_any()}}</section></Show>
    <Show when=move||selected.get()=="domains"><section class="stack"><div class="fd-section-head"><div><h2>{t("cloud_deploy.domains_title")}</h2><crate::onboarding::HelpTrigger topic="pages.domain"/><p>{t("cloud_deploy.domains_sub")}</p></div></div>{if data.domain_capability.available{view!{<div data-tour="pages.domain.status" class="fd-settings-list">{data.domains.clone().into_iter().map(|item|{let remove=item.name.clone();view!{<div><dt><b>{item.name}</b><small>{item.error.unwrap_or_else(||item.validation_status.unwrap_or_else(||ts("cloud_deploy.domain_validation")))}</small></dt><dd><Badge tone=status_tone(&item.status) text=move || item.status.clone()/><button class="btn btn--danger btn--sm" disabled=move||busy.get() on:click=move |_|{let name=project.get_value();let value=remove.clone();run(app,busy,deploy_remove_domain(app.ctx(),platform,name,value),move |_|reload.update(|v|*v+=1))}>{t("cloud_deploy.domain_remove")}</button></dd></div>}}).collect_view()}</div><div class="panel panel__body row fd-add-row"><Field help="pages.domain" tour="pages.domain.name" label=t("cloud_deploy.domain_label")><input class="input input--mono" placeholder="app.example.com" prop:value=move||domain.get() on:input=move|event|domain.set(event_target_value(&event))/></Field><button data-tour="pages.domain.save" class="btn btn--primary" disabled=move||busy.get()||domain.get().is_empty() on:click=move |_|{let input=DomainInput{name:domain.get_untracked()};let name=project.get_value();run(app,busy,guidance.action("pages.domain.added",deploy_add_domain(app.ctx(),platform,name,input), |_|crate::onboarding::state::TaskState::Satisfied),move |_|{domain.set(String::new());reload.update(|v|*v+=1)})}>{t("cloud_deploy.domain_add")}</button></div>}.into_any()}else{view!{<CapabilityNote value=data.domain_capability.clone()/>}.into_any()}}</section></Show>
    <Show when=move||selected.get()=="bindings"><section class="stack"><div class="fd-section-head"><div><h2>{t("cloud_deploy.bindings_title")}</h2><p>{t("cloud_deploy.bindings_sub")}</p></div></div><div class="fd-settings-list">{data.bindings.clone().into_iter().map(|binding|view!{<div><dt><code>{binding.name}</code></dt><dd><Badge tone="neutral" text=move || binding.kind.clone()/><span>{binding.resource.unwrap_or_else(||ts("cloud_deploy.binding_managed"))}</span></dd></div>}).collect_view()}</div><CapabilityNote value=data.binding_capability.clone()/></section></Show>
    <Show when=move||selected.get()=="hooks"><section class="stack"><div class="fd-section-head"><div><h2>{t("cloud_deploy.hooks_title")}</h2><crate::onboarding::HelpTrigger topic="pages.settings"/><p>{t("cloud_deploy.hooks_sub")}</p></div></div>{if data.hook_capability.available{view!{<div class="fd-settings-list">{data.hooks.clone().into_iter().map(|hook|{let remove=hook.id.clone();view!{<div><dt><b>{hook.name}</b><small>{hook.branch}</small></dt><dd><button class="btn btn--danger btn--sm" disabled=move||busy.get() on:click=move |_|{let name=project.get_value();let id=remove.clone();run(app,busy,deploy_remove_hook(app.ctx(),platform,name,id),move |_|reload.update(|v|*v+=1))}>{t("cloud_deploy.hook_revoke")}</button></dd></div>}}).collect_view()}</div><div class="panel panel__body stack"><div class="form-grid"><Field label=t("cloud_deploy.hook_name")><input class="input" prop:value=move||hook_name.get() on:input=move|event|hook_name.set(event_target_value(&event))/></Field><Field help="pages.settings" label=t("cloud_deploy.hook_branch")><input class="input input--mono" prop:value=move||hook_branch.get() on:input=move|event|hook_branch.set(event_target_value(&event))/></Field></div><button class="btn btn--primary" disabled=move||busy.get()||hook_name.get().is_empty() on:click=move |_|{let input=HookInput{name:hook_name.get_untracked(),branch:hook_branch.get_untracked()};let name=project.get_value();run(app,busy,deploy_create_hook(app.ctx(),platform,name,input),move |_|{hook_name.set(String::new());reload.update(|v|*v+=1);app.ok(&ts("cloud_deploy.hook_created"))})}>{t("cloud_deploy.hook_create")}</button></div>}.into_any()}else{view!{<CapabilityNote value=data.hook_capability.clone()/>}.into_any()}}</section></Show>
    <Show when=move||selected.get()=="danger"><section class="stack"><div class="fd-section-head"><div><h2>{t("cloud_deploy.danger_title")}</h2><p>{t("cloud_deploy.danger_sub")}</p></div></div><div class="panel fd-danger"><div><h3>{t("cloud_deploy.danger_delete_h")}</h3><p>{t("cloud_deploy.danger_delete_body")}</p></div><button class="btn btn--danger" on:click=move |_|delete_open.set(true)>{t("cloud_deploy.delete_btn")}</button></div></section></Show></div><Confirm open=delete_open title=t("cloud_deploy.settings_delete_title") confirm=t("cloud_deploy.delete_confirm") danger=true pending=Signal::derive(move||busy.get()) on_confirm=Callback::new(move |_|{let name=project.get_value();run(app,busy,deploy_delete_project(app.ctx(),platform,name,confirmation.get_untracked()),move |_|{delete_open.set(false);app.ok(&ts("cloud_deploy.settings_deleted_toast"));on_deleted.run(())})})><p>{t("cloud_deploy.settings_delete_body")}</p><Field label=t("cloud_deploy.type_name_label")><input class="input input--mono" prop:value=move||confirmation.get() on:input=move|event|confirmation.set(event_target_value(&event))/></Field><p class="muted">{tx!("cloud_deploy.expected_name", name=project.get_value())}</p></Confirm></div>}
}

#[component]
fn CapabilityNote(value: Capability) -> impl IntoView {
    view! {<div class="inline-note inline-note--warn"><Icon name="info"/><div><p>{value.reason.unwrap_or_else(||ts("cloud_deploy.capability_note"))}</p>{value.dashboard_url.map(|href|view!{<a class="link" href=href target="_blank" rel="noopener noreferrer">{t("cloud_deploy.open_dashboard")}</a>})}</div></div>}
}
