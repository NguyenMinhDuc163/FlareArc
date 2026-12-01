//! Cloudflare D1 control plane and safe SQL generation.

use super::guard::Guard;
use crate::d1::*;
use crate::logic::{d1 as sql, validate};
use crate::model::AppError;
use base64::{engine::general_purpose::STANDARD, Engine};
use secrecy::ExposeSecret;
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};
use sqlparser::{dialect::SQLiteDialect, parser::Parser};
use std::collections::{HashMap, HashSet};
use std::io::{Cursor, Write};
use std::sync::Mutex;
use std::time::Instant;

#[derive(Clone)]
struct ManagedD1Token {
    id: String,
    account: String,
    name: String,
    access: String,
    expires_on: String,
}

#[derive(Default)]
pub struct D1Session {
    tokens: Mutex<HashMap<String, ManagedD1Token>>,
}

fn db_id(value: &str) -> Result<String, AppError> {
    validate::cf_id("Database", value).map_err(AppError::Invalid)
}

fn d1_path(account: &str) -> String {
    format!("/accounts/{account}/d1/database")
}

fn database_from_value(value: Value) -> Result<Database, AppError> {
    let uuid = value
        .get("uuid")
        .or_else(|| value.get("id"))
        .and_then(Value::as_str)
        .ok_or_else(|| {
            AppError::Upstream("Cloudflare returned a database without an id.".into())
        })?;
    let name = value.get("name").and_then(Value::as_str).ok_or_else(|| {
        AppError::Upstream("Cloudflare returned a database without a name.".into())
    })?;
    Ok(Database {
        uuid: uuid.to_string(),
        name: name.to_string(),
        created_at: value
            .get("created_at")
            .and_then(Value::as_str)
            .map(str::to_string),
        version: value
            .get("version")
            .and_then(Value::as_str)
            .map(str::to_string),
        file_size: value.get("file_size").and_then(Value::as_u64),
        num_tables: value.get("num_tables").and_then(Value::as_u64),
        running_in_region: value
            .get("running_in_region")
            .and_then(Value::as_str)
            .map(str::to_string),
        primary_location_hint: value
            .get("primary_location_hint")
            .and_then(Value::as_str)
            .map(str::to_string),
        jurisdiction: value
            .get("jurisdiction")
            .and_then(Value::as_str)
            .map(str::to_string),
        read_replication: value.get("read_replication").cloned(),
    })
}

fn capability_from_error(error: &AppError) -> CapabilityState {
    match error {
        AppError::Forbidden(_) => CapabilityState::Denied,
        AppError::RateLimited(_) => CapabilityState::Unknown,
        AppError::NotFound(_) => CapabilityState::Unsupported,
        _ => CapabilityState::Unknown,
    }
}

pub async fn overview(g: &Guard) -> Result<DatabaseOverview, AppError> {
    let path = d1_path(&g.account);
    let values = g
        .app
        .cf
        .get_all(
            g.az(),
            &path,
            &[("order", "created_at".into()), ("direction", "desc".into())],
        )
        .await
        .map_err(|error| g.map(error))?;
    let mut databases = Vec::with_capacity(values.len());
    for value in values {
        databases.push(database_from_value(value)?);
    }
    Ok(DatabaseOverview {
        databases,
        capabilities: Capabilities {
            list_db: CapabilityState::Available,
            query_read: CapabilityState::Unknown,
            query_write: CapabilityState::Unknown,
            manage_db: CapabilityState::Unknown,
            export: CapabilityState::Unknown,
            import: CapabilityState::Unknown,
            restore: CapabilityState::Unknown,
            worker_read: CapabilityState::Unknown,
            worker_deploy: CapabilityState::Unknown,
            token_create: if g.authed.scopes_known
                && g.authed
                    .scopes
                    .iter()
                    .any(|scope| scope == "account_api_tokens:create")
            {
                CapabilityState::Available
            } else {
                CapabilityState::RequiresConsent
            },
            analytics: CapabilityState::Unknown,
            r2_backup: CapabilityState::Unknown,
        },
    })
}

pub async fn get_database(g: &Guard, database_id: &str) -> Result<Database, AppError> {
    let id = db_id(database_id)?;
    let value = g
        .app
        .cf
        .get_value(g.az(), &format!("{}/{id}", d1_path(&g.account)), &[])
        .await
        .map_err(|error| g.map(error))?;
    let database = database_from_value(value)?;
    if database.uuid != id {
        return Err(AppError::Forbidden(
            "Cloudflare returned a different database than the one requested.".into(),
        ));
    }
    Ok(database)
}

pub async fn create_database(g: &Guard, input: CreateDatabase) -> Result<Database, AppError> {
    let name = input.name.trim();
    if name.is_empty() || name.len() > 64 {
        return Err(AppError::Invalid(
            "Database name must contain 1 to 64 characters.".into(),
        ));
    }
    if !name
        .bytes()
        .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
    {
        return Err(AppError::Invalid(
            "Database name can use letters, numbers, hyphens and underscores.".into(),
        ));
    }
    let mut body = Map::new();
    body.insert("name".into(), Value::String(name.into()));
    if let Some(location) = input
        .primary_location_hint
        .filter(|value| !value.is_empty())
    {
        if !matches!(
            location.as_str(),
            "wnam" | "enam" | "weur" | "eeur" | "apac" | "oc"
        ) {
            return Err(AppError::Invalid("Unsupported D1 location hint.".into()));
        }
        body.insert("primary_location_hint".into(), Value::String(location));
    }
    if let Some(jurisdiction) = input.jurisdiction.filter(|value| !value.is_empty()) {
        if !matches!(jurisdiction.as_str(), "eu" | "fedramp") {
            return Err(AppError::Invalid("Unsupported D1 jurisdiction.".into()));
        }
        body.insert("jurisdiction".into(), Value::String(jurisdiction));
    }
    let value = g
        .app
        .cf
        .post(g.az(), &d1_path(&g.account), &Value::Object(body))
        .await
        .map_err(|error| g.map(error))?;
    database_from_value(value)
}

pub async fn delete_database(
    g: &Guard,
    database_id: &str,
    confirmation: &str,
) -> Result<(), AppError> {
    let database = get_database(g, database_id).await?;
    if confirmation != database.name && confirmation != database.uuid {
        return Err(AppError::Invalid(
            "Type the exact database name or UUID to delete it.".into(),
        ));
    }
    if let Ok(gateways) = list_gateways(g, Some(database.uuid.clone())).await {
        if gateways.iter().any(|gateway| !gateway.manifest.disabled) {
            return Err(AppError::Conflict(
                "Disable or delete the managed D1 Gateway before deleting this database. Other Worker bindings may still exist and cannot be discovered completely.".into(),
            ));
        }
    }
    g.app
        .cf
        .delete(
            g.az(),
            &format!("{}/{}", d1_path(&g.account), database.uuid),
        )
        .await
        .map_err(|error| g.map(error))?;
    Ok(())
}

pub async fn update_database(
    g: &Guard,
    input: DatabaseSettingsRequest,
) -> Result<Database, AppError> {
    let database = get_database(g, &input.database_id).await?;
    if !matches!(input.read_replication_mode.as_str(), "auto" | "disabled") {
        return Err(AppError::Invalid(
            "Read replication mode must be auto or disabled.".into(),
        ));
    }
    let value = g
        .app
        .cf
        .put(
            g.az(),
            &format!("{}/{}", d1_path(&g.account), database.uuid),
            &json!({"read_replication":{"mode":input.read_replication_mode}}),
        )
        .await
        .map_err(|error| g.map(error))?;
    database_from_value(value)
}

fn d1_query_path(g: &Guard, database_id: &str, raw: bool) -> Result<String, AppError> {
    let id = db_id(database_id)?;
    Ok(format!(
        "{}/{id}/{}",
        d1_path(&g.account),
        if raw { "raw" } else { "query" }
    ))
}

fn nested_results(value: Value) -> Result<Vec<Value>, AppError> {
    let values = match value {
        Value::Array(values) => values,
        Value::Object(_) => vec![value],
        _ => {
            return Err(AppError::Upstream(
                "Cloudflare returned an unexpected D1 query response.".into(),
            ))
        }
    };
    for value in &values {
        if value.get("success").and_then(Value::as_bool) == Some(false) {
            let message = value
                .get("error")
                .and_then(Value::as_str)
                .or_else(|| value.pointer("/meta/error").and_then(Value::as_str))
                .unwrap_or("D1 rejected the SQL statement.");
            return Err(AppError::Invalid(message.to_string()));
        }
    }
    Ok(values)
}

async fn query_values(
    g: &Guard,
    database_id: &str,
    statement: &str,
    params: Vec<String>,
    raw: bool,
) -> Result<Vec<Value>, AppError> {
    if statement.as_bytes().len() > MAX_SQL_BYTES {
        return Err(AppError::Invalid(
            "SQL exceeds D1's 100 KB statement limit.".into(),
        ));
    }
    if params.len() > MAX_PARAMS {
        return Err(AppError::Invalid(
            "D1 accepts at most 100 bound parameters.".into(),
        ));
    }
    let value = g
        .app
        .cf
        .post(
            g.az(),
            &d1_query_path(g, database_id, raw)?,
            &json!({"sql": statement, "params": params}),
        )
        .await
        .map_err(|error| g.map(error))?;
    nested_results(value)
}

fn value_u64(value: Option<&Value>) -> Option<u64> {
    value.and_then(|value| {
        value
            .as_u64()
            .or_else(|| value.as_i64().map(|n| n.max(0) as u64))
    })
}

fn parse_meta(value: &Value, wall_time_ms: u64) -> QueryMeta {
    let meta = value.get("meta").unwrap_or(&Value::Null);
    QueryMeta {
        duration_ms: meta.get("duration").and_then(Value::as_f64).or_else(|| {
            meta.pointer("/timings/sql_duration_ms")
                .and_then(Value::as_f64)
        }),
        wall_time_ms,
        rows_read: value_u64(meta.get("rows_read")),
        rows_written: value_u64(meta.get("rows_written")),
        changes: value_u64(meta.get("changes")),
        last_row_id: meta.get("last_row_id").cloned(),
        size_after: value_u64(meta.get("size_after")),
        served_by_region: meta
            .get("served_by_region")
            .or_else(|| meta.get("served_by_primary"))
            .and_then(Value::as_str)
            .map(str::to_string),
        served_by_colo: meta
            .get("served_by_colo")
            .and_then(Value::as_str)
            .map(str::to_string),
        changed_db: meta.get("changed_db").and_then(Value::as_bool),
    }
}

fn raw_grid(value: &Value, wall_time_ms: u64) -> Result<ResultGrid, AppError> {
    let result = value.get("results").unwrap_or(&Value::Null);
    let columns = result
        .get("columns")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .map(|item| item.as_str().unwrap_or("").to_string())
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let rows = result
        .get("rows")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_array)
                .cloned()
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let estimated = serde_json::to_vec(&rows)
        .map(|bytes| bytes.len())
        .unwrap_or(MAX_RESULT_BYTES + 1);
    if estimated > MAX_RESULT_BYTES {
        return Err(AppError::Upstream(
            "D1 result exceeded FlareArc's 8 MiB safety limit. Narrow the query and try again."
                .into(),
        ));
    }
    Ok(ResultGrid {
        columns,
        rows,
        meta: parse_meta(value, wall_time_ms),
        has_more: false,
        warning: None,
    })
}

fn row_map(columns: &[String], row: &[Value]) -> HashMap<String, Value> {
    columns.iter().cloned().zip(row.iter().cloned()).collect()
}

fn boolish(value: Option<&Value>) -> bool {
    value.and_then(Value::as_i64).unwrap_or(0) != 0
}

fn i64ish(value: Option<&Value>) -> i64 {
    value.and_then(Value::as_i64).unwrap_or(0)
}

fn stringish(value: Option<&Value>) -> String {
    value.and_then(Value::as_str).unwrap_or("").to_string()
}

async fn raw_one(g: &Guard, database_id: &str, statement: &str) -> Result<ResultGrid, AppError> {
    let started = Instant::now();
    let values = query_values(g, database_id, statement, vec![], true).await?;
    let elapsed = started.elapsed().as_millis().min(u64::MAX as u128) as u64;
    raw_grid(
        values
            .first()
            .ok_or_else(|| AppError::Upstream("D1 returned no query result.".into()))?,
        elapsed,
    )
}

pub async fn schema(g: &Guard, database_id: &str) -> Result<Schema, AppError> {
    get_database(g, database_id).await?;
    let objects = raw_one(
        g,
        database_id,
        "SELECT type, name, tbl_name, sql FROM sqlite_schema WHERE name NOT LIKE 'sqlite_%' AND name NOT GLOB '_cf_*' ORDER BY type, name",
    )
    .await?;
    let object_rows = objects
        .rows
        .iter()
        .map(|row| row_map(&objects.columns, row))
        .collect::<Vec<_>>();
    let table_names = object_rows
        .iter()
        .filter(|row| {
            matches!(
                row.get("type").and_then(Value::as_str),
                Some("table" | "view")
            )
        })
        .filter_map(|row| row.get("name").and_then(Value::as_str).map(str::to_string))
        .collect::<Vec<_>>();
    let known_tables = table_names.iter().cloned().collect::<HashSet<_>>();
    let mut tables = Vec::new();
    let mut indexes = Vec::new();
    let mut triggers = Vec::new();
    let mut relationships = Vec::new();

    for name in &table_names {
        let quoted = sql::quote_identifier(name).map_err(AppError::Invalid)?;
        let column_grid = raw_one(g, database_id, &format!("PRAGMA table_xinfo({quoted})")).await?;
        let mut columns = column_grid
            .rows
            .iter()
            .map(|row| {
                let row = row_map(&column_grid.columns, row);
                let declared_type = stringish(row.get("type"));
                let hidden = i64ish(row.get("hidden"));
                Column {
                    cid: i64ish(row.get("cid")),
                    name: stringish(row.get("name")),
                    affinity: sql::sqlite_affinity(&declared_type).into(),
                    declared_type,
                    not_null: boolish(row.get("notnull")),
                    default_sql: row
                        .get("dflt_value")
                        .and_then(Value::as_str)
                        .map(str::to_string),
                    pk_order: i64ish(row.get("pk")),
                    hidden,
                    generated: hidden == 2 || hidden == 3,
                }
            })
            .collect::<Vec<_>>();
        columns.sort_by_key(|column| column.cid);
        let mut identity = columns
            .iter()
            .filter(|column| column.pk_order > 0 && column.hidden == 0)
            .collect::<Vec<_>>();
        identity.sort_by_key(|column| column.pk_order);
        let identity = identity
            .into_iter()
            .map(|column| column.name.clone())
            .collect();

        let object = object_rows
            .iter()
            .find(|row| row.get("name").and_then(Value::as_str) == Some(name));
        let object_type = object
            .and_then(|row| row.get("type"))
            .and_then(Value::as_str)
            .unwrap_or("table")
            .to_string();
        let create_sql = object
            .and_then(|row| row.get("sql"))
            .and_then(Value::as_str)
            .map(str::to_string);
        let normalized = create_sql.as_deref().unwrap_or("").to_ascii_uppercase();
        let without_rowid = normalized.contains("WITHOUT ROWID");
        let strict = normalized.trim_end().ends_with("STRICT") || normalized.contains(", STRICT");
        let writable =
            object_type == "table" && !name.starts_with('_') && !name.starts_with("sqlite_");
        tables.push(Table {
            name: name.clone(),
            object_type,
            sql: create_sql,
            strict,
            without_rowid,
            writable,
            stable_identity: identity,
            columns,
        });

        let fk_grid = raw_one(
            g,
            database_id,
            &format!("PRAGMA foreign_key_list({quoted})"),
        )
        .await?;
        for row in &fk_grid.rows {
            let row = row_map(&fk_grid.columns, row);
            let referenced_table = stringish(row.get("table"));
            relationships.push(ForeignKey {
                id: i64ish(row.get("id")),
                sequence: i64ish(row.get("seq")),
                table: name.clone(),
                from: stringish(row.get("from")),
                to: stringish(row.get("to")),
                referenced_table: referenced_table.clone(),
                on_update: stringish(row.get("on_update")),
                on_delete: stringish(row.get("on_delete")),
                match_rule: stringish(row.get("match")),
                orphaned: !known_tables.contains(&referenced_table),
            });
        }

        let index_grid = raw_one(g, database_id, &format!("PRAGMA index_list({quoted})")).await?;
        for row in &index_grid.rows {
            let row = row_map(&index_grid.columns, row);
            let index_name = stringish(row.get("name"));
            let index_quoted = sql::quote_identifier(&index_name).map_err(AppError::Invalid)?;
            let xinfo = raw_one(
                g,
                database_id,
                &format!("PRAGMA index_xinfo({index_quoted})"),
            )
            .await?;
            let index_columns = xinfo
                .rows
                .iter()
                .map(|item| row_map(&xinfo.columns, item))
                .filter(|item| i64ish(item.get("key")) != 0)
                .map(|item| stringish(item.get("name")))
                .collect();
            let index_sql = object_rows
                .iter()
                .find(|item| item.get("name").and_then(Value::as_str) == Some(index_name.as_str()))
                .and_then(|item| item.get("sql"))
                .and_then(Value::as_str)
                .map(str::to_string);
            indexes.push(Index {
                name: index_name,
                table: name.clone(),
                unique: boolish(row.get("unique")),
                origin: row
                    .get("origin")
                    .and_then(Value::as_str)
                    .map(str::to_string),
                partial: boolish(row.get("partial")),
                columns: index_columns,
                sql: index_sql,
            });
        }
    }
    for object in &object_rows {
        if object.get("type").and_then(Value::as_str) == Some("trigger") {
            triggers.push(Trigger {
                name: stringish(object.get("name")),
                table: stringish(object.get("tbl_name")),
                sql: object
                    .get("sql")
                    .and_then(Value::as_str)
                    .map(str::to_string),
            });
        }
    }
    let canonical = serde_json::to_vec(&(&tables, &indexes, &triggers, &relationships))
        .map_err(|_| AppError::Internal("Could not fingerprint the D1 schema.".into()))?;
    let fingerprint = format!("{:x}", Sha256::digest(canonical));
    Ok(Schema {
        tables,
        indexes,
        triggers,
        relationships,
        fingerprint,
    })
}

fn table<'a>(schema: &'a Schema, name: &str) -> Result<&'a Table, AppError> {
    schema
        .tables
        .iter()
        .find(|table| table.name == name)
        .ok_or_else(|| AppError::NotFound("Table no longer exists. Refresh the schema.".into()))
}

pub async fn page_rows(g: &Guard, input: PageRows) -> Result<ResultGrid, AppError> {
    let schema = schema(g, &input.database_id).await?;
    let table = table(&schema, &input.table)?;
    let allowed = table
        .columns
        .iter()
        .map(|column| column.name.clone())
        .collect::<Vec<_>>();
    let projection = if input.columns.is_empty() {
        allowed.clone()
    } else {
        input.columns
    };
    let (statement, params) = sql::grid_select(
        &table.name,
        &projection,
        &input.filters,
        &input.sorts,
        input.page.max(1),
        if input.page_size == 0 {
            DEFAULT_PAGE_SIZE
        } else {
            input.page_size
        },
        &allowed,
        &table.stable_identity,
    )
    .map_err(AppError::Invalid)?;
    let started = Instant::now();
    let values = query_values(g, &input.database_id, &statement, params, true).await?;
    let mut grid = raw_grid(
        values
            .first()
            .ok_or_else(|| AppError::Upstream("D1 returned no rows result.".into()))?,
        started.elapsed().as_millis().min(u64::MAX as u128) as u64,
    )?;
    let limit = if input.page_size == 0 {
        DEFAULT_PAGE_SIZE
    } else {
        input.page_size
    }
    .clamp(1, MAX_PAGE_SIZE) as usize;
    grid.has_more = grid.rows.len() > limit;
    grid.rows.truncate(limit);
    if table.stable_identity.is_empty() {
        grid.warning = Some(
            "This object has no stable primary key. Editing and deleting rows is disabled.".into(),
        );
    }
    Ok(grid)
}

fn build_values(
    values: &[(String, CellInput)],
    allowed: &HashSet<String>,
    allow_default: bool,
) -> Result<(Vec<String>, Vec<String>, Vec<String>), AppError> {
    let mut columns = Vec::new();
    let mut expressions = Vec::new();
    let mut params = Vec::new();
    let mut seen = HashSet::new();
    for (column, value) in values {
        if !allowed.contains(column) || !seen.insert(column) {
            return Err(AppError::Invalid(format!(
                "Column {column} cannot be changed."
            )));
        }
        if matches!(value, CellInput::Default) && !allow_default {
            return Err(AppError::Invalid(
                "DEFAULT is only valid while inserting a row.".into(),
            ));
        }
        columns.push(sql::quote_identifier(column).map_err(AppError::Invalid)?);
        let (expression, param) =
            sql::cell_expression(value, params.len() + 1).map_err(AppError::Invalid)?;
        expressions.push(expression);
        if let Some(param) = param {
            params.push(param);
        }
    }
    Ok((columns, expressions, params))
}

fn identity_predicate(
    identity: &[(String, CellInput)],
    stable_identity: &[String],
    params: &mut Vec<String>,
) -> Result<String, AppError> {
    if stable_identity.is_empty() || identity.len() != stable_identity.len() {
        return Err(AppError::Invalid(
            "This table does not have a stable editable identity.".into(),
        ));
    }
    let supplied = identity
        .iter()
        .map(|(name, _)| name.as_str())
        .collect::<HashSet<_>>();
    if stable_identity
        .iter()
        .any(|name| !supplied.contains(name.as_str()))
    {
        return Err(AppError::Invalid(
            "Every primary-key value is required.".into(),
        ));
    }
    identity
        .iter()
        .map(|(column, value)| {
            if matches!(value, CellInput::Null | CellInput::Default) {
                return Err(AppError::Invalid(
                    "Primary-key values cannot be NULL or DEFAULT.".into(),
                ));
            }
            let (expression, param) =
                sql::cell_expression(value, params.len() + 1).map_err(AppError::Invalid)?;
            params.push(
                param.ok_or_else(|| AppError::Invalid("Identity could not be bound.".into()))?,
            );
            Ok(format!(
                "{} IS {expression}",
                sql::quote_identifier(column).map_err(AppError::Invalid)?
            ))
        })
        .collect::<Result<Vec<_>, AppError>>()
        .map(|items| items.join(" AND "))
}

async fn insert_values(
    g: &Guard,
    database_id: &str,
    table: &Table,
    values: &[(String, CellInput)],
) -> Result<MutationResult, AppError> {
    if !table.writable {
        return Err(AppError::Invalid("This schema object is read-only.".into()));
    }
    let allowed = table
        .columns
        .iter()
        .filter(|column| !column.generated && column.hidden == 0)
        .map(|column| column.name.clone())
        .collect::<HashSet<_>>();
    let statement;
    let params;
    if values.is_empty() {
        statement = format!(
            "INSERT INTO {} DEFAULT VALUES",
            sql::quote_identifier(&table.name).map_err(AppError::Invalid)?
        );
        params = vec![];
    } else {
        let (columns, expressions, bound) = build_values(values, &allowed, true)?;
        statement = format!(
            "INSERT INTO {} ({}) VALUES ({})",
            sql::quote_identifier(&table.name).map_err(AppError::Invalid)?,
            columns.join(", "),
            expressions.join(", ")
        );
        params = bound;
    }
    let response = query_values(g, database_id, &statement, params, false).await?;
    let meta = response
        .first()
        .and_then(|value| value.get("meta"))
        .unwrap_or(&Value::Null);
    let affected = value_u64(meta.get("changes")).unwrap_or(0);
    if affected == 0 {
        return Err(AppError::Conflict(
            "D1 did not insert a row. Refresh the table before retrying.".into(),
        ));
    }
    Ok(MutationResult {
        affected,
        row: None,
        columns: vec![],
        warning: (affected > 1).then(|| "Triggers or cascades changed additional rows.".into()),
    })
}

pub async fn insert_row(g: &Guard, input: RowMutation) -> Result<MutationResult, AppError> {
    let schema = schema(g, &input.database_id).await?;
    let table = table(&schema, &input.table)?;
    insert_values(g, &input.database_id, table, &input.values).await
}

pub async fn update_row(g: &Guard, input: RowMutation) -> Result<MutationResult, AppError> {
    let schema = schema(g, &input.database_id).await?;
    let table = table(&schema, &input.table)?;
    if !table.writable || table.stable_identity.is_empty() {
        return Err(AppError::Invalid(
            "This table is not safely editable.".into(),
        ));
    }
    let identity = table
        .stable_identity
        .iter()
        .cloned()
        .collect::<HashSet<_>>();
    let allowed = table
        .columns
        .iter()
        .filter(|column| {
            !column.generated && column.hidden == 0 && !identity.contains(&column.name)
        })
        .map(|column| column.name.clone())
        .collect::<HashSet<_>>();
    let (columns, expressions, mut params) = build_values(&input.values, &allowed, false)?;
    if columns.is_empty() {
        return Err(AppError::Invalid("No changed values were supplied.".into()));
    }
    let set = columns
        .into_iter()
        .zip(expressions)
        .map(|(column, value)| format!("{column} = {value}"))
        .collect::<Vec<_>>()
        .join(", ");
    let mut predicate = identity_predicate(&input.identity, &table.stable_identity, &mut params)?;
    for (column, value) in &input.original {
        if !allowed.contains(column) {
            continue;
        }
        let quoted = sql::quote_identifier(column).map_err(AppError::Invalid)?;
        if matches!(value, CellInput::Null) {
            predicate.push_str(&format!(" AND {quoted} IS NULL"));
        } else if !matches!(value, CellInput::Default) {
            let (expression, param) =
                sql::cell_expression(value, params.len() + 1).map_err(AppError::Invalid)?;
            params.push(
                param.ok_or_else(|| {
                    AppError::Invalid("Original value could not be bound.".into())
                })?,
            );
            predicate.push_str(&format!(" AND {quoted} IS {expression}"));
        }
    }
    let statement = format!(
        "UPDATE {} SET {set} WHERE {predicate}",
        sql::quote_identifier(&table.name).map_err(AppError::Invalid)?
    );
    let values = query_values(g, &input.database_id, &statement, params, false).await?;
    let affected = values
        .first()
        .and_then(|value| value.pointer("/meta/changes"))
        .and_then(Value::as_u64)
        .unwrap_or(0);
    if affected == 0 {
        return Err(AppError::Conflict(
            "The row changed or was deleted after it was loaded. Refresh before editing again."
                .into(),
        ));
    }
    if affected > 1 {
        return Err(AppError::Conflict("D1 changed more than the selected row. Refresh and inspect triggers before continuing.".into()));
    }
    Ok(MutationResult {
        affected,
        row: None,
        columns: vec![],
        warning: None,
    })
}

pub async fn delete_row(g: &Guard, input: RowMutation) -> Result<MutationResult, AppError> {
    let schema = schema(g, &input.database_id).await?;
    let table = table(&schema, &input.table)?;
    if !table.writable || table.stable_identity.is_empty() {
        return Err(AppError::Invalid(
            "This table is not safely editable.".into(),
        ));
    }
    let mut params = vec![];
    let predicate = identity_predicate(&input.identity, &table.stable_identity, &mut params)?;
    let statement = format!(
        "DELETE FROM {} WHERE {predicate}",
        sql::quote_identifier(&table.name).map_err(AppError::Invalid)?
    );
    let values = query_values(g, &input.database_id, &statement, params, false).await?;
    let affected = values
        .first()
        .and_then(|value| value.pointer("/meta/changes"))
        .and_then(Value::as_u64)
        .unwrap_or(0);
    if affected == 0 {
        return Err(AppError::Conflict(
            "The row was already changed or deleted.".into(),
        ));
    }
    if affected > 1 {
        return Err(AppError::Conflict(
            "D1 reported more than one direct change. Inspect triggers and refresh.".into(),
        ));
    }
    Ok(MutationResult {
        affected,
        row: None,
        columns: vec![],
        warning: None,
    })
}

pub async fn bulk_delete_rows(
    g: &Guard,
    input: BulkDeleteRequest,
) -> Result<MutationResult, AppError> {
    let schema = schema(g, &input.database_id).await?;
    let table = table(&schema, &input.table)?;
    if !table.writable || table.stable_identity.is_empty() {
        return Err(AppError::Invalid(
            "Bulk delete requires a writable table with a stable primary key.".into(),
        ));
    }
    if input.confirmation != table.name {
        return Err(AppError::Conflict(format!(
            "Type the exact table name {} to confirm bulk deletion.",
            table.name
        )));
    }
    let max_rows = (MAX_PARAMS / table.stable_identity.len()).min(50);
    if input.identities.is_empty() || input.identities.len() > max_rows {
        return Err(AppError::Invalid(format!(
            "Select between 1 and {max_rows} rows for one bulk delete."
        )));
    }
    let mut params = Vec::new();
    let predicates = input
        .identities
        .iter()
        .map(|identity| {
            identity_predicate(identity, &table.stable_identity, &mut params)
                .map(|predicate| format!("({predicate})"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let statement = format!(
        "DELETE FROM {} WHERE {}",
        sql::quote_identifier(&table.name).map_err(AppError::Invalid)?,
        predicates.join(" OR ")
    );
    let response = query_values(g, &input.database_id, &statement, params, false).await?;
    let affected = response
        .first()
        .and_then(|value| value.pointer("/meta/changes"))
        .and_then(Value::as_u64)
        .unwrap_or(0);
    Ok(MutationResult {
        affected,
        row: None,
        columns: vec![],
        warning: (affected as usize != input.identities.len()).then(|| {
            format!(
                "D1 reported {affected} changes for {} selected rows. Refresh and inspect triggers or concurrent edits.",
                input.identities.len()
            )
        }),
    })
}

fn statement_kind(statement: &str) -> String {
    statement
        .split_whitespace()
        .next()
        .unwrap_or("unknown")
        .trim_matches(|c: char| !c.is_ascii_alphabetic())
        .to_ascii_lowercase()
}

fn dangerous_kind(kind: &str) -> bool {
    matches!(
        kind,
        "insert"
            | "update"
            | "delete"
            | "replace"
            | "create"
            | "alter"
            | "drop"
            | "vacuum"
            | "reindex"
            | "attach"
            | "detach"
            | "pragma"
    )
}

pub async fn execute_sql(g: &Guard, request: SqlRequest) -> Result<SqlResult, AppError> {
    get_database(g, &request.database_id).await?;
    if request.sql.trim().is_empty() {
        return Err(AppError::Invalid("Write a SQL statement first.".into()));
    }
    if request.sql.as_bytes().len() > MAX_SQL_BYTES {
        return Err(AppError::Invalid(
            "SQL exceeds D1's 100 KB statement limit.".into(),
        ));
    }
    let expected_params =
        sql::positional_parameter_count(&request.sql).map_err(AppError::Invalid)?;
    if expected_params != request.params.len() {
        return Err(AppError::Invalid(format!("SQL declares {expected_params} positional parameter slot(s), but {} value(s) were provided.",request.params.len())));
    }
    let dialect = SQLiteDialect {};
    let parsed = Parser::parse_sql(&dialect, &request.sql)
        .map_err(|error| AppError::Invalid(format!("SQLite syntax: {error}")))?;
    if parsed.is_empty() {
        return Err(AppError::Invalid("No SQL statement was found.".into()));
    }
    let rendered = parsed.iter().map(ToString::to_string).collect::<Vec<_>>();
    let kinds = rendered
        .iter()
        .map(|statement| statement_kind(statement))
        .collect::<Vec<_>>();
    let destructive = kinds.iter().any(|kind| dangerous_kind(kind));
    if destructive && !request.confirmed_write {
        return Err(AppError::Conflict(
            "This SQL can change data or schema. Review it and confirm before running.".into(),
        ));
    }
    if request.explain && rendered.len() != 1 {
        return Err(AppError::Invalid(
            "EXPLAIN QUERY PLAN accepts one statement at a time.".into(),
        ));
    }
    let mut params = Vec::new();
    for value in &request.params {
        let (_, param) =
            sql::cell_expression(value, params.len() + 1).map_err(AppError::Invalid)?;
        params.push(param.ok_or_else(|| AppError::Invalid("SQL parameters cannot be NULL, DEFAULT or BLOB through the current D1 REST contract.".into()))?);
    }
    let mut results = Vec::new();
    for (index, statement) in rendered.iter().enumerate() {
        let sql = if request.explain {
            format!("EXPLAIN QUERY PLAN {statement}")
        } else {
            statement.clone()
        };
        let started = Instant::now();
        let values = query_values(
            g,
            &request.database_id,
            &sql,
            if index == 0 { params.clone() } else { vec![] },
            request.raw || request.explain,
        )
        .await?;
        let wall = started.elapsed().as_millis().min(u64::MAX as u128) as u64;
        for value in values {
            results.push(raw_grid(&value, wall)?);
        }
    }
    Ok(SqlResult {
        statements: results,
        statement_kinds: kinds.clone(),
        destructive,
        schema_changed: kinds
            .iter()
            .any(|kind| matches!(kind.as_str(), "create" | "alter" | "drop" | "reindex")),
    })
}

pub fn preview_schema(input: SchemaChange) -> Result<SchemaPreview, AppError> {
    if input.statements.is_empty() {
        return Err(AppError::Invalid("Add at least one schema change.".into()));
    }
    let sql = input.statements.join(";\n");
    let parsed = Parser::parse_sql(&SQLiteDialect {}, &sql)
        .map_err(|error| AppError::Invalid(format!("SQLite syntax: {error}")))?;
    let kinds = parsed
        .iter()
        .map(|statement| statement_kind(&statement.to_string()))
        .collect::<Vec<_>>();
    let unsupported = kinds
        .iter()
        .filter(|kind| !matches!(kind.as_str(), "create" | "alter" | "drop"))
        .map(|kind| format!("{kind} is not a schema operation"))
        .collect::<Vec<_>>();
    let destructive = kinds
        .iter()
        .any(|kind| matches!(kind.as_str(), "drop" | "alter"));
    Ok(SchemaPreview { sql: parsed.iter().map(ToString::to_string).collect::<Vec<_>>().join(";\n"), destructive, unsupported, warnings: destructive.then(|| "This operation can invalidate applications, Gateway policies, triggers or foreign keys.".into()).into_iter().collect() })
}

pub async fn apply_schema(g: &Guard, input: SchemaChange) -> Result<SqlResult, AppError> {
    let preview = preview_schema(input.clone())?;
    if !preview.unsupported.is_empty() {
        return Err(AppError::Invalid(preview.unsupported.join("; ")));
    }
    if preview.destructive && !input.confirmed {
        return Err(AppError::Conflict(
            "Confirm the destructive schema change after reviewing its SQL.".into(),
        ));
    }
    execute_sql(
        g,
        SqlRequest {
            database_id: input.database_id,
            sql: preview.sql,
            params: vec![],
            raw: true,
            explain: false,
            confirmed_write: true,
        },
    )
    .await
}

pub async fn start_export(g: &Guard, input: ExportRequest) -> Result<TransferJob, AppError> {
    get_database(g, &input.database_id).await?;
    if input.schema_only && input.data_only {
        return Err(AppError::Invalid(
            "Choose schema-only or data-only, not both.".into(),
        ));
    }
    let mut dump = Map::new();
    if !input.tables.is_empty() {
        dump.insert("tables".into(), json!(input.tables));
    }
    if input.schema_only {
        dump.insert("no_data".into(), Value::Bool(true));
    }
    if input.data_only {
        dump.insert("no_schema".into(), Value::Bool(true));
    }
    dump.insert("compatibility".into(), Value::String("d1".into()));
    let mut body = Map::new();
    body.insert("output_format".into(), Value::String("polling".into()));
    body.insert("dump_options".into(), Value::Object(dump));
    if let Some(bookmark) = input.current_bookmark {
        body.insert("current_bookmark".into(), Value::String(bookmark));
    }
    let value = g
        .app
        .cf
        .post(
            g.az(),
            &format!(
                "{}/{}/export",
                d1_path(&g.account),
                db_id(&input.database_id)?
            ),
            &Value::Object(body),
        )
        .await
        .map_err(|error| g.map(error))?;
    transfer_job("export", &input.database_id, value)
}

fn import_url(value: &str) -> Result<url::Url, AppError> {
    let parsed = url::Url::parse(value).map_err(|_| {
        AppError::Upstream("Cloudflare returned an invalid import upload URL.".into())
    })?;
    let host = parsed.host_str().unwrap_or_default().to_ascii_lowercase();
    if parsed.scheme() != "https"
        || !(host == "r2.cloudflarestorage.com" || host.ends_with(".r2.cloudflarestorage.com"))
        || !parsed.username().is_empty()
        || parsed.password().is_some()
    {
        return Err(AppError::Upstream(
            "Cloudflare returned an import upload URL outside the approved R2 host.".into(),
        ));
    }
    Ok(parsed)
}

pub async fn import_sql(g: &Guard, input: SqlImportRequest) -> Result<TransferJob, AppError> {
    let database = get_database(g, &input.database_id).await?;
    if !input.confirmed {
        return Err(AppError::Conflict(
            "Confirm that this SQL file can execute arbitrary schema and data changes.".into(),
        ));
    }
    let filename = input.filename.trim();
    if filename.is_empty()
        || filename.len() > 180
        || !filename.to_ascii_lowercase().ends_with(".sql")
    {
        return Err(AppError::Invalid(
            "Choose a .sql file with a valid filename.".into(),
        ));
    }
    let bytes = STANDARD
        .decode(input.content_base64.as_bytes())
        .map_err(|_| AppError::Invalid("The SQL upload was not valid base64.".into()))?;
    if bytes.is_empty() || bytes.len() > MAX_SQL_IMPORT_BYTES {
        return Err(AppError::Invalid(format!(
            "SQL import files must be between 1 byte and {} MiB. Use `wrangler d1 execute {} --remote --file …` for larger files.",
            MAX_SQL_IMPORT_BYTES / 1024 / 1024,
            database.name
        )));
    }
    let etag = format!("{:x}", md5::compute(&bytes));
    let path = format!("/{}/import", database.uuid);
    let path = format!("{}{}", d1_path(&g.account), path);
    let init = g
        .app
        .cf
        .post(g.az(), &path, &json!({"action":"init","etag":etag}))
        .await
        .map_err(|error| g.map(error))?;
    let provider_filename = init
        .get("filename")
        .and_then(Value::as_str)
        .ok_or_else(|| AppError::Upstream("Cloudflare did not return an import filename.".into()))?
        .to_string();
    if let Some(upload) = init.get("upload_url").and_then(Value::as_str) {
        let upload = import_url(upload)?;
        let response = g
            .app
            .http
            .put(upload)
            .header(reqwest::header::CONTENT_TYPE, "application/sql")
            .body(bytes)
            .send()
            .await
            .map_err(|error| {
                if error.is_timeout() {
                    AppError::Upstream(
                        "The signed SQL upload timed out. Reconcile the import before retrying."
                            .into(),
                    )
                } else {
                    AppError::Upstream(
                        "The SQL file could not be uploaded to Cloudflare R2.".into(),
                    )
                }
            })?;
        if !response.status().is_success() {
            return Err(AppError::Upstream(format!(
                "Cloudflare's signed upload returned HTTP {}.",
                response.status().as_u16()
            )));
        }
        let returned = response
            .headers()
            .get(reqwest::header::ETAG)
            .and_then(|value| value.to_str().ok())
            .map(|value| value.trim_matches('"').to_ascii_lowercase());
        if returned.as_deref() != Some(etag.as_str()) {
            return Err(AppError::Conflict(
                "Cloudflare's upload ETag did not match the SQL file MD5. Import was not started."
                    .into(),
            ));
        }
    }
    let ingest = g
        .app
        .cf
        .post(
            g.az(),
            &path,
            &json!({"action":"ingest","etag":etag,"filename":provider_filename}),
        )
        .await
        .map_err(|error| g.map(error))?;
    transfer_job("import", &database.uuid, ingest)
}

pub async fn poll_import(g: &Guard, input: ImportPollRequest) -> Result<TransferJob, AppError> {
    get_database(g, &input.database_id).await?;
    if input.current_bookmark.trim().is_empty() || input.current_bookmark.len() > 512 {
        return Err(AppError::Invalid(
            "A valid import bookmark is required.".into(),
        ));
    }
    let value = g
        .app
        .cf
        .post(
            g.az(),
            &format!(
                "{}/{}/import",
                d1_path(&g.account),
                db_id(&input.database_id)?
            ),
            &json!({"action":"poll","current_bookmark":input.current_bookmark}),
        )
        .await
        .map_err(|error| g.map(error))?;
    transfer_job("import", &input.database_id, value)
}

const MAX_CSV_IMPORT_BYTES: usize = 8 * 1024 * 1024;
const MAX_CSV_IMPORT_ROWS: usize = 5_000;

fn decode_csv(content_base64: &str) -> Result<Vec<u8>, AppError> {
    let bytes = STANDARD
        .decode(content_base64)
        .map_err(|_| AppError::Invalid("The CSV file is not valid base64.".into()))?;
    if bytes.is_empty() || bytes.len() > MAX_CSV_IMPORT_BYTES {
        return Err(AppError::Invalid(
            "CSV files must contain data and be no larger than 8 MiB.".into(),
        ));
    }
    std::str::from_utf8(&bytes)
        .map_err(|_| AppError::Invalid("CSV import requires valid UTF-8 text.".into()))?;
    Ok(bytes)
}

fn csv_reader(bytes: &[u8]) -> csv::Reader<Cursor<&[u8]>> {
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    csv::ReaderBuilder::new()
        .has_headers(true)
        .flexible(false)
        .trim(csv::Trim::None)
        .from_reader(Cursor::new(bytes))
}

pub async fn preview_csv_import(
    g: &Guard,
    input: CsvImportPreviewRequest,
) -> Result<CsvImportPreview, AppError> {
    if !input.filename.to_ascii_lowercase().ends_with(".csv") || input.filename.len() > 180 {
        return Err(AppError::Invalid(
            "Choose a .csv file with a valid filename.".into(),
        ));
    }
    let schema = schema(g, &input.database_id).await?;
    let table = table(&schema, &input.table)?;
    if !table.writable {
        return Err(AppError::Invalid(
            "CSV can only be imported into a base table.".into(),
        ));
    }
    let bytes = decode_csv(&input.content_base64)?;
    let mut reader = csv_reader(&bytes);
    let headers = reader
        .headers()
        .map_err(|error| AppError::Invalid(format!("CSV header could not be read: {error}")))?
        .iter()
        .map(str::to_string)
        .collect::<Vec<_>>();
    if headers.is_empty() || headers.iter().any(|value| value.is_empty()) {
        return Err(AppError::Invalid(
            "Every CSV column needs a non-empty header.".into(),
        ));
    }
    let mut seen = HashSet::new();
    if headers.iter().any(|value| !seen.insert(value.clone())) {
        return Err(AppError::Invalid("CSV headers must be unique.".into()));
    }
    let mut rows = Vec::new();
    let mut total_rows = 0usize;
    for record in reader.records() {
        let record = record.map_err(|error| {
            AppError::Invalid(format!("CSV row {} is malformed: {error}", total_rows + 2))
        })?;
        total_rows += 1;
        if total_rows > MAX_CSV_IMPORT_ROWS {
            return Err(AppError::Invalid(format!(
                "CSV import is limited to {MAX_CSV_IMPORT_ROWS} data rows per file."
            )));
        }
        if rows.len() < 10 {
            rows.push(record.iter().map(str::to_string).collect());
        }
    }
    let target_columns = table
        .columns
        .iter()
        .filter(|column| !column.generated && column.hidden == 0)
        .map(|column| CsvTargetColumn {
            name: column.name.clone(),
            affinity: column.affinity.clone(),
            required: column.not_null && column.default_sql.is_none() && column.pk_order == 0,
            has_default: column.default_sql.is_some() || column.pk_order > 0,
        })
        .collect::<Vec<_>>();
    let target_names = target_columns
        .iter()
        .map(|column| column.name.as_str())
        .collect::<HashSet<_>>();
    let unmatched = headers
        .iter()
        .filter(|header| !target_names.contains(header.as_str()))
        .count();
    let mut warnings = vec![
        "Empty CSV fields remain empty strings unless they match your explicit NULL marker or Default-if-empty mapping."
            .into(),
        "Rows are committed independently; this import does not claim a whole-file transaction."
            .into(),
    ];
    if unmatched > 0 {
        warnings.push(format!(
            "{unmatched} CSV column(s) do not exactly match a target column and must be mapped or skipped."
        ));
    }
    Ok(CsvImportPreview {
        headers,
        rows,
        target_columns,
        total_rows,
        warnings,
    })
}

fn csv_cell_input(
    value: &str,
    affinity: &str,
    null_marker: Option<&str>,
    default_when_empty: bool,
) -> Result<CellInput, String> {
    if null_marker.is_some_and(|marker| value == marker) {
        return Ok(CellInput::Null);
    }
    if value.is_empty() && default_when_empty {
        return Ok(CellInput::Default);
    }
    match affinity {
        "INTEGER" => value
            .parse::<i64>()
            .map(|number| CellInput::Integer(number.to_string()))
            .map_err(|_| "expected a signed 64-bit integer".into()),
        "REAL" => value
            .parse::<f64>()
            .ok()
            .filter(|number| number.is_finite())
            .map(|number| CellInput::Real(number.to_string()))
            .ok_or_else(|| "expected a finite real number".into()),
        "BLOB" => {
            Err("BLOB CSV import is not supported; use SQL import with verified hex data".into())
        }
        _ => Ok(CellInput::Text(value.to_string())),
    }
}

pub async fn import_csv(g: &Guard, input: CsvImportRequest) -> Result<CsvImportResult, AppError> {
    if !input.confirmed {
        return Err(AppError::Conflict(
            "Review the mapping, NULL marker and partial-import behavior before importing.".into(),
        ));
    }
    if !input.filename.to_ascii_lowercase().ends_with(".csv") || input.filename.len() > 180 {
        return Err(AppError::Invalid(
            "Choose a .csv file with a valid filename.".into(),
        ));
    }
    let schema = schema(g, &input.database_id).await?;
    let table = table(&schema, &input.table)?;
    if !table.writable {
        return Err(AppError::Invalid(
            "CSV can only be imported into a base table.".into(),
        ));
    }
    let bytes = decode_csv(&input.content_base64)?;
    let mut reader = csv_reader(&bytes);
    let headers = reader
        .headers()
        .map_err(|error| AppError::Invalid(format!("CSV header could not be read: {error}")))?
        .iter()
        .map(str::to_string)
        .collect::<Vec<_>>();
    let header_index = headers
        .iter()
        .enumerate()
        .map(|(index, name)| (name.as_str(), index))
        .collect::<HashMap<_, _>>();
    let columns = table
        .columns
        .iter()
        .filter(|column| !column.generated && column.hidden == 0)
        .map(|column| (column.name.as_str(), column))
        .collect::<HashMap<_, _>>();
    if input.mappings.is_empty() {
        return Err(AppError::Invalid(
            "Map at least one CSV column before importing.".into(),
        ));
    }
    let mut targets = HashSet::new();
    for mapping in &input.mappings {
        if !header_index.contains_key(mapping.source.as_str()) {
            return Err(AppError::Invalid(format!(
                "CSV column {} does not exist.",
                mapping.source
            )));
        }
        if !columns.contains_key(mapping.target.as_str())
            || !targets.insert(mapping.target.as_str())
        {
            return Err(AppError::Invalid(format!(
                "Target column {} is invalid or mapped more than once.",
                mapping.target
            )));
        }
        let column = columns[mapping.target.as_str()];
        if mapping.use_default_when_empty && column.default_sql.is_none() && column.pk_order == 0 {
            return Err(AppError::Invalid(format!(
                "Column {} has no declared default for Empty → DEFAULT.",
                mapping.target
            )));
        }
    }
    for column in columns.values() {
        if column.not_null
            && column.default_sql.is_none()
            && column.pk_order == 0
            && !targets.contains(column.name.as_str())
        {
            return Err(AppError::Invalid(format!(
                "Required target column {} must be mapped.",
                column.name
            )));
        }
    }
    let records = reader.records().collect::<Vec<_>>();
    if records.len() > MAX_CSV_IMPORT_ROWS {
        return Err(AppError::Invalid(format!(
            "CSV import is limited to {MAX_CSV_IMPORT_ROWS} data rows per file."
        )));
    }
    let mut result = CsvImportResult {
        total: records.len(),
        ..Default::default()
    };
    for (offset, record) in records.into_iter().enumerate() {
        let row_number = offset + 2;
        let record = match record {
            Ok(record) => record,
            Err(error) => {
                result.failed += 1;
                result.errors.push(CsvRowError {
                    row: row_number,
                    message: format!("Malformed CSV row: {error}"),
                });
                continue;
            }
        };
        let mut values = Vec::with_capacity(input.mappings.len());
        let mut row_error = None;
        for mapping in &input.mappings {
            let index = header_index[mapping.source.as_str()];
            let raw = record.get(index).unwrap_or_default();
            let column = columns[mapping.target.as_str()];
            match csv_cell_input(
                raw,
                &column.affinity,
                input.null_marker.as_deref(),
                mapping.use_default_when_empty,
            ) {
                Ok(value) => values.push((mapping.target.clone(), value)),
                Err(message) => {
                    row_error = Some(format!("{}: {message}", mapping.target));
                    break;
                }
            }
        }
        if let Some(message) = row_error {
            result.failed += 1;
            if result.errors.len() < 100 {
                result.errors.push(CsvRowError {
                    row: row_number,
                    message,
                });
            }
            continue;
        }
        match insert_values(g, &input.database_id, table, &values).await {
            Ok(_) => result.inserted += 1,
            Err(AppError::Invalid(message) | AppError::Conflict(message)) => {
                result.failed += 1;
                if result.errors.len() < 100 {
                    result.errors.push(CsvRowError {
                        row: row_number,
                        message,
                    });
                }
            }
            Err(error) => {
                result.outcome_unknown = true;
                result.skipped = result.total.saturating_sub(offset + 1);
                result.errors.push(CsvRowError {
                    row: row_number,
                    message: match error {
                        AppError::RateLimited(message) => {
                            format!("Rate limited; reconcile this row before retrying. {message}")
                        }
                        _ => {
                            "Write outcome unknown; refresh and reconcile this row before retrying."
                                .into()
                        }
                    },
                });
                break;
            }
        }
    }
    Ok(result)
}

pub async fn backup_to_drive(
    g: &Guard,
    input: DriveBackupRequest,
) -> Result<DriveBackupResult, AppError> {
    let database = get_database(g, &input.database_id).await?;
    if !input.confirmed {
        return Err(AppError::Conflict(
            "Confirm the export downtime, data movement and separate R2 cost before backing up."
                .into(),
        ));
    }
    match database
        .jurisdiction
        .as_deref()
        .map(str::to_ascii_lowercase)
        .as_deref()
    {
        Some("eu") if input.bucket.jurisdiction != crate::drive::Jurisdiction::Eu => {
            return Err(AppError::Conflict("An EU-jurisdiction D1 database requires an EU-jurisdiction R2 bucket for direct backup.".into()));
        }
        Some("fedramp") if input.bucket.jurisdiction != crate::drive::Jurisdiction::Fedramp => {
            return Err(AppError::Conflict(
                "A FedRAMP D1 database requires a FedRAMP R2 bucket for direct backup.".into(),
            ));
        }
        _ => {}
    }
    let url = import_url(&input.signed_url)?;
    let response = g.app.http.get(url).send().await.map_err(|error| {
        if error.is_timeout() {
            AppError::Upstream(
                "The D1 signed export download timed out; no R2 object was reported as saved."
                    .into(),
            )
        } else {
            AppError::Upstream("Could not stream the D1 export from Cloudflare.".into())
        }
    })?;
    if !response.status().is_success() {
        return Err(AppError::Upstream(format!(
            "The D1 export download returned HTTP {}; the signed URL may have expired.",
            response.status().as_u16()
        )));
    }
    let safe_name: String = database
        .name
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() || character == '-' {
                character
            } else {
                '-'
            }
        })
        .take(48)
        .collect();
    let short_id = database
        .uuid
        .chars()
        .filter(|character| character.is_ascii_hexdigit())
        .take(8)
        .collect::<String>();
    let timestamp = time::OffsetDateTime::now_utc()
        .format(
            &time::format_description::parse("[year][month][day]T[hour][minute][second]Z")
                .map_err(|_| AppError::Internal("Could not prepare backup timestamp.".into()))?,
        )
        .map_err(|_| AppError::Internal("Could not format backup timestamp.".into()))?;
    let key = format!(
        "Database Backups/{safe_name}-{short_id}/{timestamp}-{}.sql",
        crate::server::vault::random_token(6)
    );
    let mut metadata = HashMap::new();
    metadata.insert("flarearc-d1-database-id".into(), database.uuid.clone());
    metadata.insert("flarearc-exported-at".into(), timestamp);
    let object =
        crate::server::drive::put_provider_stream(g, &input.bucket, &key, response, metadata)
            .await?;
    Ok(DriveBackupResult {
        bucket: input.bucket,
        key: object.entry.key,
        size: object.entry.size.unwrap_or_default(),
        bookmark: None,
        message: "Private SQL backup saved to R2 after size verification. Restore remains an explicit SQL import action.".into(),
    })
}

fn csv_cell(value: &Value) -> String {
    let mut text = match value {
        Value::Null => String::new(),
        Value::String(value) => value.clone(),
        other => other.to_string(),
    };
    if text.starts_with(['=', '+', '-', '@']) {
        text.insert(0, '\'');
    }
    format!("\"{}\"", text.replace('"', "\"\""))
}

pub fn export_grid(
    grid: ResultGrid,
    filename: String,
    format: String,
) -> Result<ExportedData, AppError> {
    if grid.rows.len() > MAX_PAGE_SIZE as usize || grid.columns.len() > 100 {
        return Err(AppError::Invalid(
            "Export the current bounded result page only.".into(),
        ));
    }
    let stem: String = filename
        .chars()
        .filter(|character| character.is_ascii_alphanumeric() || matches!(character, '-' | '_'))
        .take(80)
        .collect();
    let stem = if stem.is_empty() { "d1-result" } else { &stem };
    let (content, extension, mime) = match format.as_str() {
        "csv" => {
            let mut lines = vec![grid
                .columns
                .iter()
                .map(|value| csv_cell(&Value::String(value.clone())))
                .collect::<Vec<_>>()
                .join(",")];
            lines.extend(
                grid.rows
                    .iter()
                    .map(|row| row.iter().map(csv_cell).collect::<Vec<_>>().join(",")),
            );
            (lines.join("\r\n"), "csv", "text/csv;charset=utf-8")
        }
        "json" => (
            serde_json::to_string_pretty(&json!({"columns":grid.columns,"rows":grid.rows}))
                .map_err(|_| AppError::Internal("Could not serialize the query result.".into()))?,
            "json",
            "application/json",
        ),
        _ => return Err(AppError::Invalid("Choose CSV or JSON export.".into())),
    };
    if content.len() > MAX_RESULT_BYTES {
        return Err(AppError::Invalid(
            "The current result exceeds the 8 MiB export limit.".into(),
        ));
    }
    Ok(ExportedData {
        filename: format!("{stem}.{extension}"),
        content_base64: STANDARD.encode(content.as_bytes()),
        mime: mime.into(),
        rows: grid.rows.len(),
        truncated: grid.has_more,
        scope: "Current result page; not a transactionally consistent full-table snapshot.".into(),
    })
}

fn transfer_job(kind: &str, database_id: &str, value: Value) -> Result<TransferJob, AppError> {
    let status = value
        .get("status")
        .and_then(Value::as_str)
        .unwrap_or("running")
        .to_string();
    let bookmark = value
        .get("at_bookmark")
        .and_then(Value::as_str)
        .map(str::to_string);
    let id_source = format!(
        "{kind}:{database_id}:{}",
        bookmark.as_deref().unwrap_or("initial")
    );
    let id = format!("{:x}", Sha256::digest(id_source.as_bytes()));
    Ok(TransferJob {
        id,
        kind: kind.into(),
        stage: if status == "complete" {
            "complete"
        } else {
            "provider"
        }
        .into(),
        status,
        messages: value
            .get("messages")
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .filter_map(Value::as_str)
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default(),
        filename: value
            .pointer("/result/filename")
            .and_then(Value::as_str)
            .map(str::to_string)
            .or_else(|| {
                value
                    .get("filename")
                    .and_then(Value::as_str)
                    .map(str::to_string)
            }),
        download_url: value
            .pointer("/result/signed_url")
            .and_then(Value::as_str)
            .map(str::to_string),
        bookmark,
        final_bookmark: value
            .pointer("/result/final_bookmark")
            .and_then(Value::as_str)
            .map(str::to_string),
        error: value
            .get("error")
            .and_then(Value::as_str)
            .map(str::to_string),
    })
}

pub async fn bookmark(
    g: &Guard,
    database_id: &str,
    timestamp: Option<String>,
) -> Result<Bookmark, AppError> {
    get_database(g, database_id).await?;
    if let Some(value) = timestamp.as_deref() {
        let parsed =
            time::OffsetDateTime::parse(value, &time::format_description::well_known::Rfc3339)
                .map_err(|_| {
                    AppError::Invalid(
                        "Time Travel timestamp must be RFC 3339, for example 2026-11-30T12:00:00Z."
                            .into(),
                    )
                })?;
        if parsed.offset() != time::UtcOffset::UTC {
            return Err(AppError::Invalid(
                "Time Travel timestamp must use UTC (Z), not a local offset.".into(),
            ));
        }
    }
    let query = timestamp
        .clone()
        .map(|value| vec![("timestamp", value)])
        .unwrap_or_default();
    let value = g
        .app
        .cf
        .get_value(
            g.az(),
            &format!(
                "{}/{}/time_travel/bookmark",
                d1_path(&g.account),
                db_id(database_id)?
            ),
            &query,
        )
        .await
        .map_err(|error| g.map(error))?;
    Ok(Bookmark {
        bookmark: value
            .get("bookmark")
            .and_then(Value::as_str)
            .ok_or_else(|| {
                AppError::Upstream("Cloudflare did not return a Time Travel bookmark.".into())
            })?
            .into(),
        timestamp,
    })
}

pub async fn restore(
    g: &Guard,
    database_id: &str,
    bookmark: String,
    confirm: String,
) -> Result<RestoreResult, AppError> {
    let database = get_database(g, database_id).await?;
    if confirm != database.name {
        return Err(AppError::Invalid(
            "Type the exact database name to restore it.".into(),
        ));
    }
    if bookmark.trim().is_empty() || bookmark.len() > 512 {
        return Err(AppError::Invalid(
            "A valid Time Travel bookmark is required.".into(),
        ));
    }
    let value = g
        .app
        .cf
        .post(
            g.az(),
            &format!(
                "{}/{}/time_travel/restore",
                d1_path(&g.account),
                database.uuid
            ),
            &json!({"bookmark": bookmark}),
        )
        .await
        .map_err(|error| g.map(error))?;
    serde_json::from_value(value).map_err(|_| {
        AppError::Upstream("Cloudflare returned an unexpected restore response.".into())
    })
}

pub async fn connect_guide(g: &Guard, database_id: &str) -> Result<ConnectGuide, AppError> {
    let database = get_database(g, database_id).await?;
    let account = &g.account;
    let id = &database.uuid;
    let endpoint =
        format!("https://api.cloudflare.com/client/v4/accounts/{account}/d1/database/{id}/query");
    Ok(ConnectGuide {
        account_id: account.clone(), database_id: id.clone(), database_name: database.name.clone(), rest_endpoint: endpoint.clone(),
        rest_env: format!("CLOUDFLARE_ACCOUNT_ID={account}\nCLOUDFLARE_DATABASE_ID={id}\nCLOUDFLARE_API_TOKEN=<SERVER_SIDE_SECRET>"),
        rest_curl: format!("curl --fail-with-body -X POST \\\n  \"{endpoint}\" \\\n  -H \"Authorization: Bearer $CLOUDFLARE_API_TOKEN\" \\\n  -H 'Content-Type: application/json' \\\n  --data '{{\"sql\":\"SELECT 1 AS ok\",\"params\":[]}}'"),
        worker_toml: format!("[[d1_databases]]\nbinding = \"DB\"\ndatabase_name = {:?}\ndatabase_id = {:?}", database.name, id),
        worker_jsonc: format!("{{\n  \"d1_databases\": [{{\n    \"binding\": \"DB\",\n    \"database_name\": {},\n    \"database_id\": {}\n  }}]\n}}", serde_json::to_string(&database.name).unwrap_or_default(), serde_json::to_string(id).unwrap_or_default()),
        worker_typescript: "interface Env { DB: D1Database }\nexport default {\n  async fetch(_request: Request, env: Env): Promise<Response> {\n    const row = await env.DB.prepare('SELECT 1 AS ok').first();\n    return Response.json(row);\n  }\n};".into(),
        drizzle_runtime: "import { drizzle } from 'drizzle-orm/d1';\nconst db = drizzle(env.DB);".into(),
        drizzle_kit: format!("import {{ defineConfig }} from 'drizzle-kit';\nexport default defineConfig({{\n  schema: './src/schema.ts',\n  out: './migrations',\n  dialect: 'sqlite',\n  driver: 'd1-http',\n  dbCredentials: {{ accountId: process.env.CLOUDFLARE_ACCOUNT_ID!, databaseId: {:?}, token: process.env.CLOUDFLARE_D1_TOKEN! }}\n}});", id),
        prisma: "import { PrismaClient } from './generated/prisma/client';\nimport { PrismaD1 } from '@prisma/adapter-d1';\nconst prisma = new PrismaClient({ adapter: new PrismaD1(env.DB) });\nconst result = await prisma.$queryRaw`SELECT 1 AS ok`;".into(),
        tableplus: vec![("Driver".into(), "Cloudflare D1".into()), ("Account ID".into(), account.clone()), ("Database ID".into(), id.clone()), ("API Token".into(), "Create a least-privilege Cloudflare token".into())],
        wrangler: format!("npx wrangler d1 list\nnpx wrangler d1 execute {:?} --remote --command \"SELECT 1 AS ok\"", database.name),
        warnings: vec!["D1 has no TCP host, port, username or DATABASE_URL. REST credentials belong only in a trusted backend.".into(), "Native bindings run inside Cloudflare Workers. External production backends should use a scoped Gateway HTTP API.".into()],
    })
}

pub async fn create_d1_token(g: &Guard, input: D1TokenRequest) -> Result<D1TokenSecret, AppError> {
    let database = get_database(g, &input.database_id).await?;
    if !input.confirmed {
        return Err(AppError::Conflict(
            "Confirm that this account-owned token continues working independently after logout."
                .into(),
        ));
    }
    if !matches!(input.access.as_str(), "read" | "write")
        || !(1..=365).contains(&input.expires_days)
    {
        return Err(AppError::Invalid(
            "Choose read or write access and an expiry from 1 to 365 days.".into(),
        ));
    }
    let expected = if input.access == "write" {
        ["D1 Write", "D1 Edit"]
    } else {
        ["D1 Read", "D1 Read"]
    };
    let groups = g
        .app
        .cf
        .get_all(
            g.az(),
            &format!("/accounts/{}/tokens/permission_groups", g.account),
            &[],
        )
        .await
        .map_err(|error| g.map(error))?;
    let group = groups.iter().find(|value| {
        let name = value.get("name").and_then(Value::as_str).unwrap_or_default();
        let selectable = value.get("is_selectable").and_then(Value::as_bool).unwrap_or(true);
        let account_scope = value.get("scopes").and_then(Value::as_array).is_some_and(|scopes|scopes.iter().any(|scope|scope.as_str()==Some("com.cloudflare.api.account")));
        selectable && account_scope && expected.contains(&name)
    }).and_then(|value|value.get("id")).and_then(Value::as_str).ok_or_else(||AppError::Forbidden(format!("Cloudflare did not offer a selectable {} permission group for this account membership.",expected[0])))?;
    let expires_on = (time::OffsetDateTime::now_utc()
        + time::Duration::days(input.expires_days as i64))
    .replace_nanosecond(0)
    .map_err(|_| AppError::Internal("Could not normalize token expiry.".into()))?
    .format(&time::format_description::well_known::Rfc3339)
    .map_err(|_| AppError::Internal("Could not format token expiry.".into()))?;
    let name = format!(
        "flarearc-d1-{}-{}-{}",
        input.access,
        database
            .name
            .chars()
            .filter(|character| character.is_ascii_alphanumeric() || *character == '-')
            .take(36)
            .collect::<String>(),
        crate::server::vault::random_token(4)
    );
    let value = g.app.cf.post(g.az(),&format!("/accounts/{}/tokens",g.account),&json!({
        "name":name,"expires_on":expires_on,
        "policies":[{"effect":"allow","resources":{format!("com.cloudflare.api.account.{}",g.account):"*"},"permission_groups":[{"id":group}]}]
    })).await.map_err(|error|g.map(error))?;
    let id = value
        .get("id")
        .and_then(Value::as_str)
        .ok_or_else(|| {
            AppError::Upstream("Cloudflare created the token without returning its id.".into())
        })?
        .to_string();
    let raw=value.get("value").and_then(Value::as_str).ok_or_else(||AppError::Upstream("Cloudflare did not return the one-time token value. Revoke it in Dashboard before retrying.".into()))?.to_string();
    let managed = ManagedD1Token {
        id: id.clone(),
        account: g.account.clone(),
        name: name.clone(),
        access: input.access.clone(),
        expires_on: expires_on.clone(),
    };
    g.authed
        .entry
        .d1
        .tokens
        .lock()
        .map_err(|_| AppError::Internal("D1 token registry is unavailable.".into()))?
        .insert(id.clone(), managed);
    Ok(D1TokenSecret {
        id,
        name,
        value: raw.clone(),
        expires_on,
        account_scoped: true,
        env: format!(
            "CLOUDFLARE_ACCOUNT_ID={}\nCLOUDFLARE_DATABASE_ID={}\nCLOUDFLARE_API_TOKEN={raw}",
            g.account, database.uuid
        ),
    })
}

pub fn managed_d1_tokens(g: &Guard) -> Result<Vec<D1TokenSummary>, AppError> {
    Ok(g.authed
        .entry
        .d1
        .tokens
        .lock()
        .map_err(|_| AppError::Internal("D1 token registry is unavailable.".into()))?
        .values()
        .filter(|value| value.account == g.account)
        .map(|value| D1TokenSummary {
            id: value.id.clone(),
            name: value.name.clone(),
            access: value.access.clone(),
            expires_on: value.expires_on.clone(),
        })
        .collect())
}

pub async fn revoke_d1_token(g: &Guard, id: &str) -> Result<(), AppError> {
    let token = g
        .authed
        .entry
        .d1
        .tokens
        .lock()
        .map_err(|_| AppError::Internal("D1 token registry is unavailable.".into()))?
        .get(id)
        .cloned()
        .filter(|value| value.account == g.account)
        .ok_or_else(|| {
            AppError::Forbidden(
                "FlareArc can revoke only a D1 token created in this session.".into(),
            )
        })?;
    g.app
        .cf
        .delete(
            g.az(),
            &format!("/accounts/{}/tokens/{}", g.account, token.id),
        )
        .await
        .map_err(|error| g.map(error))?;
    g.authed
        .entry
        .d1
        .tokens
        .lock()
        .map_err(|_| AppError::Internal("D1 token registry is unavailable.".into()))?
        .remove(id);
    Ok(())
}

const GATEWAY_TEMPLATE: &str = include_str!("../../worker/d1-gateway.js");
const GATEWAY_TEMPLATE_VERSION: &str = "1.0.0";
const GATEWAY_COMPATIBILITY_DATE: &str = "2026-11-30";

fn script_name(value: &str) -> Result<String, AppError> {
    let value = value.trim().to_ascii_lowercase();
    if !value.starts_with("flarearc-d1-")
        || value.len() > 63
        || !value
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
        || value.ends_with('-')
    {
        return Err(AppError::Invalid("Gateway script name must start with flarearc-d1- and use lowercase letters, numbers or hyphens.".into()));
    }
    Ok(value)
}

fn sensitive_column(name: &str) -> bool {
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

fn validate_gateway_manifest(
    account: &str,
    database_id: &str,
    manifest: &GatewayManifest,
    schema: &Schema,
) -> Result<Vec<String>, AppError> {
    if manifest.format_version != 1 || manifest.template_version != GATEWAY_TEMPLATE_VERSION {
        return Err(AppError::Invalid(
            "Unsupported Gateway manifest version.".into(),
        ));
    }
    if manifest.account_id != account || manifest.database_id != database_id {
        return Err(AppError::Forbidden(
            "Gateway target does not match the selected account and database.".into(),
        ));
    }
    if manifest.gateway_id.is_empty() || manifest.gateway_id.len() > 128 || manifest.revision == 0 {
        return Err(AppError::Invalid(
            "Gateway identity or revision is invalid.".into(),
        ));
    }
    if manifest.tables.is_empty() && manifest.queries.is_empty() {
        return Err(AppError::Invalid(
            "Select at least one table or publish one read query.".into(),
        ));
    }
    if manifest.limits.default_page_size == 0
        || manifest.limits.default_page_size > manifest.limits.max_page_size
        || manifest.limits.max_page_size > 200
        || manifest.limits.max_body_bytes > 2 * 1024 * 1024
        || manifest.limits.max_result_bytes > 8 * 1024 * 1024
        || manifest.limits.max_filters > 16
    {
        return Err(AppError::Invalid(
            "Gateway limits exceed the supported safety policy.".into(),
        ));
    }
    let mut aliases = HashSet::new();
    let mut warnings = Vec::new();
    for policy in &manifest.tables {
        let alias = sql::slug(&policy.alias).map_err(AppError::Invalid)?;
        if !aliases.insert(alias) {
            return Err(AppError::Invalid("Gateway aliases must be unique.".into()));
        }
        let table = table(schema, &policy.actual_table)?;
        if table.object_type != "table"
            || !table.writable
                && policy
                    .operations
                    .iter()
                    .any(|operation| operation != "read")
        {
            return Err(AppError::Invalid(format!(
                "{} cannot expose generated writes.",
                table.name
            )));
        }
        let columns = table
            .columns
            .iter()
            .map(|column| column.name.as_str())
            .collect::<HashSet<_>>();
        for name in policy
            .identity_columns
            .iter()
            .chain(&policy.read_columns)
            .chain(&policy.insert_columns)
            .chain(&policy.update_columns)
            .chain(&policy.filters)
            .chain(&policy.sorts)
        {
            if !columns.contains(name.as_str()) {
                return Err(AppError::Conflict(format!(
                    "Column {name} no longer exists in {}.",
                    table.name
                )));
            }
        }
        if policy.read_columns.is_empty()
            && policy
                .operations
                .iter()
                .any(|operation| operation == "read")
        {
            return Err(AppError::Invalid(format!(
                "Choose readable columns for {}.",
                table.name
            )));
        }
        if policy
            .operations
            .iter()
            .any(|operation| !matches!(operation.as_str(), "read" | "insert" | "update" | "delete"))
        {
            return Err(AppError::Invalid(
                "Gateway operation is not supported.".into(),
            ));
        }
        let writes = policy
            .operations
            .iter()
            .any(|operation| operation != "read");
        if writes
            && (table.stable_identity.is_empty()
                || policy.identity_columns != table.stable_identity)
        {
            return Err(AppError::Invalid(format!(
                "{} needs its exact stable primary key for Gateway writes.",
                table.name
            )));
        }
        if writes
            && (!schema
                .triggers
                .iter()
                .filter(|trigger| trigger.table == table.name)
                .collect::<Vec<_>>()
                .is_empty()
                || schema.relationships.iter().any(|relation| {
                    relation.table == table.name
                        && relation.on_delete.to_ascii_uppercase() == "CASCADE"
                }))
            && !policy.side_effects_reviewed
        {
            return Err(AppError::Conflict(format!(
                "Review triggers and foreign-key side effects on {} before enabling writes.",
                table.name
            )));
        }
        let generated = table
            .columns
            .iter()
            .filter(|column| column.generated || column.hidden != 0)
            .map(|column| column.name.as_str())
            .collect::<HashSet<_>>();
        if policy
            .insert_columns
            .iter()
            .chain(&policy.update_columns)
            .any(|name| generated.contains(name.as_str()))
        {
            return Err(AppError::Invalid(
                "Generated or hidden columns cannot be writable.".into(),
            ));
        }
        if policy
            .update_columns
            .iter()
            .any(|name| table.stable_identity.contains(name))
        {
            return Err(AppError::Invalid(
                "Gateway v1 does not allow primary-key edits.".into(),
            ));
        }
        if policy
            .read_columns
            .iter()
            .any(|name| sensitive_column(name))
        {
            warnings.push(format!(
                "{} exposes a column with a sensitive name; verify the allowlist.",
                table.name
            ));
        }
        if policy.schema_fingerprint != schema.fingerprint {
            return Err(AppError::Conflict(format!("The schema changed after the policy for {} was drafted. Reload it before deploying.", table.name)));
        }
    }
    for query in &manifest.queries {
        let alias = sql::slug(&query.alias).map_err(AppError::Invalid)?;
        if !aliases.insert(alias) {
            return Err(AppError::Invalid("Gateway aliases must be unique.".into()));
        }
        validate_published_query(query, schema)?;
    }
    Ok(warnings)
}

fn validate_published_query(query: &PublishedQuery, schema: &Schema) -> Result<(), AppError> {
    if !query.enabled {
        return Ok(());
    }
    if query.limit == 0
        || query.limit > 200
        || query.output_columns.is_empty()
        || query.dependencies.is_empty()
    {
        return Err(AppError::Invalid(
            "Published query needs dependencies, output columns and a limit from 1 to 200.".into(),
        ));
    }
    let parsed = Parser::parse_sql(&SQLiteDialect {}, &query.statement)
        .map_err(|error| AppError::Invalid(format!("Published query SQLite syntax: {error}")))?;
    if parsed.len() != 1 || statement_kind(&parsed[0].to_string()) != "select" {
        return Err(AppError::Invalid(
            "Query to API v1 accepts one SELECT statement only.".into(),
        ));
    }
    let canonical = parsed[0].to_string().to_ascii_uppercase();
    for forbidden in [
        " PRAGMA ",
        " ATTACH ",
        " DETACH ",
        " INSERT ",
        " UPDATE ",
        " DELETE ",
        " RETURNING ",
        " WITH ",
        " UNION ",
        " INTERSECT ",
        " EXCEPT ",
    ] {
        if format!(" {canonical} ").contains(forbidden) {
            return Err(AppError::Invalid(format!(
                "Published query uses unsupported {forbidden}syntax."
            )));
        }
    }
    if canonical.contains("SELECT *") || canonical.contains(".*") {
        return Err(AppError::Invalid(
            "Published queries require an explicit output projection.".into(),
        ));
    }
    let known = schema
        .tables
        .iter()
        .map(|table| table.name.as_str())
        .collect::<HashSet<_>>();
    if query
        .dependencies
        .iter()
        .any(|name| !known.contains(name.as_str()))
    {
        return Err(AppError::Conflict(
            "A published query dependency no longer exists.".into(),
        ));
    }
    let mut positions = query
        .parameters
        .iter()
        .map(|parameter| parameter.position)
        .collect::<Vec<_>>();
    positions.sort_unstable();
    positions.dedup();
    if positions
        .iter()
        .enumerate()
        .any(|(index, position)| *position != index as u32 + 1)
    {
        return Err(AppError::Invalid(
            "Published query parameters must use consecutive ?1, ?2 positions.".into(),
        ));
    }
    for parameter in &query.parameters {
        if !matches!(
            parameter.value_type.as_str(),
            "text" | "integer" | "real" | "boolean" | "null"
        ) || !query
            .statement
            .contains(&format!("?{}", parameter.position))
        {
            return Err(AppError::Invalid(format!(
                "Parameter {} has an unsupported type or placeholder.",
                parameter.name
            )));
        }
    }
    Ok(())
}

fn openapi(manifest: &GatewayManifest, endpoint: Option<&str>) -> Result<String, AppError> {
    let mut paths = Map::new();
    paths.insert("/v1/health".into(), json!({"get":{"summary":"Check D1 binding and Gateway authentication","responses":{"200":{"description":"Ready"},"401":{"description":"Invalid API key"}}}}));
    for table in &manifest.tables {
        let mut collection = Map::new();
        if table.operations.iter().any(|operation| operation == "read") {
            collection.insert("get".into(), json!({"summary":format!("List {}",table.alias),"responses":{"200":{"description":"Allowed rows"},"409":{"description":"Schema changed"}}}));
        }
        if table
            .operations
            .iter()
            .any(|operation| operation == "insert")
        {
            collection.insert("post".into(), json!({"summary":format!("Insert {}",table.alias),"responses":{"201":{"description":"Inserted"},"403":{"description":"Operation denied"}}}));
        }
        paths.insert(
            format!("/v1/tables/{}", table.alias),
            Value::Object(collection),
        );
        let mut row = Map::new();
        if table.operations.iter().any(|operation| operation == "read") {
            row.insert("get".into(), json!({"summary":"Read one row","responses":{"200":{"description":"Row"},"404":{"description":"Not found"}}}));
        }
        if table
            .operations
            .iter()
            .any(|operation| operation == "update")
        {
            row.insert(
                "patch".into(),
                json!({"summary":"Update one row","responses":{"200":{"description":"Updated"}}}),
            );
        }
        if table
            .operations
            .iter()
            .any(|operation| operation == "delete")
        {
            row.insert(
                "delete".into(),
                json!({"summary":"Delete one row","responses":{"200":{"description":"Deleted"}}}),
            );
        }
        paths.insert(
            format!("/v1/tables/{}/row", table.alias),
            Value::Object(row),
        );
    }
    for query in manifest.queries.iter().filter(|query| query.enabled) {
        paths.insert(format!("/v1/queries/{}", query.alias), json!({"post":{"summary":format!("Run published query {}",query.alias),"responses":{"200":{"description":"Query result"},"400":{"description":"Invalid parameters"}}}}));
    }
    serde_json::to_string_pretty(&json!({
        "openapi":"3.1.0",
        "info":{"title":manifest.display_name,"version":format!("{}.{}",manifest.template_version,manifest.revision),"description":"Server-to-server D1 Gateway. This key is not end-user identity or row-level security."},
        "servers":endpoint.map(|url|vec![json!({"url":url})]).unwrap_or_default(),
        "security":[{"bearerAuth":[]}],
        "components":{"securitySchemes":{"bearerAuth":{"type":"http","scheme":"bearer"}}},
        "paths":paths
    })).map_err(|_| AppError::Internal("Could not generate OpenAPI.".into()))
}

fn gateway_examples(manifest: &GatewayManifest, endpoint: Option<&str>) -> Vec<(String, String)> {
    let base = endpoint.unwrap_or("$FLAREARC_D1_API_URL");
    let path = manifest
        .tables
        .first()
        .map(|table| format!("/v1/tables/{}?limit=20", table.alias))
        .or_else(|| {
            manifest
                .queries
                .first()
                .map(|query| format!("/v1/queries/{}", query.alias))
        })
        .unwrap_or_else(|| "/v1/health".into());
    let url = format!("{base}{path}");
    vec![
        ("curl".into(), format!("curl --fail-with-body --max-time 15 \\\n  -H \"Authorization: Bearer $FLAREARC_D1_API_KEY\" \\\n  -H \"Accept: application/json\" \\\n  {url:?}")),
        ("JavaScript / TypeScript".into(), format!("const controller = new AbortController();\nconst timer = setTimeout(() => controller.abort(), 15_000);\nconst response = await fetch({url:?}, {{\n  headers: {{ Authorization: `Bearer ${{process.env.FLAREARC_D1_API_KEY}}` }},\n  signal: controller.signal,\n}});\nclearTimeout(timer);\nconst body = await response.json();\nif (!response.ok || !body.ok) throw new Error(`Gateway ${{response.status}}: ${{body.error?.code ?? 'UNKNOWN'}}`);\nconsole.log(body.data);")),
        ("Python".into(), format!("# pip install requests\nimport os, requests\nr = requests.get({url:?}, headers={{\"Authorization\": f\"Bearer {{os.environ['FLAREARC_D1_API_KEY']}}\"}}, timeout=15)\nr.raise_for_status()\nbody = r.json()\nif not body.get(\"ok\"): raise RuntimeError(body.get(\"error\", {{}}).get(\"code\", \"UNKNOWN\"))\nprint(body.get(\"data\"))")),
        ("Rust".into(), format!("// reqwest = {{ version = \"0.13\", features = [\"json\"] }}\nlet client = reqwest::Client::builder().timeout(std::time::Duration::from_secs(15)).build()?;\nlet response = client.get({url:?}).bearer_auth(std::env::var(\"FLAREARC_D1_API_KEY\")?).send().await?.error_for_status()?;\nlet body: serde_json::Value = response.json().await?;\nif body[\"ok\"] != true {{ anyhow::bail!(\"Gateway error: {{}}\", body[\"error\"][\"code\"]); }}")),
        ("Go".into(), format!("ctx, cancel := context.WithTimeout(context.Background(), 15*time.Second)\ndefer cancel()\nreq, _ := http.NewRequestWithContext(ctx, http.MethodGet, {url:?}, nil)\nreq.Header.Set(\"Authorization\", \"Bearer \"+os.Getenv(\"FLAREARC_D1_API_KEY\"))\nres, err := http.DefaultClient.Do(req)\nif err != nil {{ log.Fatal(err) }}\ndefer res.Body.Close()\nif res.StatusCode < 200 || res.StatusCode >= 300 {{ log.Fatalf(\"gateway HTTP %d\", res.StatusCode) }}")),
        ("PHP".into(), format!("<?php\n$ch = curl_init({url:?});\ncurl_setopt_array($ch, [CURLOPT_RETURNTRANSFER => true, CURLOPT_TIMEOUT => 15, CURLOPT_HTTPHEADER => ['Authorization: Bearer '.getenv('FLAREARC_D1_API_KEY'), 'Accept: application/json']]);\n$raw = curl_exec($ch);\n$status = curl_getinfo($ch, CURLINFO_RESPONSE_CODE);\nif ($raw === false || $status < 200 || $status >= 300) throw new RuntimeException('Gateway request failed: '.$status);\n$body = json_decode($raw, true, flags: JSON_THROW_ON_ERROR);\nif (!($body['ok'] ?? false)) throw new RuntimeException($body['error']['code'] ?? 'UNKNOWN');")),
    ]
}

async fn cf_direct(
    g: &Guard,
    request: reqwest::RequestBuilder,
) -> Result<crate::server::cf::Envelope, AppError> {
    let response = request.bearer_auth(g.az().token.expose_secret()).send().await.map_err(|error| {
        if error.is_timeout() { AppError::Upstream("Cloudflare did not answer the Worker deployment in time. Reconcile before retrying.".into()) } else { AppError::Upstream("Could not reach Cloudflare for Worker deployment.".into()) }
    })?;
    let status = response.status().as_u16();
    let retry_after = response
        .headers()
        .get(reqwest::header::RETRY_AFTER)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.parse().ok());
    let bytes = response
        .bytes()
        .await
        .map_err(|_| AppError::Upstream("Cloudflare Worker response was cut off.".into()))?;
    crate::server::cf::parse_envelope(status, retry_after, &bytes).map_err(|error| g.map(error))
}

pub async fn deploy_gateway(
    g: &Guard,
    mut input: GatewayDeploy,
) -> Result<GatewayDeployment, AppError> {
    if !input.confirm {
        return Err(AppError::Conflict(
            "Review the Gateway policy and confirm deployment.".into(),
        ));
    }
    if input.manifest.gateway_id.is_empty() {
        input.manifest.gateway_id = format!("gw_{}", crate::server::vault::random_token(18));
    }
    let database = get_database(g, &input.database_id).await?;
    let schema = schema(g, &database.uuid).await?;
    validate_gateway_manifest(&g.account, &database.uuid, &input.manifest, &schema)?;
    let script = script_name(&input.script_name)?;
    let raw_key = format!("fa_d1_{}", crate::server::vault::random_token(32));
    let digest = format!("{:x}", Sha256::digest(raw_key.as_bytes()));
    let manifest_json = serde_json::to_string(&input.manifest)
        .map_err(|_| AppError::Internal("Could not serialize Gateway policy.".into()))?;
    let metadata = json!({
        "main_module":"main.js",
        "compatibility_date":GATEWAY_COMPATIBILITY_DATE,
        "bindings":[
            {"type":"d1","name":"DB","id":database.uuid},
            {"type":"plain_text","name":"GATEWAY_MANIFEST","text":manifest_json},
            {"type":"secret_text","name":"GATEWAY_KEY_DIGEST","text":digest}
        ]
    });
    let metadata_part = reqwest::multipart::Part::text(metadata.to_string())
        .mime_str("application/json")
        .map_err(|_| AppError::Internal("Could not encode Worker metadata.".into()))?;
    let source_part = reqwest::multipart::Part::text(GATEWAY_TEMPLATE.to_string())
        .file_name("main.js")
        .mime_str("application/javascript+module")
        .map_err(|_| AppError::Internal("Could not encode Worker source.".into()))?;
    let form = reqwest::multipart::Form::new()
        .part("metadata", metadata_part)
        .part("main.js", source_part);
    let url = format!(
        "{}/accounts/{}/workers/scripts/{script}",
        g.app.cfg.api_base.trim_end_matches('/'),
        g.account
    );
    let uploaded = cf_direct(g, g.app.http.put(url).multipart(form)).await?;
    let deployment_id = uploaded
        .result
        .get("id")
        .or_else(|| uploaded.result.get("etag"))
        .and_then(Value::as_str)
        .map(str::to_string);
    g.app
        .cf
        .post(
            g.az(),
            &format!("/accounts/{}/workers/scripts/{script}/subdomain", g.account),
            &json!({"enabled":true,"previews_enabled":false}),
        )
        .await
        .map_err(|error| g.map(error))?;
    let account_subdomain = g
        .app
        .cf
        .get_value(
            g.az(),
            &format!("/accounts/{}/workers/subdomain", g.account),
            &[],
        )
        .await
        .map_err(|error| g.map(error))?
        .get("subdomain")
        .and_then(Value::as_str)
        .map(str::to_string);
    let endpoint =
        account_subdomain.map(|subdomain| format!("https://{script}.{subdomain}.workers.dev"));
    let settings = g
        .app
        .cf
        .get_value(
            g.az(),
            &format!("/accounts/{}/workers/scripts/{script}/settings", g.account),
            &[],
        )
        .await
        .map_err(|error| g.map(error))?;
    let read_bindings = settings
        .get("bindings")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let binding_ok = read_bindings.iter().any(|binding| {
        binding.get("name").and_then(Value::as_str) == Some("DB")
            && binding.get("id").and_then(Value::as_str) == Some(database.uuid.as_str())
    });
    if !binding_ok {
        return Err(AppError::Conflict("Worker uploaded, but the D1 binding could not be verified. Inspect the resource in Cloudflare before retrying.".into()));
    }
    let gateway = Gateway {
        manifest: input.manifest.clone(),
        script_name: script,
        endpoint: endpoint.clone(),
        state: "deployed".into(),
        deployment_id,
        modified_on: None,
        managed: true,
        detail: "Worker, D1 binding and policy were read back from Cloudflare.".into(),
    };
    Ok(GatewayDeployment {
        gateway,
        one_time_key: Some(raw_key.clone()),
        env: endpoint
            .as_ref()
            .map(|url| format!("FLAREARC_D1_API_URL={url}\nFLAREARC_D1_API_KEY={raw_key}")),
        openapi_json: openapi(&input.manifest, endpoint.as_deref())?,
        examples: gateway_examples(&input.manifest, endpoint.as_deref()),
    })
}

fn manifest_from_settings(settings: &Value) -> Option<(GatewayManifest, String)> {
    let bindings = settings.get("bindings")?.as_array()?;
    let raw = bindings
        .iter()
        .find(|binding| binding.get("name").and_then(Value::as_str) == Some("GATEWAY_MANIFEST"))?
        .get("text")?
        .as_str()?;
    let manifest: GatewayManifest = serde_json::from_str(raw).ok()?;
    let database = bindings
        .iter()
        .find(|binding| binding.get("name").and_then(Value::as_str) == Some("DB"))?
        .get("id")?
        .as_str()?
        .to_string();
    Some((manifest, database))
}

pub async fn list_gateways(
    g: &Guard,
    database_id: Option<String>,
) -> Result<Vec<Gateway>, AppError> {
    let values = g
        .app
        .cf
        .get_all(
            g.az(),
            &format!("/accounts/{}/workers/scripts", g.account),
            &[],
        )
        .await
        .map_err(|error| g.map(error))?;
    let mut gateways = Vec::new();
    let subdomain = g
        .app
        .cf
        .get_value(
            g.az(),
            &format!("/accounts/{}/workers/subdomain", g.account),
            &[],
        )
        .await
        .ok()
        .and_then(|value| {
            value
                .get("subdomain")
                .and_then(Value::as_str)
                .map(str::to_string)
        });
    for value in values
        .into_iter()
        .filter(|value| {
            value
                .get("id")
                .and_then(Value::as_str)
                .is_some_and(|name| name.starts_with("flarearc-d1-"))
        })
        .take(100)
    {
        let Some(name) = value.get("id").and_then(Value::as_str).map(str::to_string) else {
            continue;
        };
        let settings = match g
            .app
            .cf
            .get_value(
                g.az(),
                &format!("/accounts/{}/workers/scripts/{name}/settings", g.account),
                &[],
            )
            .await
        {
            Ok(value) => value,
            Err(_) => continue,
        };
        let Some((manifest, binding)) = manifest_from_settings(&settings) else {
            continue;
        };
        if manifest.account_id != g.account
            || manifest.database_id != binding
            || database_id.as_ref().is_some_and(|id| id != &binding)
        {
            continue;
        }
        let endpoint = subdomain
            .as_ref()
            .map(|subdomain| format!("https://{name}.{subdomain}.workers.dev"));
        gateways.push(Gateway {
            manifest,
            script_name: name,
            endpoint,
            state: "deployed".into(),
            deployment_id: value
                .get("etag")
                .and_then(Value::as_str)
                .map(str::to_string),
            modified_on: value
                .get("modified_on")
                .and_then(Value::as_str)
                .map(str::to_string),
            managed: true,
            detail: "Managed policy read from Cloudflare Worker settings.".into(),
        });
    }
    Ok(gateways)
}

pub async fn delete_gateway(g: &Guard, script: &str, confirmation: &str) -> Result<(), AppError> {
    let script = script_name(script)?;
    let gateways = list_gateways(g, None).await?;
    let gateway = gateways
        .iter()
        .find(|gateway| gateway.script_name == script)
        .ok_or_else(|| {
            AppError::Forbidden("This Worker is not a managed FlareArc D1 Gateway.".into())
        })?;
    if confirmation != gateway.manifest.display_name && confirmation != script {
        return Err(AppError::Invalid(
            "Type the exact Gateway name or Worker script name.".into(),
        ));
    }
    g.app
        .cf
        .delete(
            g.az(),
            &format!("/accounts/{}/workers/scripts/{script}", g.account),
        )
        .await
        .map_err(|error| g.map(error))?;
    Ok(())
}

pub async fn set_gateway_disabled(
    g: &Guard,
    script: &str,
    disabled: bool,
) -> Result<GatewayDeployment, AppError> {
    let script = script_name(script)?;
    let gateway = list_gateways(g, None)
        .await?
        .into_iter()
        .find(|gateway| gateway.script_name == script)
        .ok_or_else(|| {
            AppError::Forbidden("This Worker is not a managed FlareArc D1 Gateway.".into())
        })?;
    let mut manifest = gateway.manifest;
    manifest.disabled = disabled;
    manifest.revision = manifest.revision.saturating_add(1);
    deploy_gateway(
        g,
        GatewayDeploy {
            database_id: manifest.database_id.clone(),
            script_name: script,
            manifest,
            confirm: true,
        },
    )
    .await
}

pub async fn test_gateway(
    g: &Guard,
    input: GatewayTestRequest,
) -> Result<GatewayTestResult, AppError> {
    if input.key.len() < 32 || input.key.len() > 512 {
        return Err(AppError::Invalid(
            "Paste the one-time Gateway server key.".into(),
        ));
    }
    let script = script_name(&input.script_name)?;
    let gateway = list_gateways(g, None)
        .await?
        .into_iter()
        .find(|gateway| gateway.script_name == script)
        .ok_or_else(|| AppError::Forbidden("This is not a managed FlareArc D1 Gateway.".into()))?;
    let endpoint = gateway.endpoint.ok_or_else(|| {
        AppError::Conflict(
            "The Gateway has no workers.dev endpoint. Inspect its route in Cloudflare Dashboard."
                .into(),
        )
    })?;
    let response = g
        .app
        .http
        .get(format!("{endpoint}/v1/health"))
        .bearer_auth(input.key)
        .send()
        .await
        .map_err(|error| {
            if error.is_timeout() {
                AppError::Upstream("Gateway health check timed out.".into())
            } else {
                AppError::Upstream("Could not reach the Gateway endpoint.".into())
            }
        })?;
    let status = response.status().as_u16();
    let request_id = response
        .headers()
        .get("x-request-id")
        .and_then(|value| value.to_str().ok())
        .map(str::to_string);
    let ready = status == 200;
    Ok(GatewayTestResult {
        ready,
        status,
        request_id,
        message: if ready {
            "Authenticated D1 health query succeeded.".into()
        } else {
            format!("Gateway returned HTTP {status}. Check deployment propagation, status and key.")
        },
    })
}

pub async fn publish_query(
    g: &Guard,
    input: PublishQueryRequest,
) -> Result<GatewayDeployment, AppError> {
    if !input.confirmed {
        return Err(AppError::Conflict(
            "Review the fixed SQL contract and confirm publication.".into(),
        ));
    }
    let script = script_name(&input.script_name)?;
    let gateway = list_gateways(g, None)
        .await?
        .into_iter()
        .find(|gateway| gateway.script_name == script)
        .ok_or_else(|| AppError::Forbidden("This is not a managed FlareArc D1 Gateway.".into()))?;
    let mut manifest = gateway.manifest;
    let schema = schema(g, &manifest.database_id).await?;
    validate_published_query(&input.query, &schema)?;
    if let Some(existing) = manifest
        .queries
        .iter_mut()
        .find(|query| query.alias == input.query.alias)
    {
        *existing = input.query
    } else {
        manifest.queries.push(input.query)
    }
    manifest.revision = manifest.revision.saturating_add(1);
    deploy_gateway(
        g,
        GatewayDeploy {
            database_id: manifest.database_id.clone(),
            script_name: script,
            manifest,
            confirm: true,
        },
    )
    .await
}

fn gateway_readme(manifest: &GatewayManifest, script: &str, endpoint: Option<&str>) -> String {
    format!("# {}\n\nThis project is a self-contained Cloudflare Worker + D1 Gateway. It has no FlareArc runtime, session, OAuth, domain, telemetry or license dependency.\n\n## Target\n\n- Account: `{}`\n- Database: `{}`\n- Worker: `{script}`\n- Endpoint: `{}`\n- Compatibility date: `{GATEWAY_COMPATIBILITY_DATE}`\n\n## Deploy\n\n1. Install Node 22+ and run `npm install`.\n2. Run `npx wrangler login` and verify the account/database in `wrangler.toml`.\n3. Review `src/manifest.json` and `openapi.json`.\n4. Run `npm run key`, save the raw key in your backend secret store, then pipe the printed digest to `npx wrangler secret put GATEWAY_KEY_DIGEST`.\n5. Run `npm run deploy`. Never expose the key in browser or mobile code.\n\nExisting deployments: inspect the active version and diff before deploy. If the Worker was changed outside FlareArc, preserve those changes manually. Rotating the secret invalidates the old key after edge propagation. To revoke access, rotate to a discarded random key, set `disabled` in the manifest and deploy, disable all routes, or delete only this Worker. None of these actions delete D1.\n\n## Test\n\n`curl --fail-with-body \"$FLAREARC_D1_API_URL/v1/health\" -H \"Authorization: Bearer $FLAREARC_D1_API_KEY\"`\n\nThe key grants every row allowed by the manifest; it is not end-user identity or row-level security. Workers and D1 quotas and charges belong to your Cloudflare account.\n",manifest.display_name,manifest.account_id,manifest.database_id,endpoint.unwrap_or("Set after deployment"))
}

pub async fn export_gateway_project(
    g: &Guard,
    script: Option<String>,
    draft: Option<GatewayDeploy>,
) -> Result<GatewayProject, AppError> {
    let (manifest, script_name, endpoint, deployed) = if let Some(script) = script {
        let script = script_name(&script)?;
        let gateway = list_gateways(g, None)
            .await?
            .into_iter()
            .find(|gateway| gateway.script_name == script)
            .ok_or_else(|| {
                AppError::Forbidden(
                    "The active managed Gateway could not be read back exactly.".into(),
                )
            })?;
        (
            gateway.manifest,
            gateway.script_name,
            gateway.endpoint,
            true,
        )
    } else if let Some(draft) = draft {
        let database = get_database(g, &draft.database_id).await?;
        let schema = schema(g, &database.uuid).await?;
        validate_gateway_manifest(&g.account, &database.uuid, &draft.manifest, &schema)?;
        (
            draft.manifest,
            script_name(&draft.script_name)?,
            None,
            false,
        )
    } else {
        return Err(AppError::Invalid(
            "Choose a deployed Gateway or a validated draft to export.".into(),
        ));
    };
    let openapi = openapi(&manifest, endpoint.as_deref())?;
    let manifest_json = serde_json::to_string_pretty(&manifest)
        .map_err(|_| AppError::Internal("Could not serialize Gateway manifest.".into()))?;
    let wrangler=format!("name = {:?}\nmain = \"src/index.js\"\ncompatibility_date = {:?}\naccount_id = {:?}\n\n[[d1_databases]]\nbinding = \"DB\"\ndatabase_name = \"verify-in-cloudflare\"\ndatabase_id = {:?}\n",script_name,GATEWAY_COMPATIBILITY_DATE,manifest.account_id,manifest.database_id);
    let package=json!({"name":script_name,"private":true,"type":"module","scripts":{"deploy":"wrangler deploy","dev":"wrangler dev","key":"node scripts/manage-key.mjs"},"devDependencies":{"wrangler":"4.53.0"}}).to_string();
    let key_helper="import { randomBytes, createHash } from 'node:crypto';\nconst key = 'fa_d1_' + randomBytes(32).toString('base64url');\nconst digest = createHash('sha256').update(key).digest('hex');\nconsole.log('Store this raw key once in your backend secret manager:');\nconsole.log(key);\nconsole.log('Pipe only this digest into wrangler secret put GATEWAY_KEY_DIGEST:');\nconsole.log(digest);\n";
    let files=[("src/index.js",GATEWAY_TEMPLATE.to_string()),("src/manifest.json",manifest_json.clone()),("wrangler.toml",wrangler),("package.json",package),("scripts/manage-key.mjs",key_helper.into()),("openapi.json",openapi),(".env.example","FLAREARC_D1_API_URL=https://YOUR_GATEWAY.workers.dev\nFLAREARC_D1_API_KEY=<SERVER_SIDE_SECRET>\n".into()),(".gitignore","node_modules\n.env\n.dev.vars\n*.secret\n".into()),("README.md",gateway_readme(&manifest,&script_name,endpoint.as_deref()))];
    let cursor = Cursor::new(Vec::new());
    let mut zip = zip::ZipWriter::new(cursor);
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated)
        .unix_permissions(0o644);
    for (path, content) in files {
        if path.starts_with('/') || path.contains("..") || path.contains('\\') {
            return Err(AppError::Internal("Unsafe Gateway archive path.".into()));
        }
        zip.start_file(path, options)
            .map_err(|_| AppError::Internal("Could not build Gateway archive.".into()))?;
        zip.write_all(content.as_bytes())
            .map_err(|_| AppError::Internal("Could not write Gateway archive.".into()))?;
    }
    let bytes = zip
        .finish()
        .map_err(|_| AppError::Internal("Could not finish Gateway archive.".into()))?
        .into_inner();
    Ok(GatewayProject {
        filename: format!("{script_name}.zip"),
        content_base64: STANDARD.encode(bytes),
        deployed_snapshot: deployed,
        warning: (!deployed).then(|| {
            "Undeployed template: no live endpoint or active Worker version is claimed.".into()
        }),
    })
}

pub async fn analytics(g: &Guard, database_id: &str, window: &str) -> Result<Analytics, AppError> {
    let database = get_database(g, database_id).await?;
    let days = match window {
        "24h" => 1,
        "7d" => 7,
        "30d" => 30,
        _ => {
            return Err(AppError::Invalid(
                "Analytics window must be 24h, 7d or 30d.".into(),
            ))
        }
    };
    let end = time::OffsetDateTime::now_utc().date();
    let start = end - time::Duration::days(days);
    let query = r#"query D1FlareArc($accountTag: string!, $start: Date, $end: Date, $databaseId: string) {
      viewer { accounts(filter: { accountTag: $accountTag }) {
        d1AnalyticsAdaptiveGroups(limit: 10000, filter: { date_geq: $start, date_leq: $end, databaseId: $databaseId }) {
          sum { readQueries writeQueries rowsRead rowsWritten queryBatchResponseBytes queryBatchTimeMs }
        }
      } }
    }"#;
    let url = format!("{}/graphql", g.app.cfg.api_base.trim_end_matches('/'));
    let response = g.app.http.post(url).bearer_auth(g.az().token.expose_secret()).json(&json!({"query":query,"variables":{"accountTag":g.account,"start":start.to_string(),"end":end.to_string(),"databaseId":database.uuid}})).send().await.map_err(|error|if error.is_timeout(){AppError::Upstream("Cloudflare Analytics did not answer in time.".into())}else{AppError::Upstream("Could not reach Cloudflare Analytics.".into())})?;
    let status = response.status();
    let value: Value = response.json().await.map_err(|_| {
        AppError::Upstream("Cloudflare Analytics returned an unreadable response.".into())
    })?;
    if status == reqwest::StatusCode::UNAUTHORIZED {
        return Err(g.map(AppError::Unauthenticated));
    }
    if status == reqwest::StatusCode::FORBIDDEN {
        return Err(AppError::Forbidden(
            "Account Analytics Read is required for D1 metrics.".into(),
        ));
    }
    if !status.is_success()
        || value
            .get("errors")
            .and_then(Value::as_array)
            .is_some_and(|errors| !errors.is_empty())
    {
        return Err(AppError::Upstream("Cloudflare Analytics could not return D1 metrics. Verify Account Analytics Read and retry.".into()));
    }
    let groups = value
        .pointer("/data/viewer/accounts/0/d1AnalyticsAdaptiveGroups")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let sum_field = |name: &str| -> Option<f64> {
        let values = groups
            .iter()
            .filter_map(|group| {
                group
                    .pointer(&format!("/sum/{name}"))
                    .and_then(Value::as_f64)
            })
            .collect::<Vec<_>>();
        (!values.is_empty()).then(|| values.iter().sum())
    };
    let total_time = sum_field("queryBatchTimeMs");
    let queries =
        sum_field("readQueries").unwrap_or(0.0) + sum_field("writeQueries").unwrap_or(0.0);
    Ok(Analytics{window:window.into(),timezone:"UTC".into(),source:"Cloudflare GraphQL Analytics API".into(),read_queries:sum_field("readQueries").map(|value|value.max(0.0)as u64),write_queries:sum_field("writeQueries").map(|value|value.max(0.0)as u64),rows_read:sum_field("rowsRead").map(|value|value.max(0.0)as u64),rows_written:sum_field("rowsWritten").map(|value|value.max(0.0)as u64),response_bytes:sum_field("queryBatchResponseBytes").map(|value|value.max(0.0)as u64),avg_latency_ms:total_time.filter(|_|queries>0.0).map(|value|value/queries),storage_bytes:database.file_size,sampled:None,note:Some("Daily analytics record only requests that reached SQL execution; absence does not rule out pre-execution failures. The 24h view uses UTC calendar-day buckets.".into())})
}

#[allow(dead_code)]
fn _capability_for(error: &AppError) -> CapabilityState {
    capability_from_error(error)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nested_query_failure_is_not_green() {
        let error = nested_results(json!([{"success":false,"error":"no such table"}])).unwrap_err();
        assert!(matches!(error, AppError::Invalid(message) if message.contains("no such table")));
    }

    #[test]
    fn raw_duplicate_columns_keep_order() {
        let grid = raw_grid(
            &json!({"success":true,"results":{"columns":["id","id"],"rows":[[1,2]]},"meta":{}}),
            4,
        )
        .unwrap();
        assert_eq!(grid.columns, vec!["id", "id"]);
        assert_eq!(grid.rows[0], vec![json!(1), json!(2)]);
    }

    #[test]
    fn schema_parser_rejects_non_ddl() {
        let preview = preview_schema(SchemaChange {
            database_id: "x".into(),
            statements: vec!["SELECT 1".into()],
            confirmed: false,
        })
        .unwrap();
        assert!(!preview.unsupported.is_empty());
    }

    #[test]
    fn csv_reader_handles_bom_quotes_newlines_and_empty_values() {
        let bytes = b"\xEF\xBB\xBFid,note,empty\r\n1,\"line one\nline two\",\r\n";
        let mut reader = csv_reader(bytes);
        assert_eq!(
            reader.headers().unwrap().iter().collect::<Vec<_>>(),
            vec!["id", "note", "empty"]
        );
        let row = reader.records().next().unwrap().unwrap();
        assert_eq!(row.get(0), Some("1"));
        assert_eq!(row.get(1), Some("line one\nline two"));
        assert_eq!(row.get(2), Some(""));
    }

    #[test]
    fn csv_cells_keep_empty_null_and_default_distinct() {
        assert_eq!(
            csv_cell_input("", "TEXT", Some("\\N"), false).unwrap(),
            CellInput::Text(String::new())
        );
        assert_eq!(
            csv_cell_input("\\N", "TEXT", Some("\\N"), false).unwrap(),
            CellInput::Null
        );
        assert_eq!(
            csv_cell_input("", "TEXT", Some("\\N"), true).unwrap(),
            CellInput::Default
        );
        assert_eq!(
            csv_cell_input("9223372036854775807", "INTEGER", None, false).unwrap(),
            CellInput::Integer("9223372036854775807".into())
        );
        assert!(csv_cell_input("NaN", "REAL", None, false).is_err());
        assert!(csv_cell_input("anything", "BLOB", None, false).is_err());
    }

    #[test]
    fn gateway_examples_match_versioned_runtime_routes_and_never_embed_a_key() {
        let manifest = GatewayManifest {
            tables: vec![GatewayTable {
                alias: "orders".into(),
                ..Default::default()
            }],
            ..Default::default()
        };
        let examples = gateway_examples(&manifest, Some("https://orders.example.workers.dev"));
        assert!(examples.len() >= 6);
        for (_, example) in examples {
            assert!(example.contains("/v1/tables/orders"));
            assert!(example.contains("FLAREARC_D1_API_KEY"));
            assert!(!example.contains("fa_d1_"));
            assert!(!example.contains("flarearc.local"));
        }
    }
}
