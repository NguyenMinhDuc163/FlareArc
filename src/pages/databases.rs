use crate::api::*;
use crate::components::*;
use crate::d1::*;
use crate::i18n::{t, ts};
use crate::model::AppError;
use crate::tx;
use crate::util::*;
use leptos::prelude::*;
use leptos_meta::Title;
use serde_json::Value;

#[cfg(feature = "hydrate")]
use wasm_bindgen::{prelude::*, JsCast};

#[cfg(feature = "hydrate")]
#[wasm_bindgen(module = "/public/js/d1-editor.js")]
extern "C" {
    #[wasm_bindgen(js_name = mountSqlEditor)]
    fn mount_sql_editor(
        host: web_sys::Element,
        hidden: web_sys::HtmlTextAreaElement,
        schema: String,
        run_button_id: String,
    );
    #[wasm_bindgen(js_name = sqlSelection)]
    fn sql_selection(host: web_sys::Element) -> String;
    #[wasm_bindgen(js_name = downloadBase64)]
    fn download_base64(filename: String, content: String, mime: String);
    #[wasm_bindgen(js_name = downloadText)]
    fn download_text(filename: String, content: String, mime: String);
    #[wasm_bindgen(js_name = readFileBase64)]
    fn read_file_base64(file: web_sys::File, max_bytes: usize) -> js_sys::Promise;
}

fn save_text(filename: String, content: String, mime: String) {
    #[cfg(feature = "hydrate")]
    download_text(filename, content, mime);
    #[cfg(not(feature = "hydrate"))]
    let _ = (filename, content, mime);
}

fn bytes(value: Option<u64>) -> String {
    match value {
        Some(value) if value >= 1_000_000_000 => {
            format!("{:.2} GB", value as f64 / 1_000_000_000.0)
        }
        Some(value) if value >= 1_000_000 => format!("{:.1} MB", value as f64 / 1_000_000.0),
        Some(value) if value >= 1_000 => format!("{:.1} KB", value as f64 / 1_000.0),
        Some(value) => format!("{value} B"),
        None => ts("d1.size_unavailable"),
    }
}

#[derive(Clone, Debug, PartialEq)]
struct ColumnDraft {
    name: String,
    declared_type: String,
    not_null: bool,
    primary_key: bool,
    unique: bool,
    default_sql: String,
    references_table: String,
    references_column: String,
    on_delete: String,
}

impl Default for ColumnDraft {
    fn default() -> Self {
        Self {
            name: String::new(),
            declared_type: "TEXT".into(),
            not_null: false,
            primary_key: false,
            unique: false,
            default_sql: String::new(),
            references_table: String::new(),
            references_column: String::new(),
            on_delete: "NO ACTION".into(),
        }
    }
}

fn create_table_sql(name: &str, columns: &[ColumnDraft]) -> Result<String, String> {
    let table = crate::logic::d1::quote_identifier(name.trim())?;
    if columns.is_empty() {
        return Err(ts("d1.struct.min_col"));
    }
    let mut seen = std::collections::HashSet::new();
    let mut definitions = Vec::new();
    let primary_columns = columns
        .iter()
        .filter(|column| column.primary_key)
        .map(|column| crate::logic::d1::quote_identifier(column.name.trim()))
        .collect::<Result<Vec<_>, _>>()?;
    for column in columns {
        let name = column.name.trim();
        if !seen.insert(name.to_string()) {
            return Err(tx!("d1.struct.dup_col", name = name));
        }
        let mut definition = format!(
            "{} {}",
            crate::logic::d1::quote_identifier(name)?,
            column.declared_type
        );
        if column.primary_key && primary_columns.len() == 1 {
            definition.push_str(" PRIMARY KEY");
        }
        if column.not_null {
            definition.push_str(" NOT NULL");
        }
        if column.unique {
            definition.push_str(" UNIQUE");
        }
        if !column.default_sql.trim().is_empty() {
            definition.push_str(" DEFAULT ");
            definition.push_str(column.default_sql.trim());
        }
        if !column.references_table.trim().is_empty() || !column.references_column.trim().is_empty()
        {
            if column.references_table.trim().is_empty()
                || column.references_column.trim().is_empty()
            {
                return Err(tx!("d1.ui.reference_pair", name = name));
            }
            if !matches!(
                column.on_delete.as_str(),
                "NO ACTION" | "RESTRICT" | "CASCADE" | "SET NULL" | "SET DEFAULT"
            ) {
                return Err(tx!("d1.ui.delete_action", name = name));
            }
            definition.push_str(&format!(
                " REFERENCES {} ({}) ON DELETE {}",
                crate::logic::d1::quote_identifier(column.references_table.trim())?,
                crate::logic::d1::quote_identifier(column.references_column.trim())?,
                column.on_delete
            ));
        }
        definitions.push(definition);
    }
    if primary_columns.len() > 1 {
        definitions.push(format!("PRIMARY KEY ({})", primary_columns.join(", ")));
    }
    Ok(format!(
        "CREATE TABLE {table} (\n  {}\n)",
        definitions.join(",\n  ")
    ))
}

#[component]
pub fn DatabasesPage() -> impl IntoView {
    let app = use_ap();
    let guidance = crate::onboarding::Tracker::new(app);
    let refresh = RwSignal::new(0u32);
    let selected = RwSignal::new(String::new());
    let search = RwSignal::new(String::new());
    let create_open = RwSignal::new(false);
    let create_name = RwSignal::new(String::new());
    let create_location = RwSignal::new(String::new());
    let busy = RwSignal::new(false);
    let overview = Resource::new(
        move || (app.account().get(), refresh.get()),
        move |_| {
            guidance.observe("d1.database", d1_overview(app.ctx()), |value| {
                crate::onboarding::confirmed(!value.databases.is_empty())
            })
        },
    );
    crate::guidance_snapshot!(guidance, overview, "d1.database", |value| {
        crate::onboarding::confirmed(!value.databases.is_empty())
    });
    let create = move || {
        let input = CreateDatabase {
            name: create_name.get_untracked(),
            primary_location_hint: (!create_location.get_untracked().is_empty())
                .then(|| create_location.get_untracked()),
            jurisdiction: None,
        };
        run(
            app,
            busy,
            guidance.action("d1.database", d1_create_database(app.ctx(), input), |_| {
                crate::onboarding::state::TaskState::Satisfied
            }),
            move |database| {
                selected.set(database.uuid);
                create_open.set(false);
                create_name.set(String::new());
                refresh.update(|value| *value += 1);
                app.ok(&ts("d1.created"));
            },
        );
    };
    view! {
        <Title text=move || format!("{} · FlareArc", ts("d1.title"))/>
        <Show when=move || selected.get().is_empty() fallback=move || view! {
            <DatabaseWorkspace app=app database_id=selected refresh=refresh on_back=Callback::new(move |_| selected.set(String::new()))/>
        }>
            <PageHead title=t("d1.title") sub=t("d1.sub") tooltip="tip.databases">
                <button data-tour="d1.create" class="btn btn--primary" on:click=move |_| create_open.set(true)>
                    <Icon name="plus"/>{t("d1.new")}
                </button>
            </PageHead>
            <section class="d1-overview">
                <div class="d1-overview__toolbar">
                    <div class="search"><Icon name="search"/><input class="input" placeholder=t("d1.search") on:input=move |event| search.set(event_target_value(&event))/></div>
                    <button class="btn btn--icon" aria-label=t("d1.refresh") on:click=move |_| refresh.update(|value| *value += 1)><Icon name="refresh"/></button>
                </div>
                <Suspense fallback=move || view! { <SkeletonRows n=6/> }>
                    {move || overview.get().map(|result| match result {
                        Err(error) => view! { <ErrorState err=error on_retry=Callback::new(move |_| overview.refetch())/> }.into_any(),
                        Ok(data) if data.databases.is_empty() => view! {
                            <EmptyState icon="database" title=t("d1.first_title") body=t("d1.first_body")>
                                <button class="btn btn--primary" on:click=move |_| create_open.set(true)>{t("d1.create")}</button>
                            </EmptyState>
                        }.into_any(),
                        Ok(data) => {
                            let query = search.get().to_ascii_lowercase();
                            let items = data.databases.into_iter().filter(|database| database.name.to_ascii_lowercase().contains(&query)).collect::<Vec<_>>();
                            view! { <div class="d1-db-list" data-tour-list="d1" role="list">
                                {items.into_iter().map(|database| {
                                    let id = database.uuid.clone();
                                    view! { <button data-tour="d1.database.select" data-tour-choice="" class="d1-db-row" role="listitem" on:click=move |_| selected.set(id.clone())>
                                        <span class="d1-db-row__mark"><Icon name="database"/></span>
                                        <span><b>{database.name}</b><code>{database.uuid}</code></span>
                                        <span><small>{t("d1.storage")}</small><strong>{bytes(database.file_size)}</strong></span>
                                        <span><small>{t("d1.region")}</small><strong>{database.running_in_region.or(database.primary_location_hint).unwrap_or_else(|| ts("d1.automatic"))}</strong></span>
                                        <span><small>{t("d1.created_at")}</small><strong>{database.created_at.unwrap_or_else(|| ts("d1.unavailable"))}</strong></span>
                                        <Icon name="chevron-right"/>
                                    </button> }
                                }).collect_view()}
                            </div> }.into_any()
                        }
                    })}
                </Suspense>
            </section>
            <Confirm tour="d1.create.submit" open=create_open title=t("d1.create_title") confirm=t("d1.create") pending=Signal::derive(move || busy.get()) on_confirm=Callback::new(move |_| create())>
                <p class="muted">{t("d1.create_body")}</p>
                <Field tour="d1.create.name" label=t("d1.database_name") hint=t("d1.database_name_hint")>
                    <input class="input input--mono" autocomplete="off" prop:value=move || create_name.get() on:input=move |event| create_name.set(event_target_value(&event))/>
                </Field>
                <Field help="d1.name" label=t("d1.location_hint")>
                    <select class="select" on:change=move |event| create_location.set(event_target_value(&event))>
                        <option value="">{t("d1.automatic")}</option><option value="wnam">{t("d1.location.wnam")}</option><option value="enam">{t("d1.location.enam")}</option><option value="weur">{t("d1.location.weur")}</option><option value="eeur">{t("d1.location.eeur")}</option><option value="apac">{t("d1.location.apac")}</option><option value="oc">{t("d1.location.oc")}</option>
                    </select>
                </Field>
            </Confirm>
        </Show>
    }
}

#[component]
fn DatabaseWorkspace(
    app: Ap,
    database_id: RwSignal<String>,
    refresh: RwSignal<u32>,
    on_back: Callback<()>,
) -> impl IntoView {
    let tab = RwSignal::new("data".to_string());
    let schema_refresh = RwSignal::new(0u32);
    let selected_table = RwSignal::new(String::new());
    let database = Resource::new(
        move || (database_id.get(), refresh.get()),
        move |(id, _)| d1_database(app.ctx(), id),
    );
    let schema = Resource::new(
        move || (database_id.get(), schema_refresh.get()),
        move |(id, _)| d1_schema(app.ctx(), id),
    );
    Effect::new(move |_| {
        if let Some(Ok(value)) = schema.get() {
            if !value
                .tables
                .iter()
                .any(|table| table.name == selected_table.get_untracked())
            {
                selected_table.set(
                    value
                        .tables
                        .first()
                        .map(|table| table.name.clone())
                        .unwrap_or_default(),
                );
            }
        }
    });
    view! {
        <header class="d1-work-head">
            <button class="btn btn--ghost" on:click=move |_| on_back.run(())><Icon name="chevron-left"/>{t("d1.title")}</button>
            <div class="d1-work-head__identity">
                <span class="d1-db-row__mark"><Icon name="database"/></span>
                <div>{move || database.get().and_then(Result::ok).map(|value| view! { <><h1>{value.name}</h1><code>{value.uuid}</code></> })}</div>
            </div>
            <button class="btn btn--primary" on:click=move |_| tab.set("api".into())><Icon name="link"/>{t("d1.connect")}</button>
        </header>
        <div class="d1-workspace">
            <aside class="d1-tree">
                <div class="d1-tree__head"><b>{t("d1.schema")}</b><button class="btn btn--icon" aria-label=t("d1.refresh_schema") on:click=move |_| schema_refresh.update(|value| *value += 1)><Icon name="refresh"/></button></div>
                <Suspense fallback=move || view! { <SkeletonRows n=5/> }>
                    {move || schema.get().map(|result| match result {
                        Err(error) => view! { <p class="error">{error.text()}</p> }.into_any(),
                        Ok(value) if value.tables.is_empty() => view! { <p class="muted d1-tree__empty">{t("d1.no_tables")}</p> }.into_any(),
                        Ok(value) => view! { <div class="d1-tree__group">
                            <span>{t("d1.tables_views")}</span>
                            {value.tables.into_iter().map(|table| { let name = table.name.clone(); let select_name = name.clone(); view! {
                                <button data-active=move || (selected_table.get() == name).to_string() on:click=move |_| { selected_table.set(select_name.clone()); tab.set("data".into()); }>
                                    <Icon name="table" small=true/><span>{table.name}</span><small>{table.columns.len()}</small>
                                </button>
                            }}).collect_view()}
                        </div> }.into_any()
                    })}
                </Suspense>
            </aside>
            <section class="d1-main">
                <nav class="tabs d1-tabs" aria-label=t("d1.workspace")>
                    {[("data","d1.tab.data"),("structure","d1.tab.structure"),("sql","d1.tab.sql"),("relationships","d1.tab.relationships"),("backups","d1.tab.backups"),("usage","d1.tab.usage"),("api","d1.tab.api"),("settings","d1.tab.settings")].into_iter().map(|(id,label)| view! {
                        <button data-tour=match id {"sql"=>"d1.tab.sql","api"=>"d1.tab.connect",_=>""} aria-selected=move || (tab.get() == id).to_string() on:click=move |_| tab.set(id.into())>{t(label)}</button>
                    }).collect_view()}
                </nav>
                <Show when=move || tab.get() == "data"><TableData app=app database_id=database_id selected_table=selected_table schema=schema/></Show>
                <Show when=move || tab.get() == "structure"><Structure app=app database_id=database_id schema=schema refresh=schema_refresh/></Show>
                <Show when=move || tab.get() == "sql"><SqlWorkspace app=app database_id=database_id schema=schema refresh=schema_refresh/></Show>
                <Show when=move || tab.get() == "relationships"><Relationships schema=schema selected_table=selected_table/></Show>
                <Show when=move || tab.get() == "backups"><Backups app=app database_id=database_id database=database/><div class="d1-view d1-import-standalone"><SqlImportPanel app=app database_id=database_id/><CsvImportPanel app=app database_id=database_id/><DriveBackupPanel app=app database_id=database_id/></div></Show>
                <Show when=move || tab.get() == "usage"><Usage app=app database_id=database_id database=database/></Show>
                <Show when=move || tab.get() == "api"><Connect app=app database_id=database_id schema=schema/></Show>
                <Show when=move || tab.get() == "settings"><DatabaseSettings app=app database_id=database_id database=database refresh=refresh on_deleted=Callback::new(move |_| { refresh.update(|value| *value += 1); on_back.run(()); })/></Show>
            </section>
        </div>
    }
}

#[component]
fn DatabaseSettings(
    app: Ap,
    database_id: RwSignal<String>,
    database: Resource<Result<Database, AppError>>,
    refresh: RwSignal<u32>,
    on_deleted: Callback<()>,
) -> impl IntoView {
    let busy = RwSignal::new(false);
    let mode = RwSignal::new("disabled".to_string());
    let delete_open = RwSignal::new(false);
    let confirmation = RwSignal::new(String::new());
    Effect::new(move |_| {
        if let Some(Ok(value)) = database.get() {
            if let Some(value) = value.read_replication.and_then(|value| {
                value
                    .get("mode")
                    .and_then(Value::as_str)
                    .map(str::to_string)
            }) {
                mode.set(value);
            }
        }
    });
    let save = move || {
        run(
            app,
            busy,
            d1_update_database(
                app.ctx(),
                DatabaseSettingsRequest {
                    database_id: database_id.get_untracked(),
                    read_replication_mode: mode.get_untracked(),
                },
            ),
            move |_| {
                refresh.update(|value| *value += 1);
                app.ok(&ts("d1.settings.replication_updated"))
            },
        )
    };
    view! {
        <div class="d1-view" data-view="settings">
            <div class="d1-toolbar"><div><h2>{t("d1.settings.title")}</h2><p>{t("d1.settings.sub")}</p></div></div>
            <section class="panel d1-settings-panel"><div class="panel__head"><div><h3>{t("d1.settings.replication")}</h3><p>{t("d1.settings.replication_body")}</p></div></div><div class="stack"><Field label=t("d1.settings.mode")><select class="select" prop:value=move||mode.get() on:change=move|event|mode.set(event_target_value(&event))><option value="disabled">{t("d1.settings.mode_disabled")}</option><option value="auto">{t("d1.automatic")}</option></select></Field><button class="btn btn--primary" disabled=move||busy.get() on:click=move |_|save()>{t("d1.settings.save")}</button></div></section>
            <section class="panel d1-danger-zone"><div><h3>{t("d1.settings.delete_zone")}</h3><p>{t("d1.settings.delete_zone_body")}</p></div><button class="btn btn--danger" on:click=move |_|delete_open.set(true)>{t("d1.settings.delete_zone")}</button></section>
            <Confirm open=delete_open title=t("d1.settings.delete_title") confirm=t("d1.settings.delete_confirm") danger=true pending=Signal::derive(move||busy.get()) on_confirm=Callback::new(move |_|run(app,busy,d1_delete_database(app.ctx(),database_id.get_untracked(),confirmation.get_untracked()),move|_|{delete_open.set(false);on_deleted.run(());app.ok(&ts("d1.settings.deleted"))}))><p>{t("d1.settings.delete_warning")}</p><Field label=t("d1.settings.type_name")><input class="input input--mono" prop:value=move||confirmation.get() on:input=move|event|confirmation.set(event_target_value(&event))/></Field></Confirm>
        </div>
    }
}

#[component]
fn TableData(
    app: Ap,
    database_id: RwSignal<String>,
    selected_table: RwSignal<String>,
    schema: Resource<Result<Schema, AppError>>,
) -> impl IntoView {
    let page = RwSignal::new(1u32);
    let page_size = RwSignal::new(DEFAULT_PAGE_SIZE);
    let reload = RwSignal::new(0u32);
    let filter_column = RwSignal::new(String::new());
    let filter_operator = RwSignal::new("contains".to_string());
    let filter_value = RwSignal::new(String::new());
    let filters = RwSignal::new(Vec::<Filter>::new());
    let sort_column = RwSignal::new(String::new());
    let sort_desc = RwSignal::new(false);
    let editor_open = RwSignal::new(false);
    let editor_values = RwSignal::new(Vec::<(String, CellInput)>::new());
    let editor_identity = RwSignal::new(Vec::<(String, CellInput)>::new());
    let editor_original = RwSignal::new(Vec::<(String, CellInput)>::new());
    let busy = RwSignal::new(false);
    let selected_rows = RwSignal::new(Vec::<Vec<(String, CellInput)>>::new());
    let bulk_open = RwSignal::new(false);
    let bulk_confirmation = RwSignal::new(String::new());
    let previous_table = RwSignal::new(String::new());
    Effect::new(move |_| {
        let table = selected_table.get();
        if previous_table.get_untracked() != table {
            previous_table.set(table);
            page.set(1);
            filters.set(vec![]);
            filter_column.set(String::new());
            filter_value.set(String::new());
            sort_column.set(String::new());
            sort_desc.set(false);
            selected_rows.set(vec![]);
            editor_open.set(false);
            bulk_open.set(false);
            bulk_confirmation.set(String::new());
        }
    });
    let rows = Resource::new(
        move || {
            let table = selected_table.get();
            let table_ready = schema
                .get()
                .and_then(Result::ok)
                .is_some_and(|value| value.tables.iter().any(|candidate| candidate.name == table));
            (
                database_id.get(),
                table,
                table_ready,
                page.get(),
                page_size.get(),
                filters.get(),
                sort_column.get(),
                sort_desc.get(),
                reload.get(),
            )
        },
        move |(database_id, table, table_ready, page, page_size, filters, sort, desc, _)| async move {
            if !table_ready {
                return Ok(ResultGrid::default());
            }
            let sorts = if sort.is_empty() {
                vec![]
            } else {
                vec![Sort {
                    column: sort,
                    direction: if desc {
                        SortDirection::Desc
                    } else {
                        SortDirection::Asc
                    },
                }]
            };
            d1_page_rows(
                app.ctx(),
                PageRows {
                    database_id,
                    table,
                    columns: vec![],
                    filters,
                    sorts,
                    page,
                    page_size,
                },
            )
            .await
        },
    );
    let current_table = move || {
        schema.get().and_then(Result::ok).and_then(|value| {
            value
                .tables
                .into_iter()
                .find(|table| table.name == selected_table.get())
        })
    };
    let open_insert = move || {
        if let Some(table) = current_table() {
            editor_identity.set(vec![]);
            editor_original.set(vec![]);
            editor_values.set(
                table
                    .columns
                    .into_iter()
                    .filter(|column| !column.generated && column.hidden == 0)
                    .map(|column| (column.name, CellInput::Text(String::new())))
                    .collect(),
            );
            editor_open.set(true);
        }
    };
    let editor_title: Signal<String> = Signal::derive(move || {
        if editor_identity.get().is_empty() {
            ts("d1.data.add_row")
        } else {
            ts("d1.data.edit_row")
        }
    });
    let save = move || {
        let input = RowMutation {
            database_id: database_id.get_untracked(),
            table: selected_table.get_untracked(),
            identity: editor_identity.get_untracked(),
            values: editor_values.get_untracked(),
            original: editor_original.get_untracked(),
        };
        let done = move |_| {
            editor_open.set(false);
            reload.update(|value| *value += 1);
            app.ok(&ts("d1.data.row_saved"));
        };
        if input.identity.is_empty() {
            run(app, busy, d1_insert_row(app.ctx(), input), done);
        } else {
            run(app, busy, d1_update_row(app.ctx(), input), done);
        }
    };
    let toggle_row = move |identity: Vec<(String, CellInput)>, checked: bool| {
        selected_rows.update(|items| {
            items.retain(|item| item != &identity);
            if checked {
                items.push(identity);
            }
        })
    };
    let bulk_delete = move || {
        let input = BulkDeleteRequest {
            database_id: database_id.get_untracked(),
            table: selected_table.get_untracked(),
            identities: selected_rows.get_untracked(),
            confirmation: bulk_confirmation.get_untracked(),
        };
        run(
            app,
            busy,
            d1_bulk_delete_rows(app.ctx(), input),
            move |value| {
                bulk_open.set(false);
                bulk_confirmation.set(String::new());
                selected_rows.set(vec![]);
                reload.update(|value| *value += 1);
                if let Some(warning) = value.warning {
                    app.toast(false, &warning)
                } else {
                    app.ok(&tx!("d1.data.deleted_rows", n = value.affected))
                }
            },
        );
    };
    let export_page = move |format: &'static str| {
        let Some(Ok(grid)) = rows.get_untracked() else {
            return;
        };
        let table = selected_table.get_untracked();
        run(
            app,
            busy,
            d1_export_grid(
                app.ctx(),
                grid,
                format!("{table}-page-{}", page.get_untracked()),
                format.into(),
            ),
            move |file| {
                #[cfg(feature = "hydrate")]
                download_base64(file.filename, file.content_base64, file.mime);
                app.ok(&ts("d1.data.exported"));
            },
        );
    };
    view! {
        <div class="d1-view" data-view="data">
            <div class="d1-toolbar">
                <div><h2>{move || if selected_table.get().is_empty() { ts("d1.data.table_title") } else { selected_table.get() }}</h2><p>{move || current_table().map(|table| if table.stable_identity.is_empty() { ts("d1.data.readonly_note") } else { ts("d1.data.edit_hint") }).unwrap_or_else(|| ts("d1.data.choose_table"))}</p></div>
                <div class="actions"><button class="btn btn--secondary" disabled=move||rows.get().is_none() on:click=move |_|export_page("csv")><Icon name="download"/>{t("d1.data.csv_page")}</button><button class="btn btn--secondary" disabled=move||rows.get().is_none() on:click=move |_|export_page("json")><Icon name="code"/>{t("d1.data.json_page")}</button><button class="btn btn--secondary" on:click=move |_| reload.update(|value| *value += 1)><Icon name="refresh"/>{t("d1.refresh")}</button><button class="btn btn--primary" disabled=move || current_table().is_none_or(|table| !table.writable) on:click=move |_| open_insert()><Icon name="plus"/>{t("d1.data.add_row")}</button></div>
            </div>
            <div class="d1-filterbar">
                <select class="select" aria-label=t("d1.data.filter_col") on:change=move |event| filter_column.set(event_target_value(&event))><option value="">{t("d1.data.filter_col")}</option>{move || current_table().map(|table| table.columns.into_iter().map(|column| view! { <option value=column.name.clone()>{column.name.clone()}</option> }).collect_view())}</select>
                <select class="select" aria-label=t("d1.data.filter_op") on:change=move|event|filter_operator.set(event_target_value(&event))><option value="contains">{t("d1.ui.contains")}</option><option value="starts_with">{t("d1.ui.starts_with")}</option><option value="eq">{t("d1.ui.equals")}</option><option value="ne">{t("d1.ui.does_not_equal")}</option><option value="lt">{t("d1.ui.less_than")}</option><option value="lte">{t("d1.ui.at_most")}</option><option value="gt">{t("d1.ui.greater_than")}</option><option value="gte">{t("d1.ui.at_least")}</option><option value="is_null">{t("d1.ui.is_null")}</option><option value="is_not_null">{t("d1.ui.is_not_null")}</option></select>
                <input class="input" placeholder=move || ts("d1.data.filter_value") prop:value=move || filter_value.get() on:input=move |event| filter_value.set(event_target_value(&event))/>
                <button class="btn btn--secondary" disabled=move || filter_column.get().is_empty() on:click=move |_| { let operator=match filter_operator.get_untracked().as_str(){"starts_with"=>FilterOperator::StartsWith,"eq"=>FilterOperator::Eq,"ne"=>FilterOperator::Ne,"lt"=>FilterOperator::Lt,"lte"=>FilterOperator::Lte,"gt"=>FilterOperator::Gt,"gte"=>FilterOperator::Gte,"is_null"=>FilterOperator::IsNull,"is_not_null"=>FilterOperator::IsNotNull,_=>FilterOperator::Contains};let value=(!matches!(operator,FilterOperator::IsNull|FilterOperator::IsNotNull)).then(||CellInput::Text(filter_value.get_untracked()));filters.set(vec![Filter { column: filter_column.get_untracked(), operator, value }]); page.set(1); }><Icon name="search"/>{t("d1.data.apply_filter")}</button>
                <Show when=move || !filters.get().is_empty()><button class="btn btn--ghost" on:click=move |_| { filters.set(vec![]); filter_value.set(String::new()); }><Icon name="x"/>{t("d1.data.clear")}</button></Show>
                <span class="d1-filterbar__space"></span>
                <select class="select" aria-label=t("d1.data.sort_col") on:change=move |event| { sort_column.set(event_target_value(&event)); page.set(1); }><option value="">{t("d1.data.default_order")}</option>{move || current_table().map(|table| table.columns.into_iter().map(|column| view! { <option value=column.name.clone()>{column.name.clone()}</option> }).collect_view())}</select>
                <button class="btn btn--icon" aria-label=t("d1.data.reverse_sort") aria-pressed=move || sort_desc.get().to_string() on:click=move |_| sort_desc.update(|value| *value = !*value)><Icon name=if sort_desc.get() { "arrow-down" } else { "arrow-up" }/></button>
            </div>
            <Show when=move||!selected_rows.get().is_empty()><div class="d1-selection-bar" role="status"><b>{move||tx!("d1.data.rows_selected",n=selected_rows.get().len())}</b><span>{t("d1.data.select_hint")}</span><button class="btn btn--ghost" on:click=move |_|selected_rows.set(vec![])>{t("d1.data.clear")}</button><button class="btn btn--danger" on:click=move |_|bulk_open.set(true)><Icon name="trash"/>{t("d1.data.delete_selected")}</button></div></Show>
            <Suspense fallback=move || view! { <div class="d1-grid-skeleton"><SkeletonRows n=8/></div> }>
                {move || rows.get().map(|result| match result {
                    Err(error) => view! { <ErrorState err=error on_retry=Callback::new(move |_| rows.refetch())/> }.into_any(),
                    Ok(_) if selected_table.get().is_empty() => view! { <EmptyState icon="table" title=t("d1.data.no_tables_title") body=t("d1.data.no_tables_body")/> }.into_any(),
                    Ok(grid) if grid.columns.is_empty() => view! { <EmptyState icon="table" title=t("d1.data.no_rows_title") body=t("d1.data.no_rows_body")/> }.into_any(),
                    Ok(grid) => {
                        let columns = grid.columns.clone();
                        let row_count = grid.rows.len();
                        let has_more = grid.has_more;
                        let identity_columns = current_table().map(|table| table.stable_identity).unwrap_or_default();
                        view! { <>
                            {grid.warning.map(|warning| view! { <div class="inline-note"><Icon name="info"/><p>{warning}</p></div> })}
                            <div class="d1-grid-wrap" tabindex="0"><table class="d1-grid"><thead><tr><th class="d1-grid__select"><span class="sr-only">{t("d1.data.select_row")}</span></th><th class="d1-grid__rowno">"#"</th>{columns.iter().map(|column| view! { <th>{column.clone()}</th> }).collect_view()}<th class="d1-grid__actions"><span class="sr-only">{t("d1.ui.row_actions")}</span></th></tr></thead><tbody>
                                {grid.rows.into_iter().enumerate().map(|(index,row)| {
                                    let values = columns.iter().cloned().zip(row.iter().cloned()).map(|(name,value)| (name, value_to_cell(value))).collect::<Vec<_>>();
                                    let edit_values = values.clone();
                                    let identity = values.iter().filter(|(name,_)| identity_columns.contains(name)).cloned().collect::<Vec<_>>();
                                    let edit_identity = identity.clone();
                                    let delete_identity = identity.clone();
                                    let select_identity = identity.clone();
                                    let checked_identity = identity.clone();
                                    let editable_identity_columns = identity_columns.clone();
                                    view! { <tr><td class="d1-grid__select"><input type="checkbox" aria-label=tx!("d1.data.select_row_n",n=index+1) disabled=select_identity.is_empty() checked=move||selected_rows.get().contains(&checked_identity) on:change=move|event|toggle_row(select_identity.clone(),event_target_checked(&event))/></td><td class="d1-grid__rowno">{(page.get() - 1) * page_size.get() + index as u32 + 1}</td>{row.into_iter().map(|value| { let title=value_text(&value); view! { <td title=title>{render_value(value)}</td> } }).collect_view()}<td class="d1-grid__actions"><button class="btn btn--icon" aria-label=ts("d1.data.edit_row") disabled=edit_identity.is_empty() on:click=move |_| { editor_identity.set(edit_identity.clone()); editor_original.set(edit_values.clone()); editor_values.set(edit_values.iter().filter(|(name,_)| !editable_identity_columns.contains(name)).cloned().collect()); editor_open.set(true); }><Icon name="edit"/></button><button class="btn btn--icon" aria-label=ts("d1.data.delete_row") disabled=delete_identity.is_empty() on:click=move |_| { let input = RowMutation { database_id: database_id.get_untracked(), table: selected_table.get_untracked(), identity: delete_identity.clone(), values: vec![], original: vec![] }; run(app, busy, d1_delete_row(app.ctx(), input), move |_| { reload.update(|value| *value += 1); app.ok(&ts("d1.data.row_deleted")); }); }><Icon name="trash"/></button></td></tr> }
                                }).collect_view()}
                            </tbody></table></div>
                            <div class="d1-pager"><span>{move||tx!("d1.data.page_info",page=page.get(),rows=row_count)}</span><select class="select" aria-label=ts("d1.data.rows_per_page") on:change=move |event| { page_size.set(event_target_value(&event).parse().unwrap_or(50)); page.set(1); }><option value="25">{tx!("d1.data.rows_n",n=25)}</option><option value="50" selected>{tx!("d1.data.rows_n",n=50)}</option><option value="100">{tx!("d1.data.rows_n",n=100)}</option><option value="200">{tx!("d1.data.rows_n",n=200)}</option></select><button class="btn btn--secondary" disabled=move || page.get() <= 1 on:click=move |_| page.update(|value| *value = value.saturating_sub(1).max(1))>{t("d1.data.prev")}</button><button class="btn btn--secondary" disabled=!has_more on:click=move |_| page.update(|value| *value += 1)>{t("d1.data.next")}</button></div>
                        </> }.into_any()
                    }
                })}
            </Suspense>
            <Drawer open=editor_open title=editor_title sub=selected_table.get_untracked() wide=true>
                <div class="d1-row-editor"><p class="muted">{t("d1.data.editor_hint")}</p>
                    <For each=move || editor_values.get() key=|(name,_)| name.clone() let:item>
                        {{
                            let name = item.0.clone();
                            let select_name = name.clone();
                            let prop_name = name.clone();
                            let value_name = name.clone();
                            let disabled_name = name.clone();
                            let input_name = name.clone();
                            view! { <div class="d1-cell-field"><label>{name}</label><select class="select" prop:value=move || match editor_values.get().into_iter().find(|(col,_)| col==&prop_name).map(|(_,v)|v){Some(CellInput::Null)=>"null",Some(CellInput::Default)=>"default",Some(CellInput::Integer(_))=>"integer",Some(CellInput::Real(_))=>"real",_=>"text"} on:change=move |event| { let mode=event_target_value(&event); editor_values.update(|items| if let Some((_,value))=items.iter_mut().find(|(column,_)| column==&select_name){*value=match mode.as_str(){"null"=>CellInput::Null,"default"=>CellInput::Default,"integer"=>CellInput::Integer(String::new()),"real"=>CellInput::Real(String::new()),_=>CellInput::Text(String::new())}}) }><option value="text">{t("d1.ui.text")}</option><option value="integer">{t("d1.ui.integer")}</option><option value="real">{t("d1.ui.real")}</option><option value="null">"NULL"</option><option value="default">"DEFAULT"</option></select><input class="input input--mono" prop:value=move || editor_values.get().into_iter().find(|(column,_)| column==&value_name).map(|(_,value)| cell_text(&value)).unwrap_or_default() disabled=move || editor_values.get().into_iter().find(|(column,_)| column==&disabled_name).is_some_and(|(_,value)| matches!(value,CellInput::Null|CellInput::Default)) on:input=move |event| { let raw=event_target_value(&event); editor_values.update(|items| if let Some((_,value))=items.iter_mut().find(|(column,_)| column==&input_name){*value=match value{CellInput::Integer(_)=>{let f:String=raw.chars().enumerate().filter(|&(i,c)|c.is_ascii_digit()||(i==0&&c=='-')).map(|(_,c)|c).collect();CellInput::Integer(f)},CellInput::Real(_)=>{let mut dot=false;let f:String=raw.chars().enumerate().filter(|&(i,c)|{if c.is_ascii_digit(){return true;}if c=='-'&&i==0{return true;}if c=='.'&&!dot{dot=true;return true;}false}).map(|(_,c)|c).collect();CellInput::Real(f)},_=>CellInput::Text(raw)}}) }/></div> }
                        }}
                    </For>
                    <div class="drawer__foot"><button class="btn btn--secondary" on:click=move |_| editor_open.set(false)>{t("d1.data.cancel")}</button><button class="btn btn--primary" class:is-busy=move || busy.get() disabled=move || busy.get() on:click=move |_| save()>{t("d1.data.save_row")}</button></div>
                </div>
            </Drawer>
            <Confirm open=bulk_open title=t("d1.data.bulk_title") confirm=t("d1.data.bulk_confirm") danger=true pending=Signal::derive(move||busy.get()) on_confirm=Callback::new(move |_|bulk_delete())><p>{move||tx!("d1.data.bulk_body",n=selected_rows.get().len(),table=selected_table.get())}</p><Field help="d1.schema" label=t("d1.struct.table_name_label")><input class="input input--mono" prop:value=move||bulk_confirmation.get() on:input=move|event|bulk_confirmation.set(event_target_value(&event))/></Field></Confirm>
        </div>
    }
}

fn value_to_cell(value: serde_json::Value) -> CellInput {
    match value {
        serde_json::Value::Null => CellInput::Null,
        serde_json::Value::String(value) => CellInput::Text(value),
        serde_json::Value::Number(value) if value.is_i64() || value.is_u64() => {
            CellInput::Integer(value.to_string())
        }
        serde_json::Value::Number(value) => CellInput::Real(value.to_string()),
        serde_json::Value::Bool(value) => CellInput::Boolean(value),
        value => CellInput::Text(value.to_string()),
    }
}
fn cell_text(value: &CellInput) -> String {
    match value {
        CellInput::Text(value)
        | CellInput::Integer(value)
        | CellInput::Real(value)
        | CellInput::BlobBase64(value) => value.clone(),
        CellInput::Boolean(value) => value.to_string(),
        CellInput::Null => "NULL".into(),
        CellInput::Default => "DEFAULT".into(),
    }
}
fn value_text(value: &serde_json::Value) -> String {
    match value {
        serde_json::Value::Null => "NULL".into(),
        serde_json::Value::String(value) => value.clone(),
        value => value.to_string(),
    }
}
fn render_value(value: serde_json::Value) -> impl IntoView {
    match value {
        serde_json::Value::Null => view! {<span class="d1-null">"NULL"</span>}.into_any(),
        serde_json::Value::String(value) if value.is_empty() => {
            view! {<span class="d1-empty">{t("d1.ui.empty")}</span>}.into_any()
        }
        serde_json::Value::String(value) => view! {<span>{value}</span>}.into_any(),
        serde_json::Value::Bool(value) => {
            view! {<span class="d1-bool">{value.to_string()}</span>}.into_any()
        }
        value => view! {<code>{value.to_string()}</code>}.into_any(),
    }
}

#[component]
fn Structure(
    app: Ap,
    database_id: RwSignal<String>,
    schema: Resource<Result<Schema, AppError>>,
    refresh: RwSignal<u32>,
) -> impl IntoView {
    let designer_open = RwSignal::new(false);
    let table_name = RwSignal::new(String::new());
    let columns = RwSignal::new(vec![
        ColumnDraft {
            name: "id".into(),
            declared_type: "INTEGER".into(),
            primary_key: true,
            ..Default::default()
        },
        ColumnDraft {
            name: "name".into(),
            not_null: true,
            ..Default::default()
        },
    ]);
    let preview = RwSignal::new(None::<SchemaPreview>);
    let error = RwSignal::new(String::new());
    let busy = RwSignal::new(false);
    let schema_confirm_open = RwSignal::new(false);
    let advanced_sql = RwSignal::new(String::new());
    let preview_create = move || {
        error.set(String::new());
        match create_table_sql(&table_name.get_untracked(), &columns.get_untracked()) {
            Err(message) => error.set(message),
            Ok(sql) => {
                advanced_sql.set(sql.clone());
                let database_id = database_id.get_untracked();
                leptos::task::spawn_local(async move {
                    match d1_preview_schema(SchemaChange {
                        database_id,
                        statements: vec![sql],
                        confirmed: false,
                    })
                    .await
                    {
                        Ok(value) => preview.set(Some(value)),
                        Err(value) => error.set(value.text()),
                    }
                });
            }
        }
    };
    let preview_advanced = move || {
        error.set(String::new());
        let statement = advanced_sql.get_untracked();
        if statement.trim().is_empty() {
            error.set(ts("d1.struct.empty_error"));
            return;
        }
        let database_id = database_id.get_untracked();
        leptos::task::spawn_local(async move {
            match d1_preview_schema(SchemaChange {
                database_id,
                statements: vec![statement],
                confirmed: false,
            })
            .await
            {
                Ok(value) if value.unsupported.is_empty() => preview.set(Some(value)),
                Ok(value) => error.set(value.unsupported.join("; ")),
                Err(value) => error.set(value.text()),
            }
        });
    };
    let apply = move |confirmed: bool| {
        let Some(value) = preview.get_untracked() else {
            return;
        };
        let destructive = value.destructive;
        if destructive && !confirmed {
            schema_confirm_open.set(true);
            return;
        }
        run(
            app,
            busy,
            d1_apply_schema(
                app.ctx(),
                SchemaChange {
                    database_id: database_id.get_untracked(),
                    statements: vec![value.sql],
                    confirmed,
                },
            ),
            move |_| {
                designer_open.set(false);
                preview.set(None);
                refresh.update(|value| *value += 1);
                app.ok(&ts("d1.struct.schema_updated"));
            },
        );
    };
    view! {
        <div data-tour="d1.structure" class="d1-view" data-view="structure">
            <div class="d1-toolbar"><div><h2>{t("d1.struct.title")}</h2><p>{t("d1.struct.sub")}</p></div><button class="btn btn--primary" on:click=move |_| designer_open.set(true)><Icon name="plus"/>{t("d1.struct.create_table")}</button></div>
            <Suspense fallback=move || view! { <SkeletonRows n=6/> }>{move || schema.get().map(|result| match result {
                Err(value)=>view!{<ErrorState err=value/>}.into_any(),
                Ok(value)=>view!{<><div class="d1-structure-list">{value.tables.into_iter().map(|table| view!{<details class="d1-structure" open><summary><span><Icon name="table"/><b>{table.name.clone()}</b><small>{tx!("d1.ui.columns",kind=table.object_type,n=table.columns.len())}</small></span><span class="row">{table.strict.then(||view!{<Badge tone="neutral" text=t("d1.struct.flag_strict")/>})}{table.without_rowid.then(||view!{<Badge tone="neutral" text=t("d1.struct.flag_no_rowid")/>})}<Icon name="chevron-right"/></span></summary><div class="d1-columns"><div class="d1-columns__head"><span>{t("d1.struct.col_header")}</span><span>{t("d1.struct.type_header")}</span><span>{t("d1.struct.rules_header")}</span><span>{t("d1.struct.default_header")}</span></div>{table.columns.into_iter().map(|column|view!{<div><code>{column.name}</code><span>{if column.declared_type.is_empty(){column.affinity}else{column.declared_type}}</span><span class="row">{(column.pk_order>0).then(||view!{<Badge tone="ok" text=Signal::derive(move||format!("PK {}",column.pk_order))/>})}{column.not_null.then(||view!{<Badge tone="neutral" text=t("d1.struct.not_null")/>})}{column.generated.then(||view!{<Badge tone="neutral" text=t("d1.struct.generated")/>})}</span><code>{column.default_sql.unwrap_or_else(||"—".into())}</code></div>}).collect_view()}</div>{table.sql.map(|sql|view!{<details class="d1-ddl"><summary>{t("d1.struct.definition_sql")}</summary><CopyBox text=Signal::derive(move||sql.clone())/></details>})}</details>}).collect_view()}</div><section class="d1-schema-objects"><div><h3>{t("d1.struct.indexes")}</h3>{value.indexes.into_iter().map(|index|{let definition=index.sql.clone();view!{<article><span><Icon name="search"/><div><b>{index.name}</b><small>{format!("{} · {}{}",index.table,index.columns.join(", "),if index.unique{" · UNIQUE"}else{""})}</small></div></span>{definition.map(|sql|view!{<CopyButton text=Signal::derive(move||sql.clone())/>})}</article>}}).collect_view()}</div><div><h3>{t("d1.struct.triggers")}</h3>{value.triggers.into_iter().map(|trigger|{let definition=trigger.sql.clone();view!{<article><span><Icon name="activity"/><div><b>{trigger.name}</b><small>{trigger.table}</small></div></span>{definition.map(|sql|view!{<CopyButton text=Signal::derive(move||sql.clone())/>})}</article>}}).collect_view()}</div></section></>}.into_any()
            })}</Suspense>
            <Drawer open=designer_open title=t("d1.struct.create_title") sub=ts("d1.struct.designer_sub") wide=true>
                <div class="d1-designer">
                    <Field help="d1.schema" label=t("d1.struct.table_name_label")><input class="input input--mono" prop:value=move || table_name.get() on:input=move |event| { table_name.set(event_target_value(&event)); preview.set(None); }/></Field>
                    <div class="d1-designer__columns"><div class="d1-designer__head"><span>{t("d1.struct.col_header")}</span><span>{t("d1.struct.type_header")}</span><span>{t("d1.struct.rules_header")}</span><span>{t("d1.struct.default_header")}</span><span></span></div>
                        <For each=move || columns.get().into_iter().enumerate() key=|(index,_)| *index let:item>{let index=item.0;view!{<div class="d1-designer__column"><input class="input input--mono" aria-label=ts("d1.struct.col_name_aria") prop:value=item.1.name on:input=move|event|{let value=event_target_value(&event);columns.update(|items|if let Some(item)=items.get_mut(index){item.name=value});preview.set(None)}/><select class="select" aria-label=ts("d1.struct.col_type_aria") prop:value=item.1.declared_type on:change=move|event|{let value=event_target_value(&event);columns.update(|items|if let Some(item)=items.get_mut(index){item.declared_type=value});preview.set(None)}>{["INTEGER","TEXT","REAL","BLOB","NUMERIC","BOOLEAN","DATE","JSON"].into_iter().map(|value|view!{<option value=value>{value}</option>}).collect_view()}</select><div class="d1-column-flags"><label><input type="checkbox" checked=item.1.primary_key on:change=move|event|{let checked=event_target_checked(&event);columns.update(|items|if let Some(item)=items.get_mut(index){item.primary_key=checked})}/>{t("d1.ui.pk")}</label><label><input type="checkbox" checked=item.1.not_null on:change=move|event|{let checked=event_target_checked(&event);columns.update(|items|if let Some(item)=items.get_mut(index){item.not_null=checked})}/>{t("d1.ui.required")}</label><label><input type="checkbox" checked=item.1.unique on:change=move|event|{let checked=event_target_checked(&event);columns.update(|items|if let Some(item)=items.get_mut(index){item.unique=checked})}/>{t("d1.ui.unique")}</label></div><input class="input input--mono" aria-label=ts("d1.struct.default_sql_aria") placeholder=ts("d1.struct.no_default") prop:value=item.1.default_sql on:input=move|event|{let value=event_target_value(&event);columns.update(|items|if let Some(item)=items.get_mut(index){item.default_sql=value});preview.set(None)}/><button class="btn btn--icon" aria-label=ts("d1.struct.remove_col") disabled=move||columns.get().len()<=1 on:click=move |_|columns.update(|items|{if items.len()>1{items.remove(index);}})><Icon name="trash"/></button></div>}}</For>
                    </div>
                    <button class="btn btn--secondary" on:click=move |_| columns.update(|items| items.push(ColumnDraft::default()))><Icon name="plus"/>{t("d1.struct.add_col")}</button>
                    <details class="d1-schema-advanced"><summary>{t("d1.struct.advanced_title")}</summary><p class="muted">{t("d1.struct.advanced_body")}</p><textarea class="input input--mono" rows="7" placeholder="CREATE INDEX idx_orders_status ON orders(status);" prop:value=move||advanced_sql.get() on:input=move|event|{advanced_sql.set(event_target_value(&event));preview.set(None)}></textarea><button class="btn btn--secondary" on:click=move |_|preview_advanced()>{t("d1.struct.preview_advanced")}</button></details>
                    <Show when=move || !error.get().is_empty()><p class="error">{move || error.get()}</p></Show>
                    <Show when=move || preview.get().is_some()>{move || preview.get().map(|value|view!{<div class="d1-schema-preview"><div><b>{t("d1.struct.sql_preview")}</b><span>{t("d1.struct.runs_after_confirm")}</span></div><CopyBox text=Signal::derive(move||value.sql.clone())/>{value.warnings.into_iter().map(|warning|view!{<div class="inline-note"><Icon name="alert"/><p>{warning}</p></div>}).collect_view()}</div>})}</Show>
                    <div class="drawer__foot"><button class="btn btn--secondary" on:click=move |_| designer_open.set(false)>{t("d1.struct.cancel")}</button><button class="btn btn--secondary" on:click=move |_| preview_create()>{t("d1.struct.preview_btn")}</button><button class="btn btn--primary" disabled=move || preview.get().is_none() || busy.get() on:click=move |_| apply(false)>{t("d1.struct.apply_btn")}</button></div>
                </div>
            </Drawer>
            <Confirm open=schema_confirm_open title=t("d1.struct.destructive_title") confirm=t("d1.struct.destructive_confirm") danger=true pending=Signal::derive(move||busy.get()) on_confirm=Callback::new(move |_|{schema_confirm_open.set(false);apply(true)})><p>{t("d1.struct.destructive_body")}</p>{move||preview.get().map(|value|view!{<CopyBox text=Signal::derive(move||value.sql.clone())/>})}</Confirm>
        </div>
    }
}

#[component]
fn SqlWorkspace(
    app: Ap,
    database_id: RwSignal<String>,
    schema: Resource<Result<Schema, AppError>>,
    refresh: RwSignal<u32>,
) -> impl IntoView {
    let guidance = crate::onboarding::Tracker::new(app);
    let sql_text = RwSignal::new("SELECT name, type\nFROM sqlite_schema\nWHERE name NOT LIKE 'sqlite_%'\n  AND name NOT GLOB '_cf_*'\nORDER BY type, name\nLIMIT 100;".to_string());
    let host = NodeRef::<leptos::html::Div>::new();
    let hidden = NodeRef::<leptos::html::Textarea>::new();
    let result = RwSignal::new(None::<SqlResult>);
    let error = RwSignal::new(String::new());
    let busy = RwSignal::new(false);
    let confirm_open = RwSignal::new(false);
    let pending_sql = RwSignal::new(String::new());
    let explain = RwSignal::new(false);
    let params_text = RwSignal::new(String::new());
    let show_params = RwSignal::new(false);
    let history = RwSignal::new(Vec::<String>::new());
    let saved = RwSignal::new(Vec::<(String, String)>::new());
    let run_sql = move |confirmed: bool| {
        #[cfg(feature = "hydrate")]
        let selection = host
            .get()
            .map(|value| sql_selection(value.unchecked_into()))
            .unwrap_or_default();
        #[cfg(not(feature = "hydrate"))]
        let selection = String::new();
        let statement = if !selection.trim().is_empty() {
            selection
        } else {
            sql_text.get_untracked()
        };
        if statement.trim().is_empty() {
            return;
        }
        error.set(String::new());
        pending_sql.set(statement.clone());
        let params = params_text
            .get_untracked()
            .lines()
            .map(|value| CellInput::Text(value.to_string()))
            .collect();
        let request = SqlRequest {
            database_id: database_id.get_untracked(),
            sql: statement.clone(),
            params,
            raw: true,
            explain: explain.get_untracked(),
            confirmed_write: confirmed,
        };
        history.update(|values| {
            if values.first() != Some(&statement) {
                values.insert(0, statement.clone());
                values.truncate(100)
            }
        });
        let app_error = app;
        if busy.get_untracked() {
            return;
        }
        busy.set(true);
        leptos::task::spawn_local(async move {
            match guidance
                .action("d1.query", d1_execute_sql(app.ctx(), request), |value| {
                    crate::onboarding::confirmed(!value.statements.is_empty())
                })
                .await
            {
                Ok(value) => {
                    if value.schema_changed {
                        refresh.update(|value| *value += 1)
                    }
                    result.set(Some(value));
                    app.ok(&ts("d1.sql.completed"))
                }
                Err(AppError::Conflict(message)) if message.contains("confirm") => {
                    error.set(String::new());
                    confirm_open.set(true)
                }
                Err(value) => {
                    error.set(value.text());
                    app_error.fail(&value)
                }
            }
            busy.set(false);
        });
    };
    Effect::new(move |_| {
        let Some(host) = host.get() else { return };
        let Some(hidden) = hidden.get() else { return };
        let schema_json = schema
            .get()
            .and_then(Result::ok)
            .and_then(|value| serde_json::to_string(&value).ok())
            .unwrap_or_else(|| "{}".into());
        #[cfg(feature = "hydrate")]
        mount_sql_editor(
            host.unchecked_into(),
            hidden.unchecked_into(),
            schema_json,
            "d1-run-sql".into(),
        );
    });
    view! {
        <div data-tour="d1.sql" class="d1-view d1-sql" data-view="sql">
            <div class="d1-toolbar"><div><h2>{t("d1.sql.title")}</h2><p>{t("d1.sql.sub")}</p></div><div class="actions"><button type="button" class="btn btn--secondary" on:click=move |_|show_params.update(|value|*value=!*value)><Icon name="settings"/>{t("d1.sql.parameters")}</button><button type="button" class="btn btn--secondary" on:click=move |_|saved.update(|values|values.push((tx!("d1.sql.saved_name",n=values.len()+1),sql_text.get_untracked())))><Icon name="bookmark"/>{t("d1.sql.save")}</button><button type="button" class="btn btn--secondary" on:click=move |_| { explain.set(true); run_sql(false); explain.set(false); }><Icon name="activity"/>{t("d1.sql.explain")}</button><button data-tour="d1.query.run" id="d1-run-sql" type="button" class="btn btn--primary" class:is-busy=move||busy.get() disabled=move||busy.get() on:click=move |event| { event.prevent_default(); event.stop_propagation(); run_sql(false); }><Icon name="rocket"/>{t("d1.sql.run")}</button></div></div>
            <Show when=move||show_params.get()><section class="d1-parameter-drawer"><div><h3>{t("d1.sql.params_title")}</h3><p>{t("d1.sql.params_body")}</p></div><textarea class="input input--mono" rows="5" placeholder={"north\nactive"} prop:value=move||params_text.get() on:input=move|event|params_text.set(event_target_value(&event))></textarea><small>{move||tx!("d1.sql.value_count",n=if params_text.get().is_empty(){0}else{params_text.get().lines().count()})}</small></section></Show>
            <div class="d1-editor-frame"><div class="d1-editor-tabs"><button type="button" aria-selected="true"><span></span>{t("d1.sql.query")}<i>"●"</i></button><button type="button" class="btn btn--icon" aria-label=t("d1.sql.new_tab")><Icon name="plus"/></button><span></span><small>"SQLite · D1"</small></div><div class="d1-editor" node_ref=host></div><textarea class="sr-only" node_ref=hidden prop:value=move||sql_text.get() on:input=move|event|sql_text.set(event_target_value(&event))></textarea><div class="d1-editor-status"><span>{t("d1.sql.shortcut")}</span><span>{move||tx!("d1.sql.bytes",n=sql_text.get().len())}</span></div></div>
            <Show when=move||!error.get().is_empty()><div class="inline-note inline-note--bad"><Icon name="alert"/><div><b>{t("d1.sql.failed")}</b><p>{move||error.get()}</p></div></div></Show>
            <SqlResults app=app result=result/>
            <div class="d1-query-library"><details><summary>{t("d1.sql.history")}</summary>{move||history.get().into_iter().map(|sql|{let copy=sql.clone();view!{<article><code>{sql}</code><CopyButton text=Signal::derive(move||copy.clone())/></article>}}).collect_view()}</details><details><summary>{t("d1.sql.saved")}</summary>{move||saved.get().into_iter().map(|(name,sql)|{let copy=sql.clone();view!{<article><b>{name}</b><code>{sql}</code><CopyButton text=Signal::derive(move||copy.clone())/></article>}}).collect_view()}</details></div>
            <Confirm open=confirm_open title=t("d1.sql.confirm_title") confirm=t("d1.sql.confirm") danger=true pending=Signal::derive(move||busy.get()) on_confirm=Callback::new(move |_|{confirm_open.set(false);sql_text.set(pending_sql.get_untracked());run_sql(true)})><p>{t("d1.sql.confirm_body")}</p><CopyBox text=Signal::derive(move||pending_sql.get())/></Confirm>
        </div>
    }
}

#[component]
fn SqlResultsLegacy(result: RwSignal<Option<SqlResult>>) -> impl IntoView {
    view! {<section class="d1-results"><div class="d1-results__head"><div><h3>{t("d1.sql.results")}</h3>{move||result.get().map(|value|format!("{} statement{}",value.statements.len(),if value.statements.len()==1{""}else{"s"})).unwrap_or_else(||"Run a query to inspect its result.".into())}</div><div class="actions"><button class="btn btn--secondary" disabled=move||result.get().is_none()><Icon name="copy"/>{t("drive.copy")}</button><button class="btn btn--secondary" disabled=move||result.get().is_none()><Icon name="download"/>{t("d1.ui.download_csv")}</button></div></div>{move||result.get().map(|result|view!{<div class="d1-result-tabs">{result.statements.into_iter().enumerate().map(|(index,grid)|view!{<article class="d1-result"><div class="d1-result__meta"><b>{format!("Result {}",index+1)}</b><span>{format!("{} rows · {} ms wall",grid.rows.len(),grid.meta.wall_time_ms)}</span>{grid.meta.duration_ms.map(|duration|view!{<span>{format!("{duration:.2} ms SQL")}</span>})}{grid.meta.rows_read.map(|rows|view!{<span>{format!("{rows} rows read")}</span>})}{grid.meta.rows_written.map(|rows|view!{<span>{format!("{rows} rows written")}</span>})}</div><div class="d1-grid-wrap"><table class="d1-grid"><thead><tr>{grid.columns.iter().map(|column|view!{<th>{column.clone()}</th>}).collect_view()}</tr></thead><tbody>{grid.rows.into_iter().map(|row|view!{<tr>{row.into_iter().map(|value|view!{<td>{render_value(value)}</td>}).collect_view()}</tr>}).collect_view()}</tbody></table></div></article>}).collect_view()}</div>})}</section>}
}

#[component]
fn SqlResults(app: Ap, result: RwSignal<Option<SqlResult>>) -> impl IntoView {
    let busy = RwSignal::new(false);
    let export = move |format: &'static str| {
        let Some(grid) = result
            .get_untracked()
            .and_then(|value| value.statements.into_iter().next())
        else {
            return;
        };
        run(
            app,
            busy,
            d1_export_grid(app.ctx(), grid, "d1-query-result".into(), format.into()),
            move |file| {
                #[cfg(feature = "hydrate")]
                download_base64(file.filename, file.content_base64, file.mime);
                app.ok(&ts(if file.truncated {
                    "d1.sql.export_truncated"
                } else {
                    "d1.sql.export_page"
                }));
            },
        );
    };
    view! {
        <section data-tour="d1.results" class="d1-results">
            <div class="d1-results__head">
                <div><h3>{t("d1.sql.results")}</h3><p>{move||result.get().map(|value|tx!("d1.sql.statement_count",n=value.statements.len())).unwrap_or_else(||ts("d1.sql.result_empty"))}</p></div>
                <div class="actions"><button type="button" class="btn btn--secondary" disabled=move||busy.get()||result.get().is_none() on:click=move |_|export("json")><Icon name="code"/>"JSON"</button><button type="button" class="btn btn--secondary" disabled=move||busy.get()||result.get().is_none() on:click=move |_|export("csv")><Icon name="download"/>"CSV"</button></div>
            </div>
            {move||result.get().map(|result|view!{
                <div class="d1-result-tabs">{result.statements.into_iter().enumerate().map(|(index,grid)|{
                    let rows=grid.rows.len();
                    let truncated=grid.has_more;
                    view!{<article class="d1-result"><div class="d1-result__meta"><b>{tx!("d1.sql.result",n=index+1)}</b><span>{tx!("d1.sql.rows_wall",rows=rows,ms=grid.meta.wall_time_ms)}</span>{grid.meta.duration_ms.map(|duration|view!{<span>{format!("{duration:.2} ms SQL")}</span>})}{grid.meta.rows_read.map(|rows|view!{<span>{tx!("d1.sql.rows_read",n=rows)}</span>})}{grid.meta.rows_written.map(|rows|view!{<span>{tx!("d1.sql.rows_written",n=rows)}</span>})}{truncated.then(||view!{<Badge tone="neutral" text=t("d1.sql.limit")/>})}</div><div class="d1-grid-wrap"><table class="d1-grid"><thead><tr>{grid.columns.iter().map(|column|view!{<th>{column.clone()}</th>}).collect_view()}</tr></thead><tbody>{grid.rows.into_iter().map(|row|view!{<tr>{row.into_iter().map(|value|view!{<td>{render_value(value)}</td>}).collect_view()}</tr>}).collect_view()}</tbody></table></div></article>}
                }).collect_view()}</div>
            })}
        </section>
    }
}

#[component]
fn Relationships(
    schema: Resource<Result<Schema, AppError>>,
    selected_table: RwSignal<String>,
) -> impl IntoView {
    view! {<div class="d1-view" data-view="relationships"><div class="d1-toolbar"><div><h2>{t("d1.tab.relationships")}</h2><p>{t("d1.rel.sub")}</p></div></div><Suspense fallback=move||view!{<SkeletonRows n=5/>}>{move||schema.get().map(|result|match result{Err(error)=>view!{<ErrorState err=error/>}.into_any(),Ok(value)if value.relationships.is_empty()=>view!{<EmptyState icon="diagram" title=t("d1.rel.empty_title") body=t("d1.rel.empty_body")/>}.into_any(),Ok(value)=>{let relations=value.relationships.clone();view!{<><div class="d1-er" role="img" aria-label=ts("d1.rel.diagram")><svg aria-hidden="true" viewBox="0 0 1000 560" preserveAspectRatio="none">{relations.iter().enumerate().map(|(index,_)|{let y=90+(index%5)*90;view!{<path d=format!("M 270 {y} C 430 {y}, 570 {}, 730 {}",y+40,y+40)/>}}).collect_view()}</svg><div class="d1-er__tables">{value.tables.into_iter().map(|table|{let name=table.name.clone();let active_name=name.clone();view!{<button class="d1-er__table" data-active=move||(selected_table.get()==active_name).to_string() on:click=move |_|selected_table.set(name.clone())><b>{table.name}</b>{table.columns.into_iter().take(6).map(|column|view!{<span><code>{column.name}</code><small>{column.affinity}</small></span>}).collect_view()}</button>}}).collect_view()}</div></div><div class="d1-relation-list">{relations.into_iter().map(|relation|view!{<article data-orphaned=relation.orphaned.to_string()><span><code>{format!("{}.{}",relation.table,relation.from)}</code><Icon name="arrow-right"/><code>{format!("{}.{}",relation.referenced_table,relation.to)}</code></span><span>{format!("ON UPDATE {} · ON DELETE {}",relation.on_update,relation.on_delete)}</span>{relation.orphaned.then(||view!{<Badge tone="bad" text=t("d1.rel.missing_table")/>})}</article>}).collect_view()}</div></>}.into_any()}})}</Suspense></div>}
}

#[component]
fn SqlImportPanel(app: Ap, database_id: RwSignal<String>) -> impl IntoView {
    let busy = RwSignal::new(false);
    let filename = RwSignal::new(String::new());
    let content = RwSignal::new(String::new());
    let error = RwSignal::new(String::new());
    let confirmed = RwSignal::new(false);
    let job = RwSignal::new(None::<TransferJob>);
    let choose = move |event: leptos::ev::Event| {
        error.set(String::new());
        content.set(String::new());
        #[cfg(feature = "hydrate")]
        {
            let input = event
                .target()
                .unwrap()
                .unchecked_into::<web_sys::HtmlInputElement>();
            let Some(file) = input.files().and_then(|files| files.get(0)) else {
                return;
            };
            filename.set(file.name());
            let promise = read_file_base64(file, MAX_SQL_IMPORT_BYTES);
            leptos::task::spawn_local(async move {
                match wasm_bindgen_futures::JsFuture::from(promise).await {
                    Ok(value) => match value.as_string() {
                        Some(value) => content.set(value),
                        None => error.set(crate::i18n::ts("d1.sql_encode_error")),
                    },
                    Err(value) => error.set(
                        value
                            .as_string()
                            .unwrap_or_else(|| crate::i18n::ts("d1.sql_read_error")),
                    ),
                }
            });
        }
    };
    let submit = move || {
        let request = SqlImportRequest {
            database_id: database_id.get_untracked(),
            filename: filename.get_untracked(),
            content_base64: content.get_untracked(),
            confirmed: confirmed.get_untracked(),
        };
        run(app, busy, d1_import_sql(app.ctx(), request), move |value| {
            job.set(Some(value));
            content.set(String::new());
            app.ok(&ts("d1.import.started"));
        });
    };
    let poll = move || {
        let Some(current) = job.get_untracked() else {
            return;
        };
        let Some(bookmark) = current.bookmark else {
            return;
        };
        run(
            app,
            busy,
            d1_poll_import(
                app.ctx(),
                ImportPollRequest {
                    database_id: database_id.get_untracked(),
                    current_bookmark: bookmark,
                },
            ),
            move |value| {
                let complete = value.status == "complete";
                job.set(Some(value));
                if complete {
                    app.ok(&ts("d1.import.completed"));
                }
            },
        );
    };
    view! {
        <section class="panel d1-backup-card">
            <div class="panel__head"><div><span class="d1-feature-icon"><Icon name="upload"/></span><h3>{t("d1.import.title")}</h3><p>{t("d1.import.sub")}</p></div></div>
            <div class="stack">
                <Field help="d1.import" label=t("d1.import.file_label") hint=t("d1.import.file_hint")>
                    <input class="input" type="file" accept=".sql,text/plain,application/sql" on:change=choose/>
                </Field>
                <label class="check"><input type="checkbox" prop:checked=move||confirmed.get() on:change=move|event|confirmed.set(event_target_checked(&event))/><span>{t("d1.import.confirm_check")}</span></label>
                <Show when=move||!error.get().is_empty()><p class="error">{move||error.get()}</p></Show>
                {move || job.get().map(|value| {
                    let terminal = value.status == "complete" || value.status == "error";
                    view! {<div class="d1-job"><div class="row"><Badge tone=if value.status=="complete"{"ok"}else if value.status=="error"{"bad"}else{"neutral"} text=Signal::derive({let status=value.status.clone();move||status.clone()})/><span>{value.messages.last().cloned().unwrap_or_else(||ts("d1.import.ingesting"))}</span></div>{value.error.map(|message|view!{<p class="error">{message}</p>})}<Show when=move||!terminal><button class="btn btn--secondary" disabled=move||busy.get() on:click=move |_|poll()>{t("d1.import.poll_btn")}</button></Show></div>}
                })}
                <button class="btn btn--primary" class:is-busy=move||busy.get() disabled=move||busy.get()||content.get().is_empty()||!confirmed.get() on:click=move |_|submit()>{t("d1.import.upload_btn")}</button>
                <CopyBox text=Signal::derive(move||format!("npx wrangler d1 execute {} --remote --file ./backup.sql",database_id.get())) label=t("d1.sql.save")/>
            </div>
        </section>
    }
}

#[component]
fn CsvImportPanel(app: Ap, database_id: RwSignal<String>) -> impl IntoView {
    let busy = RwSignal::new(false);
    let table = RwSignal::new(String::new());
    let filename = RwSignal::new(String::new());
    let content = RwSignal::new(String::new());
    let error = RwSignal::new(String::new());
    let null_marker = RwSignal::new("\\N".to_string());
    let confirmed = RwSignal::new(false);
    let preview = RwSignal::new(None::<CsvImportPreview>);
    let mappings = RwSignal::new(Vec::<CsvColumnMapping>::new());
    let result = RwSignal::new(None::<CsvImportResult>);
    let schema = Resource::new(
        move || database_id.get(),
        move |id| d1_schema(app.ctx(), id),
    );
    let choose = move |event: leptos::ev::Event| {
        error.set(String::new());
        content.set(String::new());
        preview.set(None);
        result.set(None);
        #[cfg(feature = "hydrate")]
        {
            let input = event
                .target()
                .unwrap()
                .unchecked_into::<web_sys::HtmlInputElement>();
            let Some(file) = input.files().and_then(|files| files.get(0)) else {
                return;
            };
            filename.set(file.name());
            let promise = read_file_base64(file, MAX_SQL_IMPORT_BYTES);
            leptos::task::spawn_local(async move {
                match wasm_bindgen_futures::JsFuture::from(promise).await {
                    Ok(value) => match value.as_string() {
                        Some(value) => content.set(value),
                        None => error.set(crate::i18n::ts("d1.csv_encode_error")),
                    },
                    Err(value) => error.set(
                        value
                            .as_string()
                            .unwrap_or_else(|| crate::i18n::ts("d1.csv_read_error")),
                    ),
                }
            });
        }
    };
    let inspect = move || {
        let request = CsvImportPreviewRequest {
            database_id: database_id.get_untracked(),
            table: table.get_untracked(),
            filename: filename.get_untracked(),
            content_base64: content.get_untracked(),
        };
        run(
            app,
            busy,
            d1_preview_csv_import(app.ctx(), request),
            move |value| {
                let targets = value
                    .target_columns
                    .iter()
                    .map(|column| column.name.as_str())
                    .collect::<std::collections::HashSet<_>>();
                mappings.set(
                    value
                        .headers
                        .iter()
                        .filter(|header| targets.contains(header.as_str()))
                        .map(|header| CsvColumnMapping {
                            source: header.clone(),
                            target: header.clone(),
                            use_default_when_empty: false,
                        })
                        .collect(),
                );
                preview.set(Some(value));
            },
        );
    };
    let set_target = move |source: String, target: String| {
        mappings.update(|items| {
            items.retain(|item| item.source != source);
            if !target.is_empty() {
                items.push(CsvColumnMapping {
                    source,
                    target,
                    use_default_when_empty: false,
                });
            }
        })
    };
    let set_default = move |source: String, checked: bool| {
        mappings.update(|items| {
            if let Some(item) = items.iter_mut().find(|item| item.source == source) {
                item.use_default_when_empty = checked;
            }
        })
    };
    let submit = move || {
        let request = CsvImportRequest {
            database_id: database_id.get_untracked(),
            table: table.get_untracked(),
            filename: filename.get_untracked(),
            content_base64: content.get_untracked(),
            mappings: mappings.get_untracked(),
            null_marker: (!null_marker.get_untracked().is_empty())
                .then(|| null_marker.get_untracked()),
            confirmed: confirmed.get_untracked(),
        };
        run(app, busy, d1_import_csv(app.ctx(), request), move |value| {
            let unknown = value.outcome_unknown;
            result.set(Some(value));
            if unknown {
                app.toast(false, &ts("d1.csv.unknown_outcome"))
            } else {
                app.ok(&ts("d1.csv.finished"))
            }
        });
    };
    view! {
        <section class="panel d1-backup-card d1-csv-import">
            <div class="panel__head"><div><span class="d1-feature-icon"><Icon name="table"/></span><h3>{t("d1.csv.title")}</h3><p>{t("d1.csv.sub")}</p></div></div>
            <div class="stack">
                <Field help="d1.import" label=t("d1.csv.target_table")><select class="select" on:change=move|event|{table.set(event_target_value(&event));preview.set(None)}><option value="">{t("d1.csv.choose_table")}</option>{move||schema.get().and_then(Result::ok).map(|value|value.tables.into_iter().filter(|item|item.writable).map(|item|view!{<option value=item.name.clone()>{item.name.clone()}</option>}).collect_view())}</select></Field>
                <Field help="d1.import" label=t("d1.csv.file_label") hint=t("d1.csv.file_hint")><input class="input" type="file" accept=".csv,text/csv" on:change=choose/></Field>
                <button class="btn btn--secondary" disabled=move||busy.get()||table.get().is_empty()||content.get().is_empty() on:click=move |_|inspect()>{t("d1.csv.preview_btn")}</button>
                <Show when=move||!error.get().is_empty()><p class="error">{move||error.get()}</p></Show>
                {move||preview.get().map(|value|{let target_columns=value.target_columns.clone();let preview_headers=value.headers.clone();view!{<div class="stack"><div class="inline-note"><Icon name="info"/><p>{tx!("d1.csv.rows_found",n=value.total_rows)}</p></div><div class="d1-csv-map">{value.headers.clone().into_iter().map(|header|{let source=header.clone();let disabled_source=header.clone();let change_source=header.clone();let selected=mappings.get().into_iter().find(|item|item.source==header).map(|item|item.target).unwrap_or_default();let options=target_columns.clone();view!{<div><code>{header}</code><Icon name="arrow-right"/><select class="select" on:change=move|event|set_target(source.clone(),event_target_value(&event))><option value="">{t("d1.csv.skip")}</option>{options.into_iter().map(|column|{let is_selected=column.name==selected;view!{<option value=column.name.clone() selected=is_selected>{format!("{} · {}{}",column.name,column.affinity,if column.required{" · required"}else{""})}</option>}}).collect_view()}</select><label class="check"><input type="checkbox" disabled=move||!mappings.get().iter().any(|item|item.source==disabled_source) on:change=move|event|set_default(change_source.clone(),event_target_checked(&event))/><span>{t("d1.csv.empty_default")}</span></label></div>}}).collect_view()}</div><Field label=t("d1.csv.null_label") hint=t("d1.csv.null_hint")><input class="input input--mono" prop:value=move||null_marker.get() on:input=move|event|null_marker.set(event_target_value(&event))/></Field><div class="d1-grid-wrap"><table class="d1-grid"><thead><tr>{mappings.get().iter().map(|item|view!{<th>{item.source.clone()}</th>}).collect_view()}</tr></thead><tbody>{value.rows.into_iter().take(5).map(|row|{let headers=preview_headers.clone();let cells=mappings.get().into_iter().filter_map(|item|headers.iter().position(|header|header==&item.source).and_then(|index|row.get(index).cloned())).collect::<Vec<_>>();view!{<tr>{cells.into_iter().map(|cell|view!{<td>{cell}</td>}).collect_view()}</tr>}}).collect_view()}</tbody></table></div>{value.warnings.into_iter().map(|warning|view!{<p class="muted">{warning}</p>}).collect_view()}<label class="check"><input type="checkbox" on:change=move|event|confirmed.set(event_target_checked(&event))/><span>{t("d1.csv.confirm_check")}</span></label><button class="btn btn--primary" class:is-busy=move||busy.get() disabled=move||busy.get()||mappings.get().is_empty()||!confirmed.get() on:click=move |_|submit()>{t("d1.csv.import_btn")}</button></div>}})}
                {move||result.get().map(|value|view!{<div class="d1-job" data-status={if value.outcome_unknown{"error"}else{"complete"}}><div class="row"><Badge tone={if value.outcome_unknown||value.failed>0{"bad"}else{"ok"}} text=Signal::derive(move || if value.outcome_unknown{ts("d1.csv.reconcile")}else{ts("d1.csv.complete_badge")})/><b>{tx!("d1.csv.result_summary",inserted=value.inserted,failed=value.failed,skipped=value.skipped)}</b></div>{value.errors.into_iter().take(20).map(|item|view!{<p class="error">{format!("Row {}: {}",item.row,item.message)}</p>}).collect_view()}</div>})}
            </div>
        </section>
    }
}

#[component]
fn DriveBackupPanel(app: Ap, database_id: RwSignal<String>) -> impl IntoView {
    let busy = RwSignal::new(false);
    let selected = RwSignal::new(String::new());
    let confirmed = RwSignal::new(false);
    let export = RwSignal::new(None::<TransferJob>);
    let saved = RwSignal::new(None::<DriveBackupResult>);
    let buckets = Resource::new(|| (), move |_| drive_buckets(app.ctx()));
    let advance = move || {
        let current = export.get_untracked();
        if current
            .as_ref()
            .and_then(|job| job.download_url.as_ref())
            .is_none()
        {
            let request = ExportRequest {
                database_id: database_id.get_untracked(),
                tables: vec![],
                schema_only: false,
                data_only: false,
                current_bookmark: current.and_then(|job| job.bookmark),
            };
            run(app, busy, d1_export(app.ctx(), request), move |value| {
                export.set(Some(value));
                app.ok(&ts("d1.backup.export_updated"));
            });
            return;
        }
        let Some(bucket) = buckets
            .get_untracked()
            .and_then(Result::ok)
            .and_then(|values| {
                values
                    .into_iter()
                    .find(|value| value.bucket.name == selected.get_untracked())
                    .map(|value| value.bucket)
            })
        else {
            app.fail(&AppError::Invalid(ts("d1.ui.private_bucket")));
            return;
        };
        let url = current.and_then(|job| job.download_url).unwrap_or_default();
        run(
            app,
            busy,
            d1_backup_to_drive(
                app.ctx(),
                DriveBackupRequest {
                    database_id: database_id.get_untracked(),
                    signed_url: url,
                    bucket,
                    confirmed: confirmed.get_untracked(),
                },
            ),
            move |value| {
                saved.set(Some(value));
                app.ok(&ts("d1.backup.saved"));
            },
        );
    };
    view! {
        <section class="panel d1-backup-card">
            <div class="panel__head"><div><span class="d1-feature-icon"><Icon name="folder"/></span><h3>{t("d1.backup.direct_title")}</h3><p>{t("d1.backup.direct_sub")}</p></div></div>
            <div class="stack">
                <Field help="d1.backup" label=t("d1.backup.r2_dest")><select class="select" on:change=move|event|selected.set(event_target_value(&event))><option value="">{t("d1.backup.choose_bucket")}</option>{move||buckets.get().and_then(Result::ok).map(|values|values.into_iter().filter(|value|value.public!=Some(true)).map(|value|view!{<option value=value.bucket.name.clone()>{format!("{} · {}",value.bucket.name,value.bucket.jurisdiction.code())}</option>}).collect_view())}</select></Field>
                <label class="check"><input type="checkbox" prop:checked=move||confirmed.get() on:change=move|event|confirmed.set(event_target_checked(&event))/><span>{t("d1.backup.confirm_check")}</span></label>
                {move||export.get().map(|job|view!{<div class="d1-job"><Badge tone=if job.status=="complete"{"ok"}else if job.status=="error"{"bad"}else{"neutral"} text=Signal::derive({let status=job.status.clone();move||status.clone()})/><span>{if job.download_url.is_some(){ts("d1.backup.export_ready")}else{ts("d1.backup.export_preparing")}}</span>{job.error.map(|error|view!{<p class="error">{error}</p>})}</div>})}
                {move||saved.get().map(|value|view!{<div class="inline-note"><Icon name="check"/><div><b>{t("d1.backup.verified")}</b><p>{format!("{}/{} · {}",value.bucket.name,value.key,bytes(Some(value.size)))}</p><a href="/drive" class="link">{t("d1.backup.open_drive")}</a></div></div>})}
                <button class="btn btn--primary" disabled=move||busy.get()||selected.get().is_empty()||!confirmed.get() on:click=move |_|advance()>{move||match export.get(){Some(job)if job.download_url.is_some()=>ts("d1.backup.save_btn"),Some(_)=>ts("d1.backup.poll_btn"),None=>ts("d1.backup.start_btn")}}</button>
                <small class="muted">{t("d1.backup.limit_note")}</small>
            </div>
        </section>
    }
}

#[component]
fn Backups(
    app: Ap,
    database_id: RwSignal<String>,
    database: Resource<Result<Database, AppError>>,
) -> impl IntoView {
    let busy = RwSignal::new(false);
    let export = RwSignal::new(None::<TransferJob>);
    let schema_only = RwSignal::new(false);
    let data_only = RwSignal::new(false);
    let at = RwSignal::new(String::new());
    let bookmark = RwSignal::new(None::<Bookmark>);
    let restore_open = RwSignal::new(false);
    let confirm = RwSignal::new(String::new());
    let restored = RwSignal::new(None::<RestoreResult>);
    let start_export = move || {
        run(
            app,
            busy,
            d1_export(
                app.ctx(),
                ExportRequest {
                    database_id: database_id.get_untracked(),
                    tables: vec![],
                    schema_only: schema_only.get_untracked(),
                    data_only: data_only.get_untracked(),
                    current_bookmark: export.get_untracked().and_then(|job| job.bookmark),
                },
            ),
            move |job| {
                export.set(Some(job));
                app.ok(&ts("d1.backup.export_job_updated"))
            },
        )
    };
    let find_bookmark = move || {
        let timestamp = (!at.get_untracked().trim().is_empty()).then(|| at.get_untracked());
        run(
            app,
            busy,
            d1_bookmark(app.ctx(), database_id.get_untracked(), timestamp),
            move |value| bookmark.set(Some(value)),
        )
    };
    view! {<div class="d1-view" data-view="backups"><div class="d1-toolbar"><div><h2>{t("d1.backup.title")}</h2><crate::onboarding::HelpTrigger topic="d1.restore"/><p>{t("d1.backup.sub")}</p></div></div><div class="d1-backup-grid"><section class="panel d1-backup-card"><div class="panel__head"><div><span class="d1-feature-icon"><Icon name="download"/></span><h3>{t("d1.backup.sql_panel")}</h3><p>{t("d1.backup.sql_body")}</p></div></div><div class="stack"><label class="check"><input type="checkbox" on:change=move|event|schema_only.set(event_target_checked(&event))/>{t("d1.backup.schema_only")}</label><label class="check"><input type="checkbox" on:change=move|event|data_only.set(event_target_checked(&event))/>{t("d1.backup.data_only")}</label><button class="btn btn--primary" disabled=move||busy.get() on:click=move |_|start_export()>{move||if export.get().is_some_and(|job|job.status!="complete"){ts("d1.backup.poll_export")}else{ts("d1.backup.start_export")}}</button>{move||export.get().map(|job|{let status=job.status.clone();let badge_status=status.clone();let tone=if status=="complete"{"ok"}else if status=="error"{"bad"}else{"neutral"};view!{<div class="d1-job" data-status=status><div class="row"><Badge tone=tone text=Signal::derive(move||badge_status.clone())/><span>{job.filename.unwrap_or_else(||ts("d1.backup.preparing_dump"))}</span></div>{job.download_url.map(|url|view!{<a class="btn btn--secondary" href=url target="_blank" rel="noreferrer"><Icon name="download"/>{t("d1.backup.download_sql")}</a>})}{job.error.map(|error|view!{<p class="error">{error}</p>})}</div>}})}</div></section><section class="panel d1-backup-card"><div class="panel__head"><div><span class="d1-feature-icon"><Icon name="clock"/></span><h3>{t("d1.backup.time_travel")}</h3><p>{t("d1.backup.time_travel_body")}</p></div></div><div class="stack"><Field help="d1.restore" label=t("d1.backup.point_in_time") hint=t("d1.backup.bookmark_hint")><input class="input input--mono" placeholder="2026-11-30T12:00:00Z" prop:value=move||at.get() on:input=move|event|at.set(event_target_value(&event))/></Field><button class="btn btn--secondary" disabled=move||busy.get() on:click=move |_|find_bookmark()>{t("d1.backup.find_bookmark")}</button>{move||bookmark.get().map(|value|{let copy=value.bookmark.clone();view!{<div class="d1-bookmark"><code>{value.bookmark}</code><CopyButton text=Signal::derive(move||copy.clone())/><button class="btn btn--danger" on:click=move |_|restore_open.set(true)>{t("d1.backup.restore_btn")}</button></div>}})}{move||restored.get().map(|value|view!{<div class="inline-note"><Icon name="check"/><p>{value.message.unwrap_or_else(||ts("d1.backup.restored_state"))}</p></div>})}</div></section><section class="panel d1-backup-card"><div class="panel__head"><div><span class="d1-feature-icon"><Icon name="folder"/></span><h3>{t("d1.backup.to_drive")}</h3><p>{t("d1.backup.to_drive_body")}</p></div></div><div class="stack"><div class="inline-note"><Icon name="info"/><p>{t("d1.backup.to_drive_note")}</p></div><a class="btn btn--secondary" href="/drive"><Icon name="folder"/>{t("d1.backup.open_drive")}</a></div></section></div><Confirm open=restore_open title=t("d1.backup.restore_title") confirm=t("d1.backup.restore_confirm") danger=true pending=Signal::derive(move||busy.get()) on_confirm=Callback::new(move |_|{let Some(value)=bookmark.get_untracked()else{return};run(app,busy,d1_restore(app.ctx(),database_id.get_untracked(),value.bookmark,confirm.get_untracked()),move|value|{restore_open.set(false);restored.set(Some(value));app.ok(&ts("d1.backup.restored_ok"))})})><p>{t("d1.backup.restore_warning")}</p><Field label=t("d1.backup.type_name")> <input class="input input--mono" prop:value=move||confirm.get() on:input=move|event|confirm.set(event_target_value(&event))/></Field><p class="muted">{move||database.get().and_then(Result::ok).map(|database|format!("Expected: {}",database.name)).unwrap_or_default()}</p></Confirm></div>}
}

#[component]
fn Usage(
    app: Ap,
    database_id: RwSignal<String>,
    database: Resource<Result<Database, AppError>>,
) -> impl IntoView {
    let window = RwSignal::new("24h".to_string());
    let refresh = RwSignal::new(0u32);
    let analytics = Resource::new(
        move || (database_id.get(), window.get(), refresh.get()),
        move |(id, window, _)| d1_analytics(app.ctx(), id, window),
    );
    view! {<div class="d1-view" data-view="usage"><div class="d1-toolbar"><div><h2>{t("d1.usage.title")}</h2><p>{t("d1.usage.sub")}</p></div><div class="actions"><select class="select" on:change=move|event|window.set(event_target_value(&event))><option value="24h">{t("d1.usage.window_24h")}</option><option value="7d">{t("d1.usage.window_7d")}</option><option value="30d">{t("d1.usage.window_30d")}</option></select><button class="btn btn--secondary" on:click=move |_|refresh.update(|value|*value+=1)><Icon name="refresh"/>{t("d1.usage.refresh_btn")}</button></div></div><Suspense fallback=move||view!{<SkeletonRows n=4/>}>{move||analytics.get().map(|result|match result{Err(error)=>view!{<div class="inline-note"><Icon name="info"/><div><b>{t("d1.usage.unavailable_title")}</b><p>{error.text()}</p><small>{t("d1.usage.unavailable_note")}</small></div></div>}.into_any(),Ok(value)=>view!{<><div class="d1-metrics"><article><span>{t("d1.usage.db_storage")}</span><strong>{bytes(value.storage_bytes)}</strong><small>{t("d1.ui.cloudflare_d1_metadata")}</small></article><article><span>{t("d1.usage.read_queries")}</span><strong>{value.read_queries.map(|number|number.to_string()).unwrap_or_else(||ts("d1.usage.unavailable"))}</strong><small>{format!("{} · {}",value.window,value.timezone)}</small></article><article><span>{t("d1.usage.rows_written")}</span><strong>{value.rows_written.map(|number|number.to_string()).unwrap_or_else(||ts("d1.usage.unavailable"))}</strong><small>{value.source.clone()}</small></article><article><span>{t("d1.usage.avg_time")}</span><strong>{value.avg_latency_ms.map(|number|format!("{number:.2} ms")).unwrap_or_else(||ts("d1.usage.unavailable"))}</strong><small>{t("d1.usage.time_note")}</small></article></div>{value.note.map(|note|view!{<div class="inline-note"><Icon name="info"/><p>{note}</p></div>})}</>}.into_any()})}</Suspense>{move||database.get().and_then(Result::ok).map(|_|view!{<><div class="d1-limits"><h3>{t("d1.usage.guardrails")}</h3><div><span>{t("d1.usage.stmt_size")}</span><b>"100 KB"</b><small>{t("d1.usage.provider_limit")}</small></div><div><span>{t("d1.usage.params")}</span><b>"100"</b><small>{t("d1.usage.provider_limit")}</small></div><div><span>{t("d1.usage.grid_page")}</span><b>{t("d1.ui.200_rows")}</b><small>{t("d1.usage.safety_limit")}</small></div><div><span>{t("d1.usage.sql_memory")}</span><b>"8 MiB"</b><small>{t("d1.usage.safety_limit")}</small></div></div><div class="inline-note"><Icon name="info"/><p>{t("d1.usage.note")}</p></div></>})}</div>}
}

#[component]
fn Connect(
    app: Ap,
    database_id: RwSignal<String>,
    schema: Resource<Result<Schema, AppError>>,
) -> impl IntoView {
    view! {<><ConnectCore app=app database_id=database_id schema=schema/><D1TokenPanel app=app database_id=database_id/></>}
}

#[component]
fn D1TokenPanel(app: Ap, database_id: RwSignal<String>) -> impl IntoView {
    let busy = RwSignal::new(false);
    let access = RwSignal::new("read".to_string());
    let days = RwSignal::new(30u32);
    let confirmed = RwSignal::new(false);
    let secret = RwSignal::new(None::<D1TokenSecret>);
    let reload = RwSignal::new(0u32);
    let tokens = Resource::new(move || reload.get(), move |_| d1_managed_tokens(app.ctx()));
    let create = move || {
        run(
            app,
            busy,
            d1_create_token(
                app.ctx(),
                D1TokenRequest {
                    database_id: database_id.get_untracked(),
                    access: access.get_untracked(),
                    expires_days: days.get_untracked(),
                    confirmed: confirmed.get_untracked(),
                },
            ),
            move |value| {
                secret.set(Some(value));
                reload.update(|value| *value += 1);
                app.ok(&ts("d1.token.created"))
            },
        )
    };
    let revoke = move |id: String| {
        run(app, busy, d1_revoke_token(app.ctx(), id), move |_| {
            reload.update(|value| *value += 1);
            app.ok(&ts("d1.token.revoked"))
        })
    };
    view! {
        <section class="d1-view d1-token-panel">
            <div class="d1-section-head"><div><h3>{t("d1.token.title")}</h3><p>{t("d1.token.sub")}</p></div><Badge tone="neutral" text=t("d1.token.scope")/></div>
            <div class="d1-token-form"><Field label=t("d1.token.access_label")><select class="select" on:change=move|event|access.set(event_target_value(&event))><option value="read">{t("d1.token.read")}</option><option value="write">{t("d1.token.write")}</option></select></Field><Field label=t("d1.token.expires_label")><select class="select" on:change=move|event|days.set(event_target_value(&event).parse().unwrap_or(30))><option value="7">{t("mail.creds.expire_7d")}</option><option value="30" selected>{t("mail.creds.expire_30d")}</option><option value="90">{t("mail.creds.expire_90d")}</option><option value="365">{t("d1.ui.365_days")}</option></select></Field><label class="check"><input type="checkbox" on:change=move|event|confirmed.set(event_target_checked(&event))/><span>{t("d1.token.confirm")}</span></label><button class="btn btn--primary" disabled=move||busy.get()||!confirmed.get() on:click=move |_|create()>{t("d1.token.create_btn")}</button></div>
            {move||secret.get().map(|value|{let env=value.env.clone();view!{<div class="inline-note inline-note--warn"><Icon name="key"/><div><b>{t("d1.token.copy_now")}</b><p>{tx!("d1.ui.token_expires",name=value.name,expires=value.expires_on)}</p><CopyBox text=Signal::derive(move||env.clone())/></div></div>}})}
            <Suspense fallback=move||view!{<span/>}>{move||tokens.get().map(|result|match result{Err(error)=>view!{<p class="error">{error.text()}</p>}.into_any(),Ok(values)if values.is_empty()=>view!{<p class="muted">{t("d1.token.empty")}</p>}.into_any(),Ok(values)=>view!{<div class="d1-token-list">{values.into_iter().map(|token|{let id=token.id.clone();view!{<article><div><b>{token.name}</b><small>{tx!("d1.ui.token_expires",name=token.access,expires=token.expires_on)}</small></div><button class="btn btn--danger btn--sm" disabled=move||busy.get() on:click=move |_|revoke(id.clone())>{t("d1.token.revoke_btn")}</button></article>}}).collect_view()}</div>}.into_any()})}</Suspense>
            <div class="inline-note"><Icon name="info"/><p>{t("d1.token.note")}</p></div>
        </section>
    }
    /* Legacy dense rendering retained temporarily for source comparison.
    view!{<section class="d1-view d1-token-panel"><div class="d1-section-head"><div><h3>"Optional Cloudflare REST token"</h3><p>"Created only on request, scoped to this account because Cloudflare's D1 permission is not database-specific. Use in trusted backend administration only."</p></div><Badge tone="neutral" text=t("d1.token.scope")/></div><div class="d1-token-form"><Field label="Access"><select class="select" prop:value=move||access.get() on:change=move|event|access.set(event_target_value(&event))><option value="read">"D1 Read"</option><option value="write">"D1 Write"</option></select></Field><Field label="Expires after"><select class="select" on:change=move|event|days.set(event_target_value(&event).parse().unwrap_or(30))><option value="7">"7 days"</option><option value="30" selected>"30 days"</option><option value="90">"90 days"</option><option value="365">"365 days"</option></select></Field><label class="check"><input type="checkbox" on:change=move|event|confirmed.set(event_target_checked(&event))/><span>"I understand this credential can outlive my FlareArc session and must stay server-side."</span></label><button class="btn btn--primary" disabled=move||busy.get()||!confirmed.get() on:click=move |_|create()>"Create one-time token"</button></div>{move||secret.get().map(|value|{let env=value.env.clone();view!{<div class="inline-note inline-note--warn"><Icon name="key"/><div><b>"Copy now — shown once"</b><p>{tx!("d1.ui.token_expires",name=value.name,expires=value.expires_on)}</p><CopyBox text=Signal::derive(move||env.clone())/></div></div>})}<Suspense fallback=move||view!{<span/>}>{move||tokens.get().map(|result|match result{Err(error)=>view!{<p class="error">{error.text()}</p>}.into_any(),Ok(values)if values.is_empty()=>view!{<p class="muted">"No D1 tokens created in this session. Existing external tokens are not adopted or modified."</p>}.into_any(),Ok(values)=>view!{<div class="d1-token-list">{values.into_iter().map(|token|{let id=token.id.clone();view!{<article><div><b>{token.name}</b><small>{tx!("d1.ui.token_expires",name=token.access,expires=token.expires_on)}</small></div><button class="btn btn--danger btn--sm" disabled=move||busy.get() on:click=move |_|revoke(id.clone())>"Revoke"</button></article>}}).collect_view()}</div>}.into_any()})}</Suspense><div class="inline-note"><Icon name="info"/><p>"If your OAuth client or role cannot create account tokens, use Cloudflare Dashboard. D1 management through OAuth remains available and FlareArc never asks you to paste the token back as login."</p></div></section>}
    */
}

#[component]
fn ConnectCore(
    app: Ap,
    database_id: RwSignal<String>,
    schema: Resource<Result<Schema, AppError>>,
) -> impl IntoView {
    let method = RwSignal::new("gateway".to_string());
    let tool = RwSignal::new("drizzle".to_string());
    let guide = Resource::new(
        move || database_id.get(),
        move |id| d1_connect_guide(app.ctx(), id),
    );
    view! {
        <div data-tour="d1.connect" class="d1-view" data-view="api">
            <div class="d1-toolbar"><div><h2>{t("d1.ui.connect_this_database")}</h2><p>{t("d1.ui.choose_a_user_owned_cloudflare_runtime_or")}</p></div></div>
            <div class="d1-connect-methods">{[("gateway","server","d1.ui.backend_api","d1.ui.external_production_backends","d1.ui.recommended"),("rest","cloud","d1.ui.cloudflare_rest","d1.ui.trusted_administration_scripts","d1.ui.account_token"),("binding","link","d1.ui.worker_binding","d1.ui.code_already_running_on_workers","d1.ui.native")].into_iter().map(|(id,icon,title,body,badge)|view!{<button data-active=move||(method.get()==id).to_string() on:click=move |_|method.set(id.into())><span class="d1-feature-icon"><Icon name=icon/></span><b>{t(title)}</b><p>{t(body)}</p><small>{t(badge)}</small></button>}).collect_view()}</div>
            <Suspense fallback=move||view!{<SkeletonRows n=6/>}>{move||guide.get().map(|result|match result{Err(error)=>view!{<ErrorState err=error manual="d1-connect"/>}.into_any(),Ok(value)=>{let rest_env=value.rest_env.clone();let rest_curl=value.rest_curl.clone();let worker_toml=value.worker_toml.clone();let worker_jsonc=value.worker_jsonc.clone();let worker_ts=value.worker_typescript.clone();let gateway_guide=value.clone();let client_guide=value.clone();let warnings=value.warnings.clone();view!{<div class="d1-connect-body"><Show when=move||method.get()=="gateway"><GatewayWizard app=app guide=gateway_guide.clone() schema=schema/></Show><Show when=move||method.get()=="rest"><section data-tour="d1.connect" class="d1-connect-panel"><div class="d1-section-head"><div><h3>{t("d1.ui.cloudflare_rest_administration")}</h3><p>{t("d1.ui.keep_account_scoped_tokens_in_a_trusted")}</p></div><Badge tone="neutral" text=t("d1.token.scope_admin")/></div><CopyBox text=Signal::derive({let text=rest_env.clone();move||text.clone()})/><CopyBox text=Signal::derive({let text=rest_curl.clone();move||text.clone()})/><div class="row"><a class="btn btn--secondary" href="https://dash.cloudflare.com/profile/api-tokens" target="_blank" rel="noreferrer">{t("d1.ui.token_fallback")}</a><a class="btn btn--secondary" href="https://developers.cloudflare.com/d1/get-started/" target="_blank" rel="noreferrer">{t("d1.ui.official_d1_guide")}</a></div></section></Show><Show when=move||method.get()=="binding"><section class="d1-connect-panel"><div class="d1-section-head"><div><h3>{t("d1.ui.native_worker_binding")}</h3><p>{t("d1.ui.merge_one_format_into_an_existing_wrangler")}</p></div><Badge tone="ok" text=t("d1.gw.no_key")/></div><CopyBox text=Signal::derive({let text=worker_toml.clone();move||text.clone()})/><CopyBox text=Signal::derive({let text=worker_jsonc.clone();move||text.clone()})/><CopyBox text=Signal::derive({let text=worker_ts.clone();move||text.clone()})/><div class="inline-note"><Icon name="lock"/><p>{t("d1.ui.public_worker_routes_still_require_your_own")}</p></div></section></Show><ClientGuides guide=client_guide.clone() tool=tool/>{warnings.clone().into_iter().map(|warning|view!{<div class="inline-note"><Icon name="info"/><p>{warning}</p></div>}).collect_view()}</div>}.into_any()}})}</Suspense>
        </div>
    }
    /* Legacy tabbed rendering retained temporarily for source comparison.
    view! {<div data-tour="d1.connect" class="d1-view" data-view="api"><div class="d1-toolbar"><div><h2>"Connect this database"</h2><p>"Choose the path that matches where your code runs. Every method continues working when FlareArc is offline."</p></div></div><div class="d1-connect-methods">{[("gateway","server","Backend API","External production backends","Recommended"),("rest","cloud","Cloudflare REST","Admin scripts and low volume","Account token"),("binding","link","Worker Binding","Code running on Cloudflare","No runtime key")].into_iter().map(|(id,icon,title,body,badge)|view!{<button data-active=move||(method.get()==id).to_string() on:click=move |_|method.set(id.into())><span class="d1-feature-icon"><Icon name=icon/></span><b>{title}</b><p>{body}</p><small>{badge}</small></button>}).collect_view()}</div><Suspense fallback=move||view!{<SkeletonRows n=6/>}>{move||guide.get().map(|result|match result{Err(error)=>view!{<ErrorState err=error manual="d1-connect"/>}.into_any(),Ok(guide)=>{let rest_env=guide.rest_env.clone();let rest_curl=guide.rest_curl.clone();let worker_toml=guide.worker_toml.clone();let worker_ts=guide.worker_typescript.clone();view!{<div class="d1-connect-body"><Show when=move||method.get()=="gateway"><GatewayWizard app=app guide=guide.clone() schema=schema/></Show><Show when=move||method.get()=="rest"><section class="d1-connect-panel"><div class="d1-section-head"><div><h3>"Cloudflare REST API"</h3><p>"Create a least-privilege account token when the OAuth role allows it. The token is account-scoped and belongs only in a trusted backend."</p></div><Badge tone="neutral" text=t("d1.token.scope_admin")/></div><div class="inline-note"><Icon name="alert"/><p>"Do not ship this token in browser or mobile code. REST shares Cloudflare API rate limits and is not the recommended production data plane."</p></div><h4>"Environment"</h4><CopyBox text=Signal::derive(move||rest_env.clone())/><h4>"Read-only smoke query"</h4><CopyBox text=Signal::derive(move||rest_curl.clone())/><div class="row"><a class="btn btn--primary" href="https://dash.cloudflare.com/profile/api-tokens" target="_blank" rel="noreferrer"><Icon name="key"/>"Create read token"</a><a class="btn btn--secondary" href="https://developers.cloudflare.com/d1/get-started/" target="_blank" rel="noreferrer"><Icon name="external"/>"Open D1 documentation"</a></div></section></Show><Show when=move||method.get()=="binding"><section class="d1-connect-panel"><div class="d1-section-head"><div><h3>"Native Worker binding"</h3><p>"The Worker receives D1 through env.DB. No API key is needed at runtime and no traffic passes through FlareArc."</p></div><Badge tone="ok" text=t("d1.api.native")/></div><h4>"Merge into wrangler.toml"</h4><CopyBox text=Signal::derive(move||worker_toml.clone())/><h4>"TypeScript smoke handler"</h4><CopyBox text=Signal::derive(move||worker_ts.clone())/><div class="inline-note"><Icon name="lock"/><p>"Any public Worker endpoint returning real data still needs application authentication and authorization."</p></div></section></Show><section class="d1-client-guides"><div class="d1-section-head"><div><h3>"Client and ORM guides"</h3><p>"D1 uses SQLite semantics but has no TCP connection string. Select a supported integration for exact runtime and tooling instructions."</p></div></div><div class="d1-tool-layout"><nav>{[("drizzle","Drizzle"),("prisma","Prisma"),("tableplus","TablePlus"),("wrangler","Wrangler")].into_iter().map(|(id,label)|view!{<button data-active=move||(tool.get()==id).to_string() on:click=move |_|tool.set(id.into())>{label}<Icon name="chevron-right"/></button>}).collect_view()}</nav><div class="d1-tool-guide"><Show when=move||tool.get()=="drizzle"><h4>"Drizzle ORM in Workers"</h4><p>"Use drizzle-orm/d1 with the native binding. Drizzle Kit uses the documented d1-http driver only for administration and migrations."</p><CopyBox text=Signal::derive({let value=guide.drizzle_runtime.clone();move||value.clone()})/><CopyBox text=Signal::derive({let value=guide.drizzle_kit.clone();move||value.clone()})/></Show><Show when=move||tool.get()=="prisma"><h4>"Prisma D1 adapter"</h4><p>"Use a supported Prisma version with provider sqlite and @prisma/adapter-d1 inside a Worker. A local SQLite URL is tooling, not a D1 production URL."</p><CopyBox text=Signal::derive({let value=guide.prisma.clone();move||value.clone()})/></Show><Show when=move||tool.get()=="tableplus"><h4>"TablePlus Cloudflare D1 driver"</h4><p>"Choose the Cloudflare D1 driver on a supported TablePlus release. Use a Cloudflare API token, never a Gateway key."</p><dl class="kv">{guide.tableplus.clone().into_iter().map(|(name,value)|view!{<><dt>{name}</dt><dd><code>{value}</code></dd></>}).collect_view()}</dl></Show><Show when=move||tool.get()=="wrangler"><h4>"Wrangler CLI"</h4><p>"Wrangler authenticates directly with Cloudflare. Review remote mutations and merge config instead of replacing an existing project."</p><CopyBox text=Signal::derive({let value=guide.wrangler.clone();move||value.clone()})/></Show></div></div></section>{guide.warnings.into_iter().map(|warning|view!{<div class="inline-note"><Icon name="info"/><p>{warning}</p></div>}).collect_view()}</div>}.into_any()}})}</Suspense></div>}
    */
}

#[component]
fn ClientGuides(guide: ConnectGuide, tool: RwSignal<String>) -> impl IntoView {
    let drizzle_runtime = guide.drizzle_runtime.clone();
    let drizzle_kit = guide.drizzle_kit.clone();
    let prisma = guide.prisma.clone();
    let wrangler = guide.wrangler.clone();
    let tableplus = guide.tableplus.clone();
    view! {
        <section class="d1-client-guides">
            <div class="d1-section-head"><div><h3>{t("d1.ui.client_and_orm_guides")}</h3><p>{t("d1.ui.d1_has_sqlite_semantics_but_no_generic")}</p></div></div>
            <div class="d1-tool-layout"><nav>{[("drizzle","Drizzle"),("prisma","Prisma"),("tableplus","TablePlus"),("wrangler","Wrangler")].into_iter().map(|(id,label)|view!{<button data-active=move||(tool.get()==id).to_string() on:click=move |_|tool.set(id.into())>{label}<Icon name="chevron-right"/></button>}).collect_view()}</nav><div class="d1-tool-guide">
                <Show when=move||tool.get()=="drizzle"><h4>{t("d1.ui.drizzle_orm_in_workers")}</h4><p>{t("d1.ui.use_drizzle_orm_d1_with_env_db")}</p><CopyBox text=Signal::derive({let value=drizzle_runtime.clone();move||value.clone()})/><CopyBox text=Signal::derive({let value=drizzle_kit.clone();move||value.clone()})/></Show>
                <Show when=move||tool.get()=="prisma"><h4>{t("d1.ui.prisma_d1_adapter")}</h4><p>{t("d1.ui.use_a_supported_prisma_adapter_in_workers")}</p><CopyBox text=Signal::derive({let value=prisma.clone();move||value.clone()})/></Show>
                <Show when=move||tool.get()=="tableplus"><h4>{t("d1.ui.tableplus_cloudflare_d1_driver")}</h4><p>{t("d1.ui.use_a_tableplus_release_that_includes_its")}</p><dl class="kv">{tableplus.clone().into_iter().map(|(name,value)|view!{<><dt>{name}</dt><dd><code>{value}</code></dd></>}).collect_view()}</dl><a class="btn btn--secondary" href="https://tableplus.com/docs/overview" target="_blank" rel="noreferrer">{t("d1.ui.check_supported_tableplus_version")}</a></Show>
                <Show when=move||tool.get()=="wrangler"><h4>{t("d1.ui.wrangler_cli")}</h4><p>{t("d1.ui.authenticate_directly_with_cloudflare_merge_the_binding")}</p><CopyBox text=Signal::derive({let value=wrangler.clone();move||value.clone()})/></Show>
            </div></div>
        </section>
    }
}

#[component]
fn GatewayWizard(
    app: Ap,
    guide: ConnectGuide,
    schema: Resource<Result<Schema, AppError>>,
) -> impl IntoView {
    let database_id = guide.database_id.clone();
    view! {<><GatewayWizardCore app=app guide=guide schema=schema/><QueryPublisher app=app database_id=database_id.clone()/><GatewayManager app=app database_id=database_id/></>}
}

#[component]
fn QueryPublisher(app: Ap, database_id: String) -> impl IntoView {
    let busy = RwSignal::new(false);
    let script = RwSignal::new(String::new());
    let alias = RwSignal::new(String::new());
    let sql = RwSignal::new(String::new());
    let outputs = RwSignal::new(String::new());
    let dependencies = RwSignal::new(String::new());
    let parameters = RwSignal::new(String::new());
    let deployment = RwSignal::new(None::<GatewayDeployment>);
    let gateways = Resource::new(
        move || database_id.clone(),
        move |id| d1_gateways(app.ctx(), Some(id)),
    );
    let publish = move || {
        let params = parameters
            .get_untracked()
            .split(',')
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .enumerate()
            .map(|(index, value)| {
                let (name, value_type) = value.split_once(':').unwrap_or((value, "text"));
                QueryParameter {
                    name: name.trim().into(),
                    position: index as u32 + 1,
                    value_type: value_type.trim().to_ascii_lowercase(),
                    required: true,
                    default_value: None,
                    max_length: Some(2048),
                }
            })
            .collect();
        let query = PublishedQuery {
            alias: alias.get_untracked(),
            statement: sql.get_untracked(),
            parameters: params,
            output_columns: outputs
                .get_untracked()
                .split(',')
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(str::to_string)
                .collect(),
            dependencies: dependencies
                .get_untracked()
                .split(',')
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(str::to_string)
                .collect(),
            limit: 100,
            enabled: true,
            allow_get: false,
        };
        run(
            app,
            busy,
            d1_publish_query(
                app.ctx(),
                PublishQueryRequest {
                    script_name: script.get_untracked(),
                    query,
                    confirmed: true,
                },
            ),
            move |value| {
                deployment.set(Some(value));
                app.ok(&ts("d1.gw.query_published"))
            },
        )
    };
    view! {<details class="d1-gateway d1-query-publisher"><summary><span><Icon name="code"/><b>{t("d1.ui.publish_fixed_sql_as_api")}</b></span><small>{t("d1.ui.post_only_no_arbitrary_sql")}</small></summary><div class="stack"><div class="inline-note"><Icon name="lock"/><p>{t("d1.ui.only_a_parsed_read_only_select_with")}</p></div><Field label=t("d1.ui.managed_gateway")><select class="select" on:change=move|event|script.set(event_target_value(&event))><option value="">{t("d1.ui.choose_a_gateway")}</option>{move||gateways.get().and_then(Result::ok).map(|values|values.into_iter().map(|gateway|view!{<option value=gateway.script_name.clone()>{gateway.manifest.display_name}</option>}).collect_view())}</select></Field><Field help="d1.policy" label=t("d1.ui.public_query_alias")><input class="input input--mono" placeholder="products-by-category" prop:value=move||alias.get() on:input=move|event|alias.set(event_target_value(&event).to_ascii_lowercase())/></Field><Field help="d1.sql" label=t("d1.ui.fixed_select")><textarea class="input input--mono" rows="6" placeholder="SELECT id, name FROM products WHERE category = ?1 LIMIT 100" prop:value=move||sql.get() on:input=move|event|sql.set(event_target_value(&event))></textarea></Field><div class="d1-form-grid"><Field label=t("d1.sql.parameters") hint=t("d1.ui.one_text_name_per_line_in_1")><textarea class="input input--mono" rows="3" placeholder="category" prop:value=move||parameters.get() on:input=move|event|parameters.set(event_target_value(&event))></textarea></Field><Field help="d1.policy" label=t("d1.ui.output_columns")><input class="input input--mono" placeholder="id, name" prop:value=move||outputs.get() on:input=move|event|outputs.set(event_target_value(&event))/></Field><Field help="d1.policy" label=t("d1.ui.schema_dependencies")><input class="input input--mono" placeholder="products" prop:value=move||dependencies.get() on:input=move|event|dependencies.set(event_target_value(&event))/></Field></div><button class="btn btn--primary" disabled=move||busy.get()||script.get().is_empty()||alias.get().is_empty()||sql.get().is_empty()||outputs.get().is_empty() on:click=move |_|publish()>{t("d1.ui.validate_and_publish")}</button>{move||deployment.get().and_then(|value|value.env).map(|env|view!{<div class="inline-note inline-note--warn"><Icon name="key"/><div><b>{t("d1.ui.gateway_updated_copy_the_rotated_key")}</b><CopyBox text=Signal::derive(move||env.clone())/></div></div>})}</div></details>}
}

#[component]
fn GatewayManager(app: Ap, database_id: String) -> impl IntoView {
    let reload = RwSignal::new(0u32);
    let busy = RwSignal::new(false);
    let reveal = RwSignal::new(None::<GatewayDeployment>);
    let test_script = RwSignal::new(String::new());
    let test_key = RwSignal::new(String::new());
    let test_result = RwSignal::new(None::<GatewayTestResult>);
    let delete_target = RwSignal::new(None::<Gateway>);
    let delete_open = RwSignal::new(false);
    let confirmation = RwSignal::new(String::new());
    let gateways = Resource::new(
        move || (database_id.clone(), reload.get()),
        move |(id, _)| d1_gateways(app.ctx(), Some(id)),
    );
    let change_state = move |gateway: Gateway, disabled: bool| {
        run(
            app,
            busy,
            d1_set_gateway_disabled(app.ctx(), gateway.script_name, disabled),
            move |value| {
                reveal.set(Some(value));
                reload.update(|value| *value += 1);
                app.ok(&ts(if disabled {
                    "d1.gw.disabled"
                } else {
                    "d1.gw.enabled"
                }))
            },
        );
    };
    let rotate = move |gateway: Gateway| change_state(gateway, false);
    let export = move |script: String| {
        run(
            app,
            busy,
            d1_export_gateway_project(app.ctx(), Some(script), None),
            move |project| {
                #[cfg(feature = "hydrate")]
                download_base64(
                    project.filename,
                    project.content_base64,
                    "application/zip".into(),
                );
                app.ok(&ts("d1.gw.exported"))
            },
        )
    };
    let test = move || {
        run(
            app,
            busy,
            d1_test_gateway(
                app.ctx(),
                GatewayTestRequest {
                    script_name: test_script.get_untracked(),
                    key: test_key.get_untracked(),
                },
            ),
            move |value| test_result.set(Some(value)),
        )
    };
    view! {
        <section class="d1-gateway d1-gateway-manager">
            <div class="d1-section-head"><div><h3>{t("d1.ui.gateway_lifecycle")}</h3><crate::onboarding::HelpTrigger topic="d1.key"/><p>{t("d1.ui.rediscovered_from_cloudflare_worker_settings_updating_state")}</p></div><button class="btn btn--secondary" on:click=move |_|reload.update(|value|*value+=1)><Icon name="refresh"/>{t("cloud_deploy.refresh")}</button></div>
            <Suspense fallback=move||view!{<SkeletonRows n=2/>}>{move||gateways.get().map(|result|match result{Err(error)=>view!{<ErrorState err=error manual="d1-connect"/>}.into_any(),Ok(values)if values.is_empty()=>view!{<EmptyState icon="server" title=t("d1.ui.no_managed_gateway") body=t("d1.ui.deploy_one_above_existing_independent_workers_remain")/>}.into_any(),Ok(values)=>view!{<div class="d1-managed-list">{values.into_iter().map(|gateway|{let disable_gateway=gateway.clone();let rotate_gateway=gateway.clone();let delete_gateway=gateway.clone();let export_script=gateway.script_name.clone();view!{<article><div><span class="d1-feature-icon"><Icon name="server"/></span><div><b>{gateway.manifest.display_name}</b><code>{gateway.script_name}</code><small>{gateway.detail}</small></div></div><Badge tone=if gateway.manifest.disabled{"neutral"}else{"ok"} text=Signal::derive(move || if gateway.manifest.disabled{ts("common.disabled")}else{ts("common.enabled")})/><div class="actions">{gateway.endpoint.map(|endpoint|view!{<a class="btn btn--secondary btn--sm" href=endpoint target="_blank" rel="noreferrer">{t("d1.ui.endpoint")}</a>})}<button class="btn btn--secondary btn--sm" disabled=move||busy.get() on:click=move |_|export(export_script.clone())>{t("d1.ui.export_project")}</button><button class="btn btn--secondary btn--sm" disabled=move||busy.get() on:click=move |_|rotate(rotate_gateway.clone())>{t("d1.ui.rotate_key")}</button><button class="btn btn--secondary btn--sm" disabled=move||busy.get() on:click=move |_|change_state(disable_gateway.clone(),!disable_gateway.manifest.disabled)>{if gateway.manifest.disabled{t("d1.ui.enable")}else{t("d1.ui.disable")}}</button><button class="btn btn--danger btn--sm" on:click=move |_|{delete_target.set(Some(delete_gateway.clone()));delete_open.set(true)}>{t("d1.ui.delete_worker")}</button></div></article>}}).collect_view()}</div>}.into_any()})}</Suspense>
            {move||reveal.get().and_then(|value|value.env).map(|env|view!{<div class="inline-note inline-note--warn"><Icon name="key"/><div><b>{t("d1.ui.store_the_new_key_now")}</b><p>{t("d1.ui.the_previous_key_stops_working_after_propagation")}</p><CopyBox text=Signal::derive(move||env.clone())/></div></div>})}
            <details class="d1-api-test"><summary>{t("d1.ui.test_an_authenticated_gateway_connection")}</summary><div class="stack"><Field label=t("d1.ui.worker_script")><input class="input input--mono" prop:value=move||test_script.get() on:input=move|event|test_script.set(event_target_value(&event))/></Field><Field help="d1.key" label=t("d1.ui.one_time_server_key") hint=t("d1.ui.sent_only_to_this_server_action_and")><input class="input input--mono" type="password" autocomplete="off" prop:value=move||test_key.get() on:input=move|event|test_key.set(event_target_value(&event))/></Field><button class="btn btn--secondary" disabled=move||busy.get()||test_key.get().is_empty() on:click=move |_|test()>{t("d1.ui.run_select_1_health_check")}</button>{move||test_result.get().map(|value|view!{<div class="inline-note"><Icon name=if value.ready{"check"}else{"alert"}/><div><b>{if value.ready{t("d1.ui.gateway_ready")}else{t("d1.ui.connection_failed")}}</b><p>{value.message}</p>{value.request_id.map(|id|view!{<code>{format!("request {id}")}</code>})}</div></div>})}</div></details>
            <Confirm open=delete_open title=t("d1.gw.delete_title") confirm=t("d1.gw.delete_confirm") danger=true pending=Signal::derive(move||busy.get()) on_confirm=Callback::new(move |_|{let Some(gateway)=delete_target.get_untracked()else{return};run(app,busy,d1_delete_gateway(app.ctx(),gateway.script_name,confirmation.get_untracked()),move|_|{delete_target.set(None);delete_open.set(false);confirmation.set(String::new());reload.update(|value|*value+=1);app.ok(&ts("d1.gw.gw_deleted"))})})><p>{t("d1.ui.this_removes_only_the_managed_worker_the")}</p><Field label=t("d1.ui.type_the_exact_gateway_or_script_name")><input class="input input--mono" prop:value=move||confirmation.get() on:input=move|event|confirmation.set(event_target_value(&event))/></Field></Confirm>
        </section>
    }
}

#[component]
fn GatewayWizardCore(
    app: Ap,
    guide: ConnectGuide,
    schema: Resource<Result<Schema, AppError>>,
) -> impl IntoView {
    let step = RwSignal::new(1u8);
    let busy = RwSignal::new(false);
    let name = RwSignal::new(format!("{} API", guide.database_name));
    let script = RwSignal::new(format!(
        "flarearc-d1-{}",
        guide
            .database_name
            .to_ascii_lowercase()
            .chars()
            .map(|character| if character.is_ascii_alphanumeric() {
                character
            } else {
                '-'
            })
            .collect::<String>()
            .trim_matches('-')
    ));
    let table_name = RwSignal::new(String::new());
    let alias = RwSignal::new(String::new());
    let read_columns = RwSignal::new(Vec::<String>::new());
    let write_columns = RwSignal::new(Vec::<String>::new());
    let allow_insert = RwSignal::new(false);
    let allow_update = RwSignal::new(false);
    let allow_delete = RwSignal::new(false);
    let policies = RwSignal::new(Vec::<GatewayTable>::new());
    let reviewed = RwSignal::new(false);
    let deployed = RwSignal::new(None::<GatewayDeployment>);
    let display_database_name = guide.database_name.clone();
    let display_account_id = guide.account_id.clone();
    let display_database_id = guide.database_id.clone();
    let draft_account_id = guide.account_id.clone();
    let draft_database_id = guide.database_id.clone();
    let current_table = move || {
        schema.get().and_then(Result::ok).and_then(|value| {
            value
                .tables
                .into_iter()
                .find(|table| table.name == table_name.get())
        })
    };
    let choose_table = move |value: String| {
        table_name.set(value.clone());
        alias.set(
            value
                .to_ascii_lowercase()
                .chars()
                .map(|character| {
                    if character.is_ascii_alphanumeric() {
                        character
                    } else {
                        '-'
                    }
                })
                .collect::<String>()
                .trim_matches('-')
                .into(),
        );
        if let Some(table) = schema
            .get()
            .and_then(Result::ok)
            .and_then(|schema| schema.tables.into_iter().find(|table| table.name == value))
        {
            read_columns.set(
                table
                    .columns
                    .iter()
                    .filter(|column| column.hidden == 0 && !is_sensitive_name(&column.name))
                    .map(|column| column.name.clone())
                    .collect(),
            );
            write_columns.set(vec![]);
        }
        allow_insert.set(false);
        allow_update.set(false);
        allow_delete.set(false);
        reviewed.set(false);
    };
    let add_policy = move || {
        let Some(table) = current_table() else {
            app.toast(false, &ts("d1.gw.choose_table"));
            return;
        };
        let public_alias = alias.get_untracked();
        if public_alias.is_empty() || read_columns.get_untracked().is_empty() {
            app.toast(false, &ts("d1.gw.choose_alias"));
            return;
        }
        if (allow_update.get_untracked() || allow_delete.get_untracked())
            && table.stable_identity.is_empty()
        {
            app.toast(false, &ts("d1.gw.need_pk"));
            return;
        }
        let mut operations = vec!["read".into()];
        if allow_insert.get_untracked() {
            operations.push("insert".into())
        }
        if allow_update.get_untracked() {
            operations.push("update".into())
        }
        if allow_delete.get_untracked() {
            operations.push("delete".into())
        }
        let write = write_columns.get_untracked();
        policies.update(|items| {
            items.retain(|item| item.actual_table != table.name && item.alias != public_alias);
            items.push(GatewayTable {
                alias: public_alias,
                actual_table: table.name,
                identity_columns: table.stable_identity,
                read_columns: read_columns.get_untracked(),
                insert_columns: if allow_insert.get_untracked() {
                    write.clone()
                } else {
                    vec![]
                },
                update_columns: if allow_update.get_untracked() {
                    write
                } else {
                    vec![]
                },
                operations,
                filters: read_columns.get_untracked(),
                sorts: read_columns.get_untracked(),
                schema_fingerprint: String::new(),
                side_effects_reviewed: false,
            })
        });
        app.ok(&ts("d1.gw.policy_added"));
    };
    let make_draft = move |confirm: bool| -> Option<GatewayDeploy> {
        let schema_value = schema.get().and_then(Result::ok)?;
        let mut tables = policies.get_untracked();
        if tables.is_empty() {
            return None;
        }
        for table in &mut tables {
            table.schema_fingerprint = schema_value.fingerprint.clone();
            table.side_effects_reviewed =
                !table.operations.iter().any(|operation| operation != "read")
                    || reviewed.get_untracked();
        }
        Some(GatewayDeploy {
            database_id: draft_database_id.clone(),
            script_name: script.get_untracked(),
            confirm,
            manifest: GatewayManifest {
                format_version: 1,
                template_version: "1.0.0".into(),
                gateway_id: String::new(),
                account_id: draft_account_id.clone(),
                database_id: draft_database_id.clone(),
                display_name: name.get_untracked(),
                tables,
                queries: vec![],
                limits: GatewayLimits::default(),
                revision: 1,
                disabled: false,
            },
        })
    };
    let deploy_draft = make_draft.clone();
    let deploy = Callback::new(move |_: ()| {
        let Some(input) = deploy_draft(true) else {
            app.toast(false, &ts("d1.gw.need_policy"));
            return;
        };
        if input
            .manifest
            .tables
            .iter()
            .any(|table| table.operations.iter().any(|operation| operation != "read"))
            && !reviewed.get_untracked()
        {
            app.toast(false, &ts("d1.gw.confirm_review"));
            return;
        }
        run(
            app,
            busy,
            d1_deploy_gateway(app.ctx(), input),
            move |value| {
                deployed.set(Some(value));
                step.set(4);
                app.ok(&ts("d1.gw.deployed"))
            },
        )
    });
    let export = Callback::new(move |_: ()| {
        let Some(input) = make_draft(false) else {
            app.toast(false, &ts("d1.gw.need_policy"));
            return;
        };
        run(
            app,
            busy,
            d1_export_gateway_project(app.ctx(), None, Some(input)),
            move |project| {
                #[cfg(feature = "hydrate")]
                download_base64(
                    project.filename,
                    project.content_base64,
                    "application/zip".into(),
                );
                app.ok(&ts("d1.gw.project_exported"))
            },
        )
    });
    view! {<section class="d1-gateway"><div class="d1-section-head"><div><h3>"Backend API Gateway"</h3><p>{t("d1.ui.deploy_a_user_owned_worker_with_explicit")}</p></div><Badge tone="ok" text=t("d1.gw.recommended")/></div><div class="d1-wizard-steps">{[(1,"d1.ui.target"),(2,"d1.ui.policies"),(3,"d1.ui.review"),(4,"d1.ui.connect")].into_iter().map(|(number,label)|view!{<button data-active=move||(step.get()==number).to_string() data-done=move||(step.get()>number).to_string() on:click=move |_|if number<=step.get(){step.set(number)}><span>{number}</span><b>{t(label)}</b></button>}).collect_view()}</div>
    <Show when=move||step.get()==1><div class="d1-wizard-panel"><dl class="kv"><dt>{t("d1.ui.database")}</dt><dd><b>{display_database_name.clone()}</b></dd><dt>{t("mail.suppress.scope_account")}</dt><dd><code>{display_account_id.clone()}</code></dd><dt>{t("d1.ui.database_id")}</dt><dd><code>{display_database_id.clone()}</code></dd></dl><Field label=t("d1.ui.gateway_name")><input class="input" prop:value=move||name.get() on:input=move|event|name.set(event_target_value(&event))/></Field><Field label=t("d1.ui.worker_script")><input class="input input--mono" prop:value=move||script.get() on:input=move|event|script.set(event_target_value(&event).to_ascii_lowercase())/></Field><button class="btn btn--primary" disabled=move||name.get().is_empty()||script.get().is_empty() on:click=move |_|step.set(2)>{t("d1.ui.configure_policies")}<Icon name="arrow-right"/></button></div></Show>
    <Show when=move||step.get()==2><div class="d1-wizard-panel"><div class="inline-note"><Icon name="lock"/><p>{t("d1.ui.nothing_is_exposed_until_a_table_policy")}</p></div><Field help="d1.policy" label=t("d1.ui.base_table")><select class="select" on:change=move|event|choose_table(event_target_value(&event))><option value="">{t("d1.ui.choose_table")}</option>{move||schema.get().and_then(Result::ok).map(|value|value.tables.into_iter().filter(|table|table.writable).map(|table|view!{<option value=table.name.clone()>{table.name.clone()}</option>}).collect_view())}</select></Field><Field help="d1.policy" label=t("d1.ui.public_alias")><input class="input input--mono" prop:value=move||alias.get() on:input=move|event|alias.set(event_target_value(&event).to_ascii_lowercase())/></Field>{move||current_table().map(|table|{let columns=table.columns.into_iter().filter(|column|column.hidden==0).collect::<Vec<_>>();view!{<div class="d1-policy-columns"><h5>{t("d1.ui.readable_columns")}</h5><crate::onboarding::HelpTrigger topic="d1.policy"/>{columns.clone().into_iter().map(|column|{let name=column.name.clone();let checked_name=name.clone();let change_name=name.clone();let sensitive=is_sensitive_name(&name);view!{<label data-sensitive=sensitive.to_string()><input type="checkbox" checked=move||read_columns.get().contains(&checked_name) on:change=move|event|{let checked=event_target_checked(&event);read_columns.update(|items|if checked{if !items.contains(&change_name){items.push(change_name.clone())}}else{items.retain(|item|item!=&change_name)})}/><span><code>{column.name}</code><small>{column.affinity}</small></span>{sensitive.then(||view!{<Badge tone="bad" text=t("d1.gw.review")/>})}</label>}}).collect_view()}<h5>{t("d1.ui.writable_columns")}</h5>{columns.into_iter().filter(|column|!column.generated&&!table.stable_identity.contains(&column.name)).map(|column|{let name=column.name.clone();let checked_name=name.clone();view!{<label><input type="checkbox" checked=move||write_columns.get().contains(&checked_name) on:change=move|event|{let checked=event_target_checked(&event);write_columns.update(|items|if checked{if !items.contains(&name){items.push(name.clone())}}else{items.retain(|item|item!=&name)})}/><span><code>{column.name}</code><small>{column.affinity}</small></span></label>}}).collect_view()}</div>}})}<div class="d1-operation-grid"><label class="check"><input type="checkbox" checked disabled/><span>{t("mcp.read")}</span></label><label class="check"><input type="checkbox" prop:checked=move||allow_insert.get() on:change=move|event|allow_insert.set(event_target_checked(&event))/><span>{t("d1.ui.insert")}</span></label><label class="check"><input type="checkbox" prop:checked=move||allow_update.get() on:change=move|event|allow_update.set(event_target_checked(&event))/><span>{t("remote.action.update")}</span></label><label class="check"><input type="checkbox" prop:checked=move||allow_delete.get() on:change=move|event|allow_delete.set(event_target_checked(&event))/><span>{t("mail.rule.btn_delete")}</span></label></div><button class="btn btn--secondary" on:click=move |_|add_policy()>{t("d1.ui.add_or_replace_table_policy")}</button><div class="d1-policy-summary">{move||policies.get().into_iter().map(|policy|{let table=policy.actual_table.clone();view!{<article><div><b>{policy.alias}</b><small>{format!("{} · {} · {} readable columns",policy.actual_table,policy.operations.join(" / "),policy.read_columns.len())}</small></div><button class="btn btn--icon" aria-label=t("d1.ui.remove_policy") on:click=move |_|policies.update(|items|items.retain(|item|item.actual_table!=table))><Icon name="trash"/></button></article>}}).collect_view()}</div><button class="btn btn--primary" disabled=move||policies.get().is_empty() on:click=move |_|step.set(3)>{t("cloud_deploy.review_btn")}<Icon name="arrow-right"/></button></div></Show>
    <Show when=move||step.get()==3><div class="d1-wizard-panel"><div class="d1-review"><div><span>{t("d1.ui.owner")}</span><b>{t("d1.ui.your_cloudflare_account")}</b></div><div><span>{t("d1.ui.runtime")}</span><b>{t("d1.ui.cloudflare_only")}</b></div><div><span>{t("access.policies.title")}</span><b>{move||tx!("d1.ui.table_count",n=policies.get().len())}</b></div><div><span>{t("ssh.auth")}</span><b>{t("d1.ui.one_time_server_key")}</b></div></div><div class="inline-note"><Icon name="alert"/><p>{t("d1.ui.workers_and_d1_usage_may_incur_charges")}</p></div><Show when=move||policies.get().iter().any(|table|table.operations.iter().any(|operation|operation!="read"))><label class="check"><input type="checkbox" prop:checked=move||reviewed.get() on:change=move|event|reviewed.set(event_target_checked(&event))/><span>{t("d1.ui.i_reviewed_triggers_cascades_writable_columns_and")}</span></label></Show><div class="row"><button class="btn btn--secondary" on:click=move |_|step.set(2)>{t("cloud_deploy.back")}</button><button class="btn btn--secondary" disabled=move||busy.get() on:click=move |_|export.run(())><Icon name="download"/>{t("d1.ui.export_project")}</button><button class="btn btn--primary" class:is-busy=move||busy.get() disabled=move||busy.get()||(policies.get().iter().any(|table|table.operations.iter().any(|operation|operation!="read"))&&!reviewed.get()) on:click=move |_|deploy.run(())>{t("d1.ui.deploy_gateway")}</button></div></div></Show>
    <Show when=move||step.get()==4>{move||deployed.get().map(|value|{let env=value.env.unwrap_or_default();let openapi=value.openapi_json;let openapi_copy=openapi.clone();let filename=format!("{}-openapi.json",value.gateway.script_name);view!{<div class="d1-wizard-panel d1-deployed"><div class="inline-note inline-note--warn"><Icon name="key"/><div><b>{t("d1.ui.store_the_server_key_now")}</b><p>{t("d1.ui.the_previous_key_is_unavailable_after_this")}</p><CopyBox text=Signal::derive(move||env.clone())/></div></div><details open><summary>{t("d1.ui.working_server_examples")}</summary><div class="d1-example-list">{value.examples.into_iter().map(|(language,code)|view!{<article><h5>{language}</h5><CopyBox text=Signal::derive(move||code.clone())/></article>}).collect_view()}</div></details><details><summary>"OpenAPI 3.1"</summary><button class="btn btn--secondary" on:click=move |_|save_text(filename.clone(),openapi.clone(),"application/json".into())><Icon name="download"/>{t("d1.ui.download_openapi")}</button><CopyBox text=Signal::derive(move||openapi_copy.clone())/></details></div>}})}</Show></section>}
}

#[cfg(any())]
#[component]
fn GatewayWizardCoreLegacy(
    app: Ap,
    guide: ConnectGuide,
    schema: Resource<Result<Schema, AppError>>,
) -> impl IntoView {
    let step = RwSignal::new(1u8);
    let read_only = RwSignal::new(true);
    let side_effects_reviewed = RwSignal::new(false);
    let name = RwSignal::new(format!("{} API", guide.database_name));
    let table_name = RwSignal::new(String::new());
    let alias = RwSignal::new(String::new());
    let read_columns = RwSignal::new(Vec::<String>::new());
    let write_columns = RwSignal::new(Vec::<String>::new());
    let script = RwSignal::new(format!(
        "flarearc-d1-{}",
        guide
            .database_name
            .to_ascii_lowercase()
            .chars()
            .map(|character| if character.is_ascii_alphanumeric() {
                character
            } else {
                '-'
            })
            .collect::<String>()
            .trim_matches('-')
    ));
    let busy = RwSignal::new(false);
    let deployed = RwSignal::new(None::<GatewayDeployment>);
    let gateways = Resource::new(
        {
            let id = guide.database_id.clone();
            move || id.clone()
        },
        {
            let app = app;
            move |id| d1_gateways(app.ctx(), Some(id))
        },
    );
    let current_table = move || {
        schema.get().and_then(Result::ok).and_then(|value| {
            value
                .tables
                .into_iter()
                .find(|table| table.name == table_name.get())
        })
    };
    let choose_table = move |value: String| {
        table_name.set(value.clone());
        alias.set(
            value
                .to_ascii_lowercase()
                .chars()
                .map(|character| {
                    if character.is_ascii_alphanumeric() {
                        character
                    } else {
                        '-'
                    }
                })
                .collect::<String>()
                .trim_matches('-')
                .to_string(),
        );
        if let Some(table) = schema
            .get()
            .and_then(Result::ok)
            .and_then(|schema| schema.tables.into_iter().find(|table| table.name == value))
        {
            let safe = table
                .columns
                .iter()
                .filter(|column| {
                    !column.generated && column.hidden == 0 && !is_sensitive_name(&column.name)
                })
                .map(|column| column.name.clone())
                .collect::<Vec<_>>();
            let writable = table
                .columns
                .iter()
                .filter(|column| {
                    !column.generated
                        && column.hidden == 0
                        && !table.stable_identity.contains(&column.name)
                        && !is_sensitive_name(&column.name)
                })
                .map(|column| column.name.clone())
                .collect::<Vec<_>>();
            read_columns.set(safe);
            write_columns.set(writable)
        }
    };
    let draft = move |confirm: bool| -> Option<GatewayDeploy> {
        let schema_value = schema.get().and_then(Result::ok)?;
        let table = current_table()?;
        let operations = if read_only.get_untracked() {
            vec!["read".into()]
        } else {
            vec![
                "read".into(),
                "insert".into(),
                "update".into(),
                "delete".into(),
            ]
        };
        Some(GatewayDeploy {
            database_id: guide.database_id.clone(),
            script_name: script.get_untracked(),
            confirm,
            manifest: GatewayManifest {
                format_version: 1,
                template_version: "1.0.0".into(),
                gateway_id: String::new(),
                account_id: guide.account_id.clone(),
                database_id: guide.database_id.clone(),
                display_name: name.get_untracked(),
                tables: vec![GatewayTable {
                    alias: alias.get_untracked(),
                    actual_table: table.name.clone(),
                    identity_columns: table.stable_identity.clone(),
                    read_columns: read_columns.get_untracked(),
                    insert_columns: if read_only.get_untracked() {
                        vec![]
                    } else {
                        write_columns.get_untracked()
                    },
                    update_columns: if read_only.get_untracked() {
                        vec![]
                    } else {
                        write_columns.get_untracked()
                    },
                    operations,
                    filters: read_columns.get_untracked(),
                    sorts: read_columns.get_untracked(),
                    schema_fingerprint: schema_value.fingerprint,
                    side_effects_reviewed: read_only.get_untracked()
                        || side_effects_reviewed.get_untracked(),
                }],
                queries: vec![],
                limits: GatewayLimits::default(),
                revision: 1,
                disabled: false,
            },
        })
    };
    let deploy_draft = draft.clone();
    let deploy = move || {
        if !read_only.get_untracked() && !side_effects_reviewed.get_untracked() {
            app.toast(false, crate::i18n::ts("d1.crud_deploy_note"));
            return;
        }
        let Some(input) = deploy_draft(true) else {
            return;
        };
        run(
            app,
            busy,
            d1_deploy_gateway(app.ctx(), input),
            move |value| {
                deployed.set(Some(value));
                gateways.refetch();
                app.ok(&ts("d1.gw.deployed_verified"))
            },
        )
    };
    let export = move || {
        if !read_only.get_untracked() && !side_effects_reviewed.get_untracked() {
            app.toast(false, crate::i18n::ts("d1.crud_export_note"));
            return;
        }
        let Some(input) = draft(false) else { return };
        run(
            app,
            busy,
            d1_export_gateway_project(app.ctx(), None, Some(input)),
            move |project| {
                #[cfg(feature = "hydrate")]
                download_base64(
                    project.filename,
                    project.content_base64,
                    "application/zip".into(),
                );
                app.ok(&ts("d1.gw.deployed_no_secrets"))
            },
        )
    };
    (
        view! {
            <section class="d1-gateway">
                <div class="d1-section-head"><div><h3>"Backend API Gateway"</h3><p>{t("d1.ui.deploy_a_user_owned_worker_with_a")}</p></div><Badge tone="ok" text=t("d1.gw.recommended")/></div>
                <div class="d1-wizard-steps">{[(1,"Database"),(2,"Policy"),(3,"Review"),(4,"Deploy")].into_iter().map(|(number,label)|view!{<button data-active=move||(step.get()==number).to_string() on:click=move |_|step.set(number)><span>{number}</span><b>{label}</b></button>}).collect_view()}</div>
                <div class="d1-wizard-panel"><Field label=t("d1.ui.gateway_name")><input class="input" prop:value=move||name.get() on:input=move|event|name.set(event_target_value(&event))/></Field><Field label=t("d1.ui.worker_script")><input class="input input--mono" prop:value=move||script.get() on:input=move|event|script.set(event_target_value(&event).to_ascii_lowercase())/></Field><Field label=t("d1.ui.published_table")><select class="select" on:change=move|event|choose_table(event_target_value(&event))><option value="">{t("d1.csv.choose_table")}</option>{move||schema.get().and_then(Result::ok).map(|value|value.tables.into_iter().filter(|table|table.object_type=="table").map(|table|view!{<option value=table.name.clone()>{table.name.clone()}</option>}).collect_view())}</select></Field><Field help="d1.policy" label=t("d1.ui.public_alias")><input class="input input--mono" prop:value=move||alias.get() on:input=move|event|alias.set(event_target_value(&event).to_ascii_lowercase())/></Field><label class="d1-choice"><input type="radio" name="gateway-policy" checked=move||read_only.get() on:change=move |_|read_only.set(true)/><span><b>{t("drive.read_only")}</b><small>{t("d1.ui.recommended_default")}</small></span></label><label class="d1-choice"><input type="radio" name="gateway-policy" checked=move||!read_only.get() on:change=move |_|read_only.set(false)/><span><b>{t("d1.ui.selected_crud")}</b><small>{t("d1.ui.requires_stable_identity_and_server_validation")}</small></span></label><div class="inline-note"><Icon name="lock"/><p>{move||format!("{} readable columns and {} writable columns selected automatically; sensitive-looking fields remain excluded.",read_columns.get().len(),write_columns.get().len())}</p></div><div class="row"><button class="btn btn--secondary" disabled=move||busy.get()||table_name.get().is_empty() on:click=move |_|export()><Icon name="download"/>{t("d1.ui.export_project")}</button><button class="btn btn--primary" disabled=move||busy.get()||table_name.get().is_empty()||alias.get().is_empty() on:click=move |_|deploy()>{t("d1.ui.review_and_deploy")}</button></div></div>
                {move||deployed.get().map(|value|{let env=value.env.unwrap_or_default();let openapi=value.openapi_json;let openapi_copy=openapi.clone();let filename=format!("{}-openapi.json",value.gateway.script_name);view!{<div class="d1-deployed"><div class="inline-note inline-note--warn"><Icon name="key"/><div><b>{t("d1.ui.gateway_deployed_store_this_key_now")}</b><p>{t("d1.ui.the_runtime_depends_only_on_cloudflare_after")}</p><CopyBox text=Signal::derive(move||env.clone())/></div></div><details open><summary>{t("d1.ui.developer_examples")}</summary><div class="d1-example-list">{value.examples.into_iter().map(|(language,code)|view!{<article><h5>{language}</h5><CopyBox text=Signal::derive(move||code.clone())/></article>}).collect_view()}</div></details><details><summary>"OpenAPI 3.1"</summary><div class="row"><button class="btn btn--secondary" on:click=move |_|save_text(filename.clone(),openapi.clone(),"application/json".into())><Icon name="download"/>{t("d1.ui.download_openapi")}</button></div><CopyBox text=Signal::derive(move||openapi_copy.clone())/></details></div>}})}
            </section>
        },
        view! {<Show when=move||!read_only.get()><label class="check d1-side-effect-review"><input type="checkbox" prop:checked=move||side_effects_reviewed.get() on:change=move|event|side_effects_reviewed.set(event_target_checked(&event))/><span>{t("d1.ui.i_reviewed_triggers_cascades_writable_columns_and")}</span></label></Show>},
    )
    /* Legacy dense wizard rendering retained temporarily for source comparison.
    view!{<section class="d1-gateway"><div class="d1-section-head"><div><h3>"Backend API Gateway"</h3><p>"Deploy a small Worker into your account with a D1 binding, explicit policy and a one-time server key."</p></div><Badge tone="ok" text=t("d1.gw.recommended")/></div>{move||gateways.get().and_then(Result::ok).filter(|values|!values.is_empty()).map(|values|view!{<div class="d1-gateway-list"><h4>"Managed Gateways"</h4>{values.into_iter().map(|gateway|view!{<article><div><b>{gateway.manifest.display_name}</b><code>{gateway.script_name}</code></div><Badge tone=if gateway.manifest.disabled{"neutral"}else{"ok"} text=if gateway.manifest.disabled{"Disabled"}else{"Deployed"}/>{gateway.endpoint.map(|endpoint|view!{<a class="btn btn--secondary btn--sm" href=endpoint target="_blank" rel="noreferrer">"Open endpoint"</a>})}</article>}).collect_view()}</div>})}<div class="d1-wizard-steps">{[(1,"Database"),(2,"Access policy"),(3,"Review"),(4,"Deploy")].into_iter().map(|(number,label)|view!{<button data-active=move||(step.get()==number).to_string() data-done=move||(step.get()>number).to_string() on:click=move |_|if number<=step.get(){step.set(number)}><span>{number}</span><b>{label}</b></button>}).collect_view()}</div><Show when=move||step.get()==1><div class="d1-wizard-panel"><h4>"Database target"</h4><dl class="kv"><dt>"Database"</dt><dd><b>{guide.database_name.clone()}</b></dd><dt>"Database ID"</dt><dd><code>{guide.database_id.clone()}</code></dd><dt>"Account ID"</dt><dd><code>{guide.account_id.clone()}</code></dd></dl><Field label="Gateway name"><input class="input" prop:value=move||name.get() on:input=move|event|name.set(event_target_value(&event))/></Field><Field label="Worker script name"><input class="input input--mono" prop:value=move||script.get() on:input=move|event|script.set(event_target_value(&event).to_ascii_lowercase())/></Field><button class="btn btn--primary" on:click=move |_|step.set(2)>"Choose access"<Icon name="arrow-right"/></button></div></Show><Show when=move||step.get()==2><div class="d1-wizard-panel"><h4>"Default-deny policy"</h4><div class="inline-note"><Icon name="lock"/><p>"No table is exposed until you select it. Read-only is the default; writes require a stable primary key and explicit columns."</p></div><Field label="Table"><select class="select" prop:value=move||table_name.get() on:change=move|event|choose_table(event_target_value(&event))><option value="">"Choose a base table"</option>{move||schema.get().and_then(Result::ok).map(|value|value.tables.into_iter().filter(|table|table.object_type=="table").map(|table|view!{<option value=table.name.clone()>{table.name}</option>}).collect_view())}</select></Field><Show when=move||current_table().is_some()>{move||current_table().map(|table|view!{<div class="d1-policy-columns"><h5>"Readable columns"</h5>{table.columns.into_iter().filter(|column|column.hidden==0).map(|column|{let name=column.name.clone();let check_name=name.clone();view!{<label data-sensitive=is_sensitive_name(&name).to_string()><input type="checkbox" checked=move||read_columns.get().contains(&check_name) on:change=move|event|{let checked=event_target_checked(&event);read_columns.update(|values|if checked{if !values.contains(&name){values.push(name.clone())}}else{values.retain(|value|value!=&name)})}/><span><code>{column.name}</code><small>{column.affinity}</small></span>{is_sensitive_name(&name).then(||view!{<Badge tone="bad" text=t("d1.gw.review")/>})}</label>}).collect_view()}</div>})}</Show><label class="d1-choice"><input type="radio" name="gateway-mode" checked=move||read_only.get() on:change=move |_|read_only.set(true)/><span><b>"Read only"</b><small>"List and fetch selected columns"</small></span><Badge tone="ok" text=t("d1.gw.default")/></label><label class="d1-choice"><input type="radio" name="gateway-mode" checked=move||!read_only.get() on:change=move |_|read_only.set(false)/><span><b>"Selected CRUD"</b><small>"Insert, update or delete selected non-key columns"</small></span></label><Field label="Public table alias"><input class="input input--mono" placeholder="products" prop:value=move||alias.get() on:input=move|event|alias.set(event_target_value(&event).to_ascii_lowercase())/></Field><button class="btn btn--primary" disabled=move||alias.get().is_empty()||read_columns.get().is_empty()||current_table().is_none() on:click=move |_|step.set(3)>"Review policy"<Icon name="arrow-right"/></button></div></Show><Show when=move||step.get()==3><div class="d1-wizard-panel"><h4>"Deployment review"</h4><div class="d1-review"><div><span>"Worker owner"</span><b>"Your Cloudflare account"</b></div><div><span>"Runtime dependency"</span><b>"Cloudflare only"</b></div><div><span>"Authentication"</span><b>"One-time 256-bit server key"</b></div><div><span>"Policy"</span><b>{move||format!("{} · {} columns",if read_only.get(){"Read only"}else{"Selected CRUD"},read_columns.get().len())}</b></div></div><div class="inline-note"><Icon name="alert"/><p>"Workers and D1 usage may incur charges. The key is for trusted backend code, not browsers or mobile apps. FlareArc cannot retrieve it later."</p></div><div class="row"><button class="btn btn--secondary" on:click=move |_|step.set(2)>"Back"</button><button class="btn btn--primary" on:click=move |_|step.set(4)>"Confirm deployment"</button></div></div></Show><Show when=move||step.get()==4><div class="d1-wizard-panel">{move||deployed.get().map(|value|{let env=value.env.unwrap_or_default();let openapi=value.openapi_json;view!{<div class="d1-deployed"><span class="d1-feature-icon"><Icon name="check"/></span><div><h4>"Gateway deployed"</h4><p>"Runs on your Cloudflare account — no FlareArc runtime required. Store the key now; it cannot be retrieved later."</p></div><CopyBox text=Signal::derive(move||env.clone()) label="Copy one-time environment"/><details><summary>"OpenAPI document"</summary><CopyBox text=Signal::derive(move||openapi.clone())/></details></div>}}.unwrap_or_else(||view!{<><div class="inline-note"><Icon name="lock"/><p>"FlareArc will validate the latest schema, upload the Worker with its D1 binding and secret verifier, enable workers.dev, then read the binding back before reporting deployment."</p></div><div class="row"><button class="btn btn--secondary" disabled=move||busy.get() on:click=move |_|export()><Icon name="download"/>"Export Gateway Project"</button><button class="btn btn--primary" class:is-busy=move||busy.get() disabled=move||busy.get() on:click=move |_|deploy()>"Deploy Gateway"</button></div><p class="muted">"The project export contains no key, digest, OAuth token, session, or FlareArc runtime URL."</p></>}.into_any())}</div></Show></section>}
    */
}

fn is_sensitive_name(name: &str) -> bool {
    let value = name.to_ascii_lowercase();
    [
        "password",
        "passwd",
        "secret",
        "token",
        "hash",
        "email",
        "phone",
        "session",
        "credential",
        "private_key",
    ]
    .iter()
    .any(|word| value.contains(word))
}
