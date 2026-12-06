use crate::api::*;
use crate::components::*;
use crate::drive::*;
use crate::i18n::{fmt_datetime, fmt_num, t, ts};
use crate::model::AppError;
use crate::util::*;
use leptos::prelude::*;

#[cfg(feature = "hydrate")]
use wasm_bindgen::{prelude::*, JsCast};

#[cfg(feature = "hydrate")]
#[wasm_bindgen(module = "/public/js/drive.js")]
extern "C" {
    #[wasm_bindgen(catch, js_name = uploadBlob)]
    async fn upload_blob(
        file: web_sys::File,
        url: String,
        headers: String,
        start: f64,
        end: f64,
        transfer_id: String,
        confirmed: f64,
    ) -> Result<JsValue, JsValue>;
}

#[derive(Clone, Debug, PartialEq)]
struct TransferView {
    id: String,
    name: String,
    size: u64,
    state: String,
    error: Option<String>,
}

fn fmt_bytes(n: u64) -> String {
    if n < 1_000 {
        format!("{n} B")
    } else if n < 1_000_000 {
        format!("{:.1} KB", n as f64 / 1_000.0)
    } else if n < 1_000_000_000 {
        format!("{:.1} MB", n as f64 / 1_000_000.0)
    } else {
        format!("{:.2} GB", n as f64 / 1_000_000_000.0)
    }
}

fn pref_key(kind: &str, account: &str, bucket: &str) -> String {
    format!("flarearc.drive.{kind}.{account}.{bucket}")
}
fn remember(kind: &str, account: &str, bucket: &str, object: &str) {
    let storage_key = pref_key(kind, account, bucket);
    let mut values: Vec<String> = local_get(&storage_key)
        .unwrap_or_default()
        .lines()
        .filter(|x| *x != object)
        .map(str::to_string)
        .collect();
    values.insert(0, object.to_string());
    values.truncate(100);
    local_set(&storage_key, &values.join("\n"));
}
fn chosen(
    buckets: Resource<Result<Vec<BucketInfo>, AppError>>,
    selected: RwSignal<String>,
) -> Option<BucketRef> {
    let name = selected.get();
    if name.is_empty() {
        return None;
    }
    buckets
        .get()
        .and_then(Result::ok)
        .and_then(|list| list.into_iter().find(|x| x.bucket.name == name))
        .map(|x| x.bucket)
}

#[cfg(feature = "hydrate")]
async fn upload_one(
    app: Ap,
    evidence: crate::onboarding::Receipt,
    bucket: BucketRef,
    prefix: String,
    file: web_sys::File,
    transfers: RwSignal<Vec<TransferView>>,
    refresh: RwSignal<u32>,
) {
    let name = file.name();
    let size = file.size() as u64;
    let content_type = if file.type_().is_empty() {
        "application/octet-stream".into()
    } else {
        file.type_()
    };
    let pending = format!("pending-{}", js_sys::Date::now());
    transfers.update(|items| {
        items.push(TransferView {
            id: pending.clone(),
            name: name.clone(),
            size,
            state: "preparing".into(),
            error: None,
        })
    });
    let prepared = match drive_prepare_upload(
        app.ctx(),
        UploadRequest {
            bucket: bucket.clone(),
            key: format!("{prefix}{name}"),
            size,
            content_type,
            conflict: ConflictPolicy::KeepBoth,
        },
    )
    .await
    {
        Ok(value) => value,
        Err(error) => {
            app.fail(&error);
            transfers.update(|items| {
                if let Some(x) = items.iter_mut().find(|x| x.id == pending) {
                    x.state = "failed".into();
                    x.error = Some(error.text())
                }
            });
            return;
        }
    };
    transfers.update(|items| {
        if let Some(x) = items.iter_mut().find(|x| x.id == pending) {
            x.id = prepared.id.clone();
            x.state = "uploading".into()
        }
    });
    let result: Result<Vec<CompletedPart>, String> = async {
        match prepared.mode {
            TransferMode::Single => {
                let signed = prepared.request.ok_or("Missing signed request")?;
                let headers = serde_json::to_string(&signed.headers).map_err(|e| e.to_string())?;
                upload_blob(
                    file.clone(),
                    signed.url,
                    headers,
                    0.0,
                    size as f64,
                    prepared.id.clone(),
                    0.0,
                )
                .await
                .map_err(|_| crate::i18n::ts("drive.upload_failed"))?;
                Ok(vec![])
            }
            TransferMode::Multipart => {
                let plan = prepared.plan.ok_or("Missing multipart plan")?;
                let mut done = Vec::new();
                let mut first = 1;
                while first <= plan.part_count {
                    let numbers = (first..=plan.part_count.min(first + 7)).collect();
                    let signed = drive_sign_parts(
                        app.ctx(),
                        PartSignRequest {
                            transfer_id: prepared.id.clone(),
                            parts: numbers,
                        },
                    )
                    .await
                    .map_err(|e| e.text())?;
                    for part in signed {
                        let start = (part.number as u64 - 1) * plan.part_size;
                        let end = (start + plan.part_size).min(size);
                        let headers = serde_json::to_string(&part.request.headers)
                            .map_err(|e| e.to_string())?;
                        let etag = upload_blob(
                            file.clone(),
                            part.request.url,
                            headers,
                            start as f64,
                            end as f64,
                            prepared.id.clone(),
                            start as f64,
                        )
                        .await
                        .map_err(|_| "A multipart request failed.".to_string())?
                        .as_string()
                        .unwrap_or_default();
                        if etag.is_empty() {
                            return Err(
                                "R2 did not expose the part ETag. Enable direct-transfer CORS."
                                    .into(),
                            );
                        }
                        done.push(CompletedPart {
                            number: part.number,
                            etag,
                        });
                    }
                    first += 8;
                }
                Ok(done)
            }
        }
    }
    .await;
    match result {
        Ok(parts) => {
            transfers.update(|items| {
                if let Some(x) = items.iter_mut().find(|x| x.id == prepared.id) {
                    x.state = "verifying".into()
                }
            });
            match drive_complete_upload(
                app.ctx(),
                CompleteTransferRequest {
                    transfer_id: prepared.id.clone(),
                    parts,
                },
            )
            .await
            {
                Ok(_) => {
                    evidence.set(
                        "drive.uploaded",
                        crate::onboarding::state::TaskState::Satisfied,
                    );
                    transfers.update(|items| {
                        if let Some(x) = items.iter_mut().find(|x| x.id == prepared.id) {
                            x.state = "completed".into()
                        }
                    });
                    refresh.update(|x| *x += 1)
                }
                Err(error) => transfers.update(|items| {
                    if let Some(x) = items.iter_mut().find(|x| x.id == prepared.id) {
                        x.state = "failed".into();
                        x.error = Some(error.text())
                    }
                }),
            }
        }
        Err(message) => {
            let _ = drive_abort_upload(app.ctx(), prepared.id.clone()).await;
            app.fail(&AppError::Upstream(message.clone()));
            transfers.update(|items| {
                if let Some(x) = items.iter_mut().find(|x| x.id == prepared.id) {
                    x.state = "failed".into();
                    x.error = Some(message)
                }
            })
        }
    }
}

#[component]
pub fn DrivePage() -> impl IntoView {
    let app = use_ap();
    let guidance = crate::onboarding::Tracker::new(app);
    let readiness = use_context::<crate::onboarding::readiness::ReadinessCtx>();
    let transfers_allowed = app.with_value(|ctx| {
        ctx.dev_fixture
            || !ctx.scopes_known
            || ctx.scopes.iter().any(|s| s == "account-api-tokens.write")
    });
    let bucket = RwSignal::new(String::new());
    let prefix = RwSignal::new(String::new());
    let tab = RwSignal::new("all".to_string());
    let refresh = RwSignal::new(0u32);
    let search = RwSignal::new(String::new());
    let grid = RwSignal::new(false);
    let busy = RwSignal::new(false);
    let transfers = RwSignal::new(Vec::<TransferView>::new());
    let selected = RwSignal::new(None::<ObjectEntry>);
    let details_open = RwSignal::new(false);
    let folder_open = RwSignal::new(false);
    let folder_name = RwSignal::new(String::new());
    let create_open = RwSignal::new(false);
    let create_name = RwSignal::new(String::new());
    let delete_open = RwSignal::new(false);
    let share_open = RwSignal::new(false);
    let share_ttl = RwSignal::new(3600u64);
    let share_link = RwSignal::new(String::new());
    let file_input = NodeRef::<leptos::html::Input>::new();
    let buckets = Resource::new(
        move || app.ctx(),
        move |ctx| {
            let observation = readiness.map(|r| r.capture(&ctx.account));
            guidance.capture_for(&ctx.account).observe(
                "drive.bucket",
                async move {
                    match observation {
                        Some(proof) => proof.r2_buckets(drive_buckets(ctx)).await,
                        None => drive_buckets(ctx).await,
                    }
                },
                |value| crate::onboarding::confirmed(!value.is_empty()),
            )
        },
    );
    let selected_bucket = Memo::new(move |_| chosen(buckets, bucket));
    crate::guidance_snapshot!(guidance, buckets, "drive.bucket", |value| {
        crate::onboarding::confirmed(!value.is_empty())
    });
    Effect::new(move |_| {
        if let Some(Ok(list)) = buckets.get() {
            let current = bucket.get_untracked();
            if !list.iter().any(|x| x.bucket.name == current) {
                let storage = format!("flarearc.drive.bucket.{}", app.account().get_untracked());
                let saved = local_get(&storage).unwrap_or_default();
                let next = list
                    .iter()
                    .find(|x| x.bucket.name == saved)
                    .or_else(|| list.first())
                    .map(|x| x.bucket.name.clone())
                    .unwrap_or_default();
                bucket.set(next)
            }
        }
    });
    let objects = Resource::new(
        move || {
            (
                app.ctx(),
                selected_bucket.get(),
                prefix.get(),
                refresh.get(),
            )
        },
        move |(ctx, bucket, prefix, _)| async move {
            match bucket {
                Some(_) if !transfers_allowed => Err(AppError::Forbidden("Bucket management remains available. Check transfer authorization before browsing files or creating credentials.".into())),
                Some(value) => drive_objects(ctx, value, prefix, None).await,
                None => Ok(ObjectPage {
                    items: vec![],
                    cursor: None,
                    partial: false,
                }),
            }
        },
    );
    let capabilities = Resource::new(
        move || (app.ctx(), selected_bucket.get(), refresh.get(), tab.get()),
        |(ctx, bucket, _, active)| async move {
            if active != "storage" {
                return Ok(DriveCapabilities {
                    cors_verified: None,
                    app_origin: String::new(),
                    token_grant: Default::default(),
                    can_read: false,
                    can_write: false,
                    can_provision_credentials: false,
                    direct_transfer: false,
                    managed: false,
                    public: None,
                    reason: None,
                });
            }
            let value =
                bucket.ok_or_else(|| AppError::Invalid(crate::i18n::ts("drive.choose_bucket")))?;
            drive_get_capabilities(ctx, value).await
        },
    );
    let metrics = Resource::new(
        move || (app.ctx(), selected_bucket.get(), refresh.get(), tab.get()),
        |(ctx, bucket, _, active)| async move {
            if active != "storage" {
                return Ok(StorageMetrics {
                    bytes: None,
                    objects: None,
                    as_of: None,
                    estimated_standard_usd: None,
                    scope: "inactive".into(),
                });
            }
            let value =
                bucket.ok_or_else(|| AppError::Invalid(crate::i18n::ts("drive.choose_bucket")))?;
            drive_metrics(ctx, value).await
        },
    );
    let trash = Resource::new(
        move || (app.ctx(), selected_bucket.get(), refresh.get(), tab.get()),
        |(ctx, bucket, _, active)| async move {
            if active != "trash" {
                return Ok(vec![]);
            }
            match bucket {
                Some(value) => drive_trash(ctx, value).await,
                None => Ok(vec![]),
            }
        },
    );
    let credentials = Resource::new(
        move || (app.ctx(), refresh.get(), tab.get()),
        |(ctx, _, active)| async move {
            if active == "api" {
                drive_credentials(ctx).await
            } else {
                Ok(vec![])
            }
        },
    );
    let create_folder = move || {
        let name = folder_name.get_untracked();
        if let Err(message) = validate_segment(&name) {
            app.fail(&AppError::Invalid(message));
            return;
        }
        let Some(bucket_ref) = chosen(buckets, bucket) else {
            return;
        };
        run(
            app,
            busy,
            drive_mutate(
                app.ctx(),
                ObjectMutation {
                    bucket: bucket_ref,
                    operation: DriveOperation::CreateFolder,
                    source: format!("{}{name}", prefix.get_untracked()),
                    destination: None,
                    etag: None,
                    conflict: ConflictPolicy::KeepBoth,
                },
            ),
            move |_| {
                folder_open.set(false);
                folder_name.set(String::new());
                refresh.update(|x| *x += 1);
                app.ok(&ts("drive.folder_created"))
            },
        )
    };
    let delete_object = move || {
        let Some(item) = selected.get_untracked() else {
            return;
        };
        let Some(bucket_ref) = chosen(buckets, bucket) else {
            return;
        };
        let managed = capabilities
            .get()
            .and_then(Result::ok)
            .is_some_and(|x| x.managed);
        run(
            app,
            busy,
            drive_mutate(
                app.ctx(),
                ObjectMutation {
                    bucket: bucket_ref,
                    operation: if managed {
                        DriveOperation::Trash
                    } else {
                        DriveOperation::Delete
                    },
                    source: item.key,
                    destination: None,
                    etag: item.etag,
                    conflict: ConflictPolicy::Skip,
                },
            ),
            move |_| {
                delete_open.set(false);
                details_open.set(false);
                refresh.update(|x| *x += 1);
                app.ok(&ts("drive.deleted"))
            },
        )
    };
    view! {
      <PageHead title=t("drive.title") sub=t("drive.sub") tooltip="tip.drive"><Suspense fallback=move||view!{<select data-tour="drive.bucket-picker" class="select drive-bucket" aria-label=t("drive.bucket") disabled><option>{t("drive.loading")}</option></select>}>{move||buckets.get().map(|result|match result{Ok(list)=>{let setup_blocker=if list.is_empty(){"setup.r2-bucket"}else{""};view!{<select data-tour="drive.bucket-picker" data-guide-blocker=setup_blocker class="select drive-bucket" aria-label=t("drive.bucket") prop:value=move||bucket.get() on:change=move|event|{let value=event_target_value(&event);local_set(&format!("flarearc.drive.bucket.{}",app.account().get_untracked()),&value);bucket.set(value);prefix.set(String::new())}>{list.into_iter().map(|x|{let name=x.bucket.name;view!{<option value=name.clone()>{name.clone()}</option>}}).collect_view()}</select>}.into_any()},Err(error)=>view!{<ErrorState err=error on_retry=Callback::new(move |_|buckets.refetch())/>}.into_any()})}</Suspense><button data-tour="drive.create" class="btn btn--secondary" on:click=move |_|create_open.set(true)><Icon name="plus"/>{t("drive.create")}</button></PageHead>
      <crate::onboarding::readiness::RequirementCheck requirement=crate::readiness::Requirement::R2Storage/>
      <crate::onboarding::readiness::RequirementCheck requirement=crate::readiness::Requirement::R2Grant/>

      <div class="drive-shell">
        <nav class="drive-nav" aria-label=t("drive.title")>{[("all","folder","drive.all"),("recent","clock","drive.recent"),("starred","star","drive.starred"),("trash","trash","drive.trash"),("transfers","activity","drive.transfers"),("api","key","drive.api"),("storage","server","drive.storage")].into_iter().map(|(id,icon,key)|view!{<button data-tour=match id {"all"=>"drive.tab.all","transfers"=>"drive.tab.transfers","api"=>"drive.tab.api","storage"=>"drive.tab.storage",_=>""} class="drive-nav__item" data-active=move||(tab.get()==id).to_string() on:click=move |_|tab.set(id.into())><Icon name=icon/><span>{t(key)}</span></button>}).collect_view()}</nav>
        <Show when=move || !transfers_allowed>
            <div class="r2-grant-notice">
                <div class="r2-grant-notice__header">
                    <Icon name="lock" small=true/>
                    <div>
                        <b>{t("drive.grant_notice_title")}</b>
                        <p>{t("drive.grant_notice_body")}</p>
                    </div>
                    <a class="btn btn--secondary btn--sm" href="/auth/login?access=r2" rel="external">
                        {t("drive.reconnect")}
                    </a>
                </div>
                // Visual guide — mirrors the Cloudflare consent screen
                <div class="r2-cf-guide" aria-hidden="true">
                    <div class="r2-cf-guide__section">"ADDITIONAL ACCESS"</div>
                    <div class="r2-cf-guide__scopes">
                        <div class="r2-cf-guide__scopes-head">
                            <span class="r2-cf-guide__shield">"🛡"</span>
                            <b>"Sensitive scopes"</b>
                            <span class="r2-cf-guide__badge">"1 permission"</span>
                        </div>
                        <div class="r2-cf-guide__row">
                            <div>
                                <div class="r2-cf-guide__label">"Account API Tokens Write"</div>
                                <div class="r2-cf-guide__sub">"Grants write access to account API Tokens"</div>
                            </div>
                            <div class="r2-cf-guide__toggle-wrap">
                                <span class="r2-cf-guide__arrow">{t("drive.grant_toggle_hint")}</span>
                                <div class="r2-cf-guide__toggle">
                                    <div class="r2-cf-guide__toggle-track">
                                        <div class="r2-cf-guide__toggle-knob"></div>
                                    </div>
                                </div>
                            </div>
                        </div>
                    </div>
                </div>
            </div>
        </Show>
        <section class="drive-workspace">
          <Show when=move||tab.get()=="all">
            <div class="drive-toolbar"><div class="drive-crumb"><button class="link" on:click=move |_|prefix.set(String::new())>{move||bucket.get()}</button>{move||{let mut current=String::new();prefix.get().split('/').filter(|x|!x.is_empty()).map(|part|{current.push_str(part);current.push('/');let target=current.clone();view!{<span>"/"</span><button class="link" on:click=move |_|prefix.set(target.clone())>{part.to_string()}</button>}}).collect_view()}}</div><div class="actions"><button class="btn btn--secondary" on:click=move |_|folder_open.set(true)><Icon name="folder-plus"/>{t("drive.new_folder")}</button><button data-tour="drive.upload" class="btn btn--primary" on:click=move |_|if let Some(input)=file_input.get(){input.click()}><Icon name="arrow-up"/>{t("drive.upload")}</button><input class="sr-only" type="file" multiple node_ref=file_input on:change=move|event|{#[cfg(feature="hydrate")]{let input=event.target().unwrap().unchecked_into::<web_sys::HtmlInputElement>();if let(Some(files),Some(bucket_ref))=(input.files(),chosen(buckets,bucket)){for index in 0..files.length(){if let Some(file)=files.get(index){leptos::task::spawn_local(upload_one(app,guidance.capture_action(),bucket_ref.clone(),prefix.get_untracked(),file,transfers,refresh));}}}input.set_value("");}}/></div></div>
            <div class="drive-filter"><div class="search"><Icon name="search"/><input class="input" placeholder=move||ts("drive.search") on:input=move|event|search.set(event_target_value(&event))/></div><div class="actions"><button class="btn btn--icon" aria-label=t("drive.refresh") on:click=move |_|refresh.update(|x|*x+=1)><Icon name="refresh"/></button><button class="btn btn--icon" aria-label=t("drive.grid") on:click=move |_|grid.update(|x|*x=!*x)><Icon name="grid"/></button></div></div>
            <FileList app=app resource=objects search=search grid=grid bucket_name=bucket prefix=prefix selected=selected details_open=details_open/>
          </Show>
          <Show when=move||tab.get()=="recent"><PreferenceList kind="recent" app=app bucket=bucket resource=objects selected=selected details_open=details_open/></Show>
          <Show when=move||tab.get()=="starred"><PreferenceList kind="starred" app=app bucket=bucket resource=objects selected=selected details_open=details_open/></Show>
          <Show when=move||tab.get()=="trash"><TrashPanel app=app bucket=Signal::derive(move||chosen(buckets,bucket)) resource=trash refresh=refresh busy=busy/></Show>
          <Show when=move||tab.get()=="transfers"><TransferPanel transfers=transfers/></Show>
          <Show when=move||tab.get()=="api"><ApiAccess app=app bucket=Signal::derive(move||chosen(buckets,bucket)) credentials=credentials refresh=refresh busy=busy/></Show>
          <Show when=move||tab.get()=="storage"><StoragePanel app=app bucket=Signal::derive(move||chosen(buckets,bucket)) capabilities=capabilities metrics=metrics refresh=refresh busy=busy/></Show>
        </section>
      </div>
      <CreateDrive open=create_open name=create_name app=app busy=busy buckets=buckets selected=bucket/>
      <Confirm open=folder_open title=t("drive.new_folder") confirm=t("drive.create_folder") pending=Signal::derive(move||busy.get()) on_confirm=Callback::new(move |_|create_folder())><div class="field"><label for="drive-folder">{t("drive.folder_name")}</label><crate::onboarding::HelpTrigger topic="drive.key"/><input id="drive-folder" class="input" prop:value=move||folder_name.get() on:input=move|event|folder_name.set(event_target_value(&event))/></div></Confirm>
      <DetailsDrawer app=app bucket=Signal::derive(move||chosen(buckets,bucket)) selected=selected open=details_open share_open=share_open delete_open=delete_open refresh=refresh busy=busy/>
      <Confirm open=delete_open title=t("drive.delete_title") confirm=t("drive.confirm_delete") danger=true pending=Signal::derive(move||busy.get()) on_confirm=Callback::new(move |_|delete_object())><p>{t("drive.delete_body")}</p></Confirm>
      <Drawer open=share_open title=t("drive.share_title")><div class="stack"><p class="muted">{t("drive.share_body")}</p><crate::onboarding::HelpTrigger topic="drive.share"/><select data-tour="drive.share.expiry" class="select" on:change=move|event|share_ttl.set(event_target_value(&event).parse().unwrap_or(3600))><option value="900">{t("drive.share_15m")}</option><option value="3600" selected>{t("drive.share_1h")}</option><option value="86400">{t("drive.share_24h")}</option></select><button data-tour="drive.share" class="btn btn--primary" disabled=move||busy.get() on:click=move |_|{let Some(item)=selected.get_untracked()else{return};let Some(bucket_ref)=chosen(buckets,bucket)else{return};run(app,busy,guidance.action("drive.shared", drive_link(app.ctx(),bucket_ref,item.key,share_ttl.get_untracked(),false), |_value| crate::onboarding::state::TaskState::Satisfied),move|link|{share_link.set(link.url);app.ok(&ts("drive.link_created"))})}>{t("drive.create_link")}</button><Show when=move||!share_link.get().is_empty()><CopyBox text=Signal::derive(move||share_link.get()) label=t("drive.copy_link")/></Show></div></Drawer>
    }
    .into_any()
}

#[component]
fn FileList(
    app: Ap,
    resource: Resource<Result<ObjectPage, AppError>>,
    search: RwSignal<String>,
    grid: RwSignal<bool>,
    bucket_name: RwSignal<String>,
    prefix: RwSignal<String>,
    selected: RwSignal<Option<ObjectEntry>>,
    details_open: RwSignal<bool>,
) -> impl IntoView {
    view! {<Suspense fallback=move||view!{<SkeletonRows n=7/>}>{move||resource.get().map(|result|match result{Err(error)=>view!{<ErrorState err=error on_retry=Callback::new(move |_|resource.refetch())/>}.into_any(),Ok(page)=>{let query=search.get().to_lowercase();let items:Vec<_>=page.items.into_iter().filter(|x|query.is_empty()||x.name.to_lowercase().contains(&query)).collect();if items.is_empty(){view!{<EmptyState icon="folder" title=t("drive.empty") body=t("drive.empty_body")/>}.into_any()}else{view!{<div data-tour-list="drive" class=if grid.get(){"drive-files drive-files--grid"}else{"drive-files"} role="list">{items.into_iter().map(|item|{let open=item.clone();let detail=item.clone();view!{<article class="drive-file" role="listitem" tabindex="0" on:dblclick=move |_|{if open.folder{prefix.set(open.key.clone())}else{remember("recent",&app.account().get_untracked(),&bucket_name.get_untracked(),&open.key);selected.set(Some(open.clone()));details_open.set(true)}}><div class="drive-file__icon"><Icon name=if item.folder{"folder"}else{"file"}/></div><div class="drive-file__name"><b>{item.name.clone()}</b><span class="mono">{item.key.clone()}</span></div><span>{item.size.map(fmt_bytes).unwrap_or_else(||"—".into())}</span><span>{item.modified.as_deref().map(fmt_datetime).unwrap_or_else(||"—".into())}</span><button data-tour="drive.object.select" data-tour-choice="" class="btn btn--icon" aria-label=t("drive.details") on:click=move |_|{selected.set(Some(detail.clone()));details_open.set(true)}><Icon name="more"/></button></article>}}).collect_view()}</div><Show when=move||page.partial><p class="drive-scope-note">{t("drive.search_scope")}</p></Show>}.into_any()}}})}</Suspense>}
}

#[component]
fn PreferenceList(
    kind: &'static str,
    app: Ap,
    bucket: RwSignal<String>,
    resource: Resource<Result<ObjectPage, AppError>>,
    selected: RwSignal<Option<ObjectEntry>>,
    details_open: RwSignal<bool>,
) -> impl IntoView {
    view! { {move || {
      let stored=local_get(&pref_key(kind,&app.account().get(),&bucket.get())).unwrap_or_default();
      let keys:Vec<&str>=stored.lines().collect();
      let items=resource.get().and_then(Result::ok).map(|page|page.items.into_iter().filter(|x|keys.contains(&x.key.as_str())).collect::<Vec<_>>()).unwrap_or_default();
      if items.is_empty(){
        let(icon,title)=if kind=="recent"{("clock","drive.no_recent")}else{("star","drive.no_starred")};
        view!{<EmptyState icon=icon title=t(title) body=t("drive.local_pref")/>}.into_any()
      }else{
        view!{<div class="drive-files">{items.into_iter().map(|item|{let detail=item.clone();view!{<article class="drive-file"><div class="drive-file__icon"><Icon name=if item.folder{"folder"}else{"file"}/></div><div class="drive-file__name"><b>{item.name}</b><span>{item.key}</span></div><span>{item.size.map(fmt_bytes).unwrap_or_else(||"—".into())}</span><span>{item.modified.as_deref().map(fmt_datetime).unwrap_or_else(||"—".into())}</span><button class="btn btn--icon" on:click=move |_|{selected.set(Some(detail.clone()));details_open.set(true)}><Icon name="more"/></button></article>}}).collect_view()}</div>}.into_any()
      }
    }} }
}

#[component]
fn DetailsDrawer(
    app: Ap,
    bucket: Signal<Option<BucketRef>>,
    selected: RwSignal<Option<ObjectEntry>>,
    open: RwSignal<bool>,
    share_open: RwSignal<bool>,
    delete_open: RwSignal<bool>,
    refresh: RwSignal<u32>,
    busy: RwSignal<bool>,
) -> impl IntoView {
    view! {<Drawer open=open title=Signal::derive(move||selected.get().map(|x|x.name).unwrap_or_default())>{move||selected.get().map(|item|{let copy=item.key.clone();let download=item.key.clone();view!{<div class="drive-details"><div class="drive-preview"><Icon name=if item.folder{"folder"}else{"file"}/></div><dl class="kv"><dt>{t("drive.path")}</dt><dd class="row"><code>{item.key.clone()}</code><CopyButton text=Signal::derive(move||copy.clone())/></dd><dt>{t("drive.size")}</dt><dd>{item.size.map(fmt_bytes).unwrap_or_else(||"—".into())}</dd><dt>{t("drive.modified")}</dt><dd>{item.modified.as_deref().map(fmt_datetime).unwrap_or_else(||"—".into())}</dd><dt>{t("drive.storage_class")}</dt><dd>{item.storage_class.clone().unwrap_or_else(||"—".into())}</dd></dl><ObjectChange app=app bucket=bucket item=item.clone() refresh=refresh busy=busy/><div class="drawer__foot"><button class="btn btn--secondary" on:click=move |_|if let Some(bucket_ref)=bucket.get_untracked(){let key=download.clone();run(app,busy,drive_link(app.ctx(),bucket_ref,key,900,true),move|link|{navigate(&link.url);app.ok(&ts("drive.download_started"))})}><Icon name="arrow-down"/>{t("drive.download")}</button><button data-tour="drive.object.share" class="btn btn--secondary" on:click=move |_|share_open.set(true)><Icon name="link"/>{t("drive.share")}</button><button class="btn btn--danger" on:click=move |_|delete_open.set(true)><Icon name="trash"/>{t("drive.delete")}</button></div></div>}})}</Drawer>}
}

#[component]
fn ObjectChange(
    app: Ap,
    bucket: Signal<Option<BucketRef>>,
    item: ObjectEntry,
    refresh: RwSignal<u32>,
    busy: RwSignal<bool>,
) -> impl IntoView {
    let destination = RwSignal::new(item.key.clone());
    let operation = RwSignal::new("rename".to_string());
    let starred = RwSignal::new(false);
    let source = item.key.clone();
    let effect_source = source.clone();
    Effect::new(move |_| {
        if let Some(value) = bucket.get() {
            starred.set(
                local_get(&pref_key("starred", &app.account().get(), &value.name))
                    .unwrap_or_default()
                    .lines()
                    .any(|x| x == effect_source),
            )
        }
    });
    view! {<button class="btn btn--secondary" on:click=move |_|if let Some(value)=bucket.get_untracked(){let storage=pref_key("starred",&app.account().get_untracked(),&value.name);let mut values:Vec<String>=local_get(&storage).unwrap_or_default().lines().map(str::to_string).collect();if starred.get_untracked(){values.retain(|x|x!=&source);starred.set(false)}else{values.insert(0,source.clone());values.truncate(100);starred.set(true)}local_set(&storage,&values.join("\n"))}><Icon name="star"/>{move||if starred.get(){ts("drive.unstar")}else{ts("drive.star")}}</button><details class="drive-change"><summary>{t("drive.rename_copy")}</summary><div class="stack"><select class="select" on:change=move|event|operation.set(event_target_value(&event))><option value="rename">{t("drive.rename")}</option><option value="copy">{t("drive.copy")}</option><option value="move">{t("drive.move")}</option></select><div class="field"><label>{t("drive.destination")}</label><input class="input input--mono" prop:value=move||destination.get() on:input=move|event|destination.set(event_target_value(&event))/></div><button class="btn btn--primary" disabled=move||busy.get() on:click=move |_|if let Some(value)=bucket.get_untracked(){let op=match operation.get_untracked().as_str(){"copy"=>DriveOperation::Copy,"move"=>DriveOperation::Move,_=>DriveOperation::Rename};run(app,busy,drive_mutate(app.ctx(),ObjectMutation{bucket:value,operation:op,source:item.key.clone(),destination:Some(destination.get_untracked()),etag:item.etag.clone(),conflict:ConflictPolicy::KeepBoth}),move |_|refresh.update(|x|*x+=1))}>{t("drive.apply")}</button></div></details>}
}

#[component]
fn TransferPanel(transfers: RwSignal<Vec<TransferView>>) -> impl IntoView {
    view! {<section data-tour="drive.transfers"><div class="drive-section-head"><h2>{t("drive.transfers")}</h2><crate::onboarding::HelpTrigger topic="drive.transfer"/></div><Show when=move||!transfers.get().is_empty() fallback=move||view!{<EmptyState icon="activity" title=t("drive.transfers_empty") body=t("drive.transfers_body")/>}><div class="transfer-list"><For each=move||transfers.get() key=|x|x.id.clone() let:item><article class="transfer" data-transfer-id=item.id data-state=item.state.clone()><div class="transfer__main"><Icon name="file"/><div><b>{item.name}</b><span>{fmt_bytes(item.size)}</span></div><strong data-transfer-value>{match item.state.as_str(){"preparing"=>ts("drive.preparing"),"verifying"=>ts("drive.verifying"),"completed"=>ts("drive.completed"),"failed"=>ts("drive.failed"),_=>"0%".into()}}</strong></div><div class="transfer__bar"><span></span></div>{item.error.map(|error|view!{<p class="error">{error}</p>})}</article></For></div></Show></section>}
}

#[component]
fn CreateDrive(
    open: RwSignal<bool>,
    name: RwSignal<String>,
    app: Ap,
    busy: RwSignal<bool>,
    buckets: Resource<Result<Vec<BucketInfo>, AppError>>,
    selected: RwSignal<String>,
) -> impl IntoView {
    let guidance = crate::onboarding::Tracker::new(app);
    let managed = RwSignal::new(app.with_value(|ctx| {
        ctx.dev_fixture
            || !ctx.scopes_known
            || ctx.scopes.iter().any(|s| s == "account-api-tokens.write")
    }));
    view! {<Confirm tour="drive.bucket.submit" open=open title=t("drive.create_drive") confirm=t("drive.create") pending=Signal::derive(move||busy.get()) on_confirm=Callback::new(move |_|{let value=name.get_untracked();if let Err(message)=validate_bucket_name(&value){app.fail(&AppError::Invalid(message));return}run(app,busy,guidance.action("drive.bucket",drive_create_bucket(app.ctx(),BucketRef{name:value,jurisdiction:Jurisdiction::Default},managed.get_untracked()), |_|crate::onboarding::state::TaskState::Satisfied),move|created|{selected.set(created.bucket.name);open.set(false);name.set(String::new());buckets.refetch();app.ok(&ts("drive.created"))})})><p class="muted">{t("drive.create_drive_body")}</p><label class="check"><input type="checkbox" prop:checked=move||managed.get() on:change=move|e|managed.set(event_target_checked(&e))/>{t("setup.managed_bucket")}</label><p class="hint">{t("setup.ordinary_bucket")}</p><div class="field"><label for="drive-bucket-name">{t("drive.bucket_name")}</label><crate::onboarding::HelpTrigger topic="drive.bucket"/><input data-tour="drive.bucket.name" id="drive-bucket-name" class="input input--mono" prop:value=move||name.get() on:input=move|event|name.set(event_target_value(&event).to_lowercase())/></div></Confirm>}
}

#[component]
fn TrashPanel(
    app: Ap,
    bucket: Signal<Option<BucketRef>>,
    resource: Resource<Result<Vec<TrashEntry>, AppError>>,
    refresh: RwSignal<u32>,
    busy: RwSignal<bool>,
) -> impl IntoView {
    view! {<section><div class="drive-section-head"><h2>{t("drive.trash")}</h2><crate::onboarding::HelpTrigger topic="drive.trash"/><p>{t("drive.trash_body")}</p></div>{move||resource.get().map(|result|match result{Err(error)=>view!{<ErrorState err=error/>}.into_any(),Ok(items)if items.is_empty()=>view!{<EmptyState icon="trash" title=t("drive.trash_empty") body=t("drive.trash_body")/>}.into_any(),Ok(items)=>view!{<div class="credential-list">{items.into_iter().map(|item|{let restore=item.id.clone();let purge=item.id.clone();view!{<article><div><b>{item.original_key}</b><span>{item.size.map(fmt_bytes).unwrap_or_else(||"—".into())}" · "{item.deleted_at.unwrap_or_default()}</span></div><div class="actions"><button class="btn btn--secondary btn--sm" on:click=move |_|if let Some(value)=bucket.get_untracked(){let id=restore.clone();run(app,busy,drive_restore(app.ctx(),value,id,None),move |_|refresh.update(|x|*x+=1))}>{t("drive.restore")}</button><button class="btn btn--danger btn--sm" on:click=move |_|if let Some(value)=bucket.get_untracked(){let id=purge.clone();run(app,busy,drive_purge_trash(app.ctx(),value,id),move |_|refresh.update(|x|*x+=1))}>{t("drive.delete_forever")}</button></div></article>}}).collect_view()}</div>}.into_any()})}</section>}
}

#[component]
fn StoragePanel(
    app: Ap,
    bucket: Signal<Option<BucketRef>>,
    capabilities: Resource<Result<DriveCapabilities, AppError>>,
    metrics: Resource<Result<StorageMetrics, AppError>>,
    refresh: RwSignal<u32>,
    busy: RwSignal<bool>,
) -> impl IntoView {
    let guidance = crate::onboarding::Tracker::new(app);
    view! {<section><div class="drive-section-head"><h2>{t("drive.storage_title")}</h2><crate::onboarding::HelpTrigger topic="drive.cors"/><p>{t("drive.storage_body")}</p></div>{move||capabilities.get().map(|result|match result{Err(error)=>view!{<ErrorState err=error/>}.into_any(),Ok(value)=>view!{<div class="storage-status"><div><span>{t("drive.public")}</span><b>{if value.public==Some(true){ts("drive.public")}else if value.public==Some(false){ts("drive.private")}else{ts("drive.unknown")}}</b></div><div><span>{t("drive.cors")}</span><b>{if value.direct_transfer{ts("drive.direct_ready")}else{ts("drive.limited")}}</b></div></div><p data-tour="drive.cors.status" data-guide-ready=(value.cors_verified==Some(true)).to_string() data-guide-blocker=if value.cors_verified==Some(false){"setup.r2-cors"}else{""} class="hint">{ts("setup.cors_origin")}": "<code>{value.app_origin.clone()}</code></p><p class="muted">{match value.cors_verified {Some(true)=>ts("setup.cors_confirmed"),Some(false)=>ts("setup.cors_missing"),None=>ts("setup.cors_unknown")}}</p><p class="hint">{ts(value.token_grant.reason.key())}</p><Show when=move||value.cors_verified!=Some(true)><div class="inline-note"><Icon name="info"/><div><b>{t("drive.direct_setup")}</b><p>{t("drive.direct_body")}</p></div><button data-tour="drive.cors.enable" class="btn btn--primary" disabled=move||busy.get() on:click=move |_|if let Some(selected)=bucket.get_untracked(){run(app,busy,guidance.action("drive.cors",drive_enable_cors(app.ctx(),selected), |_|crate::onboarding::state::TaskState::Satisfied),move |_|{refresh.update(|x|*x+=1);app.ok(&ts("drive.cors_enabled"))})}>{t("drive.direct_setup")}</button></div></Show>}.into_any()})}{move||metrics.get().map(|result|match result{Ok(value)=>view!{<div class="storage-metrics"><article><span>{t("drive.storage_used")}</span><strong>{value.bytes.map(fmt_bytes).unwrap_or_else(||"—".into())}</strong></article><article><span>{t("drive.object_count")}</span><strong>{value.objects.map(fmt_num).unwrap_or_else(||"—".into())}</strong></article><article><span>{t("drive.estimate")}</span><strong>{value.estimated_standard_usd.map(|x|format!("${x:.2} / month")).unwrap_or_else(||"—".into())}</strong></article></div>}.into_any(),Err(_)=>view!{<p class="muted">{t("drive.metric_unknown")}</p>}.into_any()})}<a class="btn btn--secondary" href="https://dash.cloudflare.com/?to=/:account/r2" target="_blank" rel="noreferrer"><Icon name="external"/>{t("drive.open_dashboard")}</a></section>}
}

#[component]
fn ApiAccess(
    app: Ap,
    bucket: Signal<Option<BucketRef>>,
    credentials: Resource<Result<Vec<CredentialSummary>, AppError>>,
    refresh: RwSignal<u32>,
    busy: RwSignal<bool>,
) -> impl IntoView {
    let guidance = crate::onboarding::Tracker::new(app);
    let name = RwSignal::new(String::new());
    let write = RwSignal::new(false);
    let days = RwSignal::new(30u16);
    let created = RwSignal::new(None::<CredentialCreated>);
    view! {<section data-tour="drive.api-access"><div class="drive-section-head"><h2>{t("drive.api_title")}</h2><crate::onboarding::HelpTrigger topic="drive.credentials"/><p>{t("drive.api_body")}</p></div><div class="api-access-layout"><div data-tour="drive.credential.form" class="panel"><div class="stack"><Field label=t("drive.credential_name")><input class="input" prop:value=move||name.get() on:input=move|event|name.set(event_target_value(&event))/></Field><Field label=t("drive.permission") help="drive.credentials" hint=t("drive.read_write_hint")><select class="select" on:change=move|event|write.set(event_target_value(&event)=="write")><option value="read">{t("drive.read_only")}</option><option value="write">{t("drive.read_write")}</option></select></Field><Field label=t("drive.expiry") help="drive.share"><select class="select" on:change=move|event|days.set(event_target_value(&event).parse().unwrap_or(30))><option value="7">{t("drive.days_7")}</option><option value="30" selected>{t("drive.days_30")}</option><option value="90">{t("drive.days_90")}</option></select></Field></div><button data-tour="drive.credential.create" class="btn btn--primary" disabled=move||busy.get() on:click=move |_|if let Some(selected)=bucket.get_untracked(){let request=CredentialRequest{bucket:selected,name:name.get_untracked(),permission:if write.get_untracked(){CredentialPermission::ReadWrite}else{CredentialPermission::ReadOnly},days:days.get_untracked()};run(app,busy,guidance.action("drive.credential.created",drive_create_credential(app.ctx(),request), |_|crate::onboarding::state::TaskState::Satisfied),move|value|{created.set(Some(value));credentials.refetch();refresh.update(|x|*x+=1);app.ok(&ts("drive.credential_created"))})}>{t("drive.create_credential")}</button></div><IntegrationGuide created=created/></div>{move||credentials.get().and_then(Result::ok).map(|items|view!{<div class="credential-list">{items.into_iter().map(|item|{let id=item.id.clone();view!{<article><div><b>{item.name}</b><span>{item.bucket.unwrap_or_default()}" · "{item.expires_at.unwrap_or_default()}</span></div><button class="btn btn--danger btn--sm" on:click=move |_|{let value=id.clone();run(app,busy,drive_revoke_credential(app.ctx(),value),move |_|{credentials.refetch();app.ok(&ts("drive.credential_revoked"))})}>{t("drive.revoke")}</button></article>}}).collect_view()}</div>})}</section>}
}

#[component]
fn IntegrationGuide(created: RwSignal<Option<CredentialCreated>>) -> impl IntoView {
    let reveal = RwSignal::new(false);
    let guide = RwSignal::new("env".to_string());
    view! {<div data-tour="drive.integration" class="integration-guide"><h3>{t("drive.guide")}</h3><crate::onboarding::HelpTrigger topic="drive.credentials"/>{move||created.get().map(|value|{let endpoint=value.endpoint.clone();let bucket=value.bucket.clone();let access=value.access_key_id.clone();let secret=value.secret_access_key.clone();let env=format!("S3_ENDPOINT={endpoint}\nS3_BUCKET={bucket}\nS3_REGION=auto\nAWS_ACCESS_KEY_ID={access}\nAWS_SECRET_ACCESS_KEY={secret}");view!{<div class="secret-once"><Icon name="alert"/><b>{t("drive.secret_once")}</b></div><dl class="kv"><dt>{t("drive.endpoint")}</dt><dd><code>{endpoint}</code></dd><dt>{t("drive.access_key")}</dt><dd><code>{access}</code></dd><dt>{t("drive.secret_key")}</dt><dd><code>{move||if reveal.get(){secret.clone()}else{"••••••••••••••••".into()}}</code><button class="btn btn--ghost btn--sm" on:click=move |_|reveal.update(|x|*x=!*x)>{t("drive.reveal")}</button></dd></dl><CopyBox text=Signal::derive(move||env.clone()) label=t("drive.copy_env")/>}.into_any()}).unwrap_or_else(||view!{<p class="muted">{t("drive.secret_once")}</p>}.into_any())}<div class="tabs"><button aria-selected=move||(guide.get()=="env").to_string() on:click=move |_|guide.set("env".into())>{t("drive.copy_env")}</button><button aria-selected=move||(guide.get()=="cli").to_string() on:click=move |_|guide.set("cli".into())>{t("drive.guide_cli")}</button><button aria-selected=move||(guide.get()=="rclone").to_string() on:click=move |_|guide.set("rclone".into())>{t("drive.guide_rclone")}</button></div>{move||created.get().map(|value|{let text=match guide.get().as_str(){"cli"=>format!("aws s3 ls s3://{} --endpoint-url {}",value.bucket,value.endpoint),"rclone"=>format!("rclone config create flarearc s3 provider Other endpoint {} access_key_id $AWS_ACCESS_KEY_ID secret_access_key $AWS_SECRET_ACCESS_KEY",value.endpoint),_=>format!("S3_ENDPOINT={}\nS3_BUCKET={}\nS3_REGION=auto",value.endpoint,value.bucket)};view!{<CopyBox text=Signal::derive(move||text.clone())/>}})}<p class="muted">{t("drive.guide_more")}</p></div>}
}
