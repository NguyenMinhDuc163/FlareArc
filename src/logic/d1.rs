//! Pure D1 SQL generation. Every identifier is resolved against schema before it reaches here.

use crate::d1::{
    CellInput, Filter, FilterOperator, Sort, SortDirection, MAX_PAGE_SIZE, MAX_PARAMS,
};

pub fn quote_identifier(value: &str) -> Result<String, String> {
    if value.is_empty() {
        return Err("SQL identifier is required.".into());
    }
    if value.chars().any(|c| c == '\0' || c.is_control()) {
        return Err("SQL identifiers cannot contain control characters.".into());
    }
    Ok(format!("\"{}\"", value.replace('"', "\"\"")))
}

pub fn sqlite_affinity(declared: &str) -> &'static str {
    let value = declared.to_ascii_uppercase();
    if value.contains("INT") {
        "INTEGER"
    } else if value.contains("CHAR") || value.contains("CLOB") || value.contains("TEXT") {
        "TEXT"
    } else if value.contains("BLOB") || value.trim().is_empty() {
        "BLOB"
    } else if value.contains("REAL") || value.contains("FLOA") || value.contains("DOUB") {
        "REAL"
    } else {
        "NUMERIC"
    }
}

pub fn positional_parameter_count(sql: &str) -> Result<usize, String> {
    let bytes = sql.as_bytes();
    let mut index = 0usize;
    let mut largest = 0usize;
    let mut state = 0u8;
    while index < bytes.len() {
        let byte = bytes[index];
        match state {
            0 => match byte {
                b'\'' => state = 1,
                b'"' => state = 2,
                b'`' => state = 3,
                b'[' => state = 4,
                b'-' if bytes.get(index + 1) == Some(&b'-') => {
                    state = 5;
                    index += 1
                }
                b'/' if bytes.get(index + 1) == Some(&b'*') => {
                    state = 6;
                    index += 1
                }
                b'?' => {
                    let start = index + 1;
                    let mut end = start;
                    while bytes.get(end).is_some_and(u8::is_ascii_digit) {
                        end += 1
                    }
                    if end == start {
                        largest = largest.saturating_add(1)
                    } else {
                        let slot = sql[start..end]
                            .parse::<usize>()
                            .map_err(|_| "Invalid numbered SQL parameter.".to_string())?;
                        if slot == 0 || slot > MAX_PARAMS {
                            return Err(format!(
                                "SQL parameter ?{slot} is outside D1's 1..={MAX_PARAMS} range."
                            ));
                        }
                        largest = largest.max(slot);
                        index = end - 1
                    }
                }
                _ => {}
            },
            1 if byte == b'\'' => {
                if bytes.get(index + 1) == Some(&b'\'') {
                    index += 1
                } else {
                    state = 0
                }
            }
            2 if byte == b'"' => {
                if bytes.get(index + 1) == Some(&b'"') {
                    index += 1
                } else {
                    state = 0
                }
            }
            3 if byte == b'`' => state = 0,
            4 if byte == b']' => state = 0,
            5 if matches!(byte, b'\n' | b'\r') => state = 0,
            6 if byte == b'*' && bytes.get(index + 1) == Some(&b'/') => {
                state = 0;
                index += 1
            }
            _ => {}
        }
        index += 1;
    }
    if matches!(state, 1 | 2 | 3 | 4 | 6) {
        return Err("SQL contains an unterminated quote or comment.".into());
    }
    Ok(largest)
}

pub fn validate_cell(value: &CellInput) -> Result<(), String> {
    match value {
        CellInput::Integer(v) => {
            v.parse::<i64>()
                .map_err(|_| "Integer value is outside the signed 64-bit range.".to_string())?;
        }
        CellInput::Real(v) => {
            let number = v
                .parse::<f64>()
                .map_err(|_| "Real value is not a number.".to_string())?;
            if !number.is_finite() {
                return Err("NaN and infinity cannot be stored.".into());
            }
        }
        CellInput::BlobBase64(v) if v.len() > 2_800_000 => {
            return Err("BLOB input is larger than the supported 2 MB value limit.".into());
        }
        CellInput::Text(v) if v.as_bytes().len() > 2_000_000 => {
            return Err("Text input is larger than the supported 2 MB value limit.".into());
        }
        _ => {}
    }
    Ok(())
}

/// Returns SQL expression and optional REST string parameter. D1 REST params are documented as
/// strings, so numeric conversion happens inside SQLite and NULL/default remain SQL expressions.
pub fn cell_expression(
    value: &CellInput,
    parameter: usize,
) -> Result<(String, Option<String>), String> {
    validate_cell(value)?;
    Ok(match value {
        CellInput::Null => ("NULL".into(), None),
        CellInput::Default => ("DEFAULT".into(), None),
        CellInput::Text(v) => (format!("?{parameter}"), Some(v.clone())),
        CellInput::Integer(v) => (format!("CAST(?{parameter} AS INTEGER)"), Some(v.clone())),
        CellInput::Real(v) => (format!("CAST(?{parameter} AS REAL)"), Some(v.clone())),
        CellInput::Boolean(v) => (
            format!("CAST(?{parameter} AS INTEGER)"),
            Some(if *v { "1" } else { "0" }.into()),
        ),
        CellInput::BlobBase64(_) => {
            return Err("Writing BLOB values through the D1 REST string parameter contract is not supported. Use SQL hex literals or a Worker binding after reviewing the value.".into())
        }
    })
}

pub fn grid_select(
    table: &str,
    columns: &[String],
    filters: &[Filter],
    sorts: &[Sort],
    page: u32,
    page_size: u32,
    allowed_columns: &[String],
    fallback_identity: &[String],
) -> Result<(String, Vec<String>), String> {
    if columns.is_empty() {
        return Err("Select at least one column.".into());
    }
    let allowed = |name: &str| allowed_columns.iter().any(|column| column == name);
    if columns.iter().any(|column| !allowed(column)) {
        return Err("A selected column no longer exists in this table.".into());
    }
    let page_size = page_size.clamp(1, MAX_PAGE_SIZE);
    let offset = page.saturating_sub(1) as u64 * page_size as u64;
    let projection = columns
        .iter()
        .map(|column| quote_identifier(column))
        .collect::<Result<Vec<_>, _>>()?
        .join(", ");
    let mut sql = format!("SELECT {projection} FROM {}", quote_identifier(table)?);
    let mut params = Vec::new();
    let mut predicates = Vec::new();
    for filter in filters.iter().take(12) {
        if !allowed(&filter.column) {
            return Err(format!("Column {} cannot be filtered.", filter.column));
        }
        let column = quote_identifier(&filter.column)?;
        match filter.operator {
            FilterOperator::IsNull => predicates.push(format!("{column} IS NULL")),
            FilterOperator::IsNotNull => predicates.push(format!("{column} IS NOT NULL")),
            _ => {
                let value = filter
                    .value
                    .as_ref()
                    .ok_or_else(|| "This filter needs a value.".to_string())?;
                if matches!(value, CellInput::Null | CellInput::Default) {
                    return Err("Use is null or is not null for NULL filters.".into());
                }
                let index = params.len() + 1;
                let (expr, param) = cell_expression(value, index)?;
                let param = param.ok_or_else(|| "Filter value cannot be bound.".to_string())?;
                let predicate = match filter.operator {
                    FilterOperator::Eq => format!("{column} = {expr}"),
                    FilterOperator::Ne => format!("{column} <> {expr}"),
                    FilterOperator::Lt => format!("{column} < {expr}"),
                    FilterOperator::Lte => format!("{column} <= {expr}"),
                    FilterOperator::Gt => format!("{column} > {expr}"),
                    FilterOperator::Gte => format!("{column} >= {expr}"),
                    FilterOperator::Contains | FilterOperator::StartsWith => {
                        let escaped = param
                            .replace('\\', "\\\\")
                            .replace('%', "\\%")
                            .replace('_', "\\_");
                        let pattern = if matches!(filter.operator, FilterOperator::Contains) {
                            format!("%{escaped}%")
                        } else {
                            format!("{escaped}%")
                        };
                        params.push(pattern);
                        predicates.push(format!("{column} LIKE ?{index} ESCAPE '\\\\'"));
                        continue;
                    }
                    FilterOperator::IsNull | FilterOperator::IsNotNull => unreachable!(),
                };
                params.push(param);
                predicates.push(predicate);
            }
        }
    }
    if !predicates.is_empty() {
        sql.push_str(" WHERE ");
        sql.push_str(&predicates.join(" AND "));
    }
    let order = if sorts.is_empty() {
        fallback_identity
            .iter()
            .map(|column| format!("{} ASC", quote_identifier(column).unwrap_or_default()))
            .collect::<Vec<_>>()
    } else {
        sorts
            .iter()
            .take(4)
            .map(|sort| {
                if !allowed(&sort.column) {
                    return Err(format!("Column {} cannot be sorted.", sort.column));
                }
                Ok(format!(
                    "{} {}",
                    quote_identifier(&sort.column)?,
                    if matches!(sort.direction, SortDirection::Desc) {
                        "DESC"
                    } else {
                        "ASC"
                    }
                ))
            })
            .collect::<Result<Vec<_>, String>>()?
    };
    if !order.is_empty() {
        sql.push_str(" ORDER BY ");
        sql.push_str(&order.join(", "));
    }
    sql.push_str(&format!(" LIMIT {} OFFSET {offset}", page_size + 1));
    Ok((sql, params))
}

pub fn slug(value: &str) -> Result<String, String> {
    let value = value.trim();
    if value.is_empty() || value.len() > 63 {
        return Err("API alias must contain 1 to 63 characters.".into());
    }
    if !value
        .bytes()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        || value.starts_with('-')
        || value.ends_with('-')
        || value.contains("--")
    {
        return Err("API alias must use lowercase letters, numbers and single hyphens.".into());
    }
    if matches!(value, "health" | "tables" | "queries" | "openapi" | "admin") {
        return Err("That API alias is reserved.".into());
    }
    Ok(value.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quotes_unicode_reserved_and_quotes() {
        assert_eq!(quote_identifier("select").unwrap(), "\"select\"");
        assert_eq!(
            quote_identifier("tên \"đẹp\"").unwrap(),
            "\"tên \"\"đẹp\"\"\""
        );
        assert!(quote_identifier("bad\0name").is_err());
    }

    #[test]
    fn preserves_null_empty_zero_and_numeric_precision() {
        assert_eq!(
            cell_expression(&CellInput::Null, 1).unwrap(),
            ("NULL".into(), None)
        );
        assert_eq!(
            cell_expression(&CellInput::Text(String::new()), 1)
                .unwrap()
                .1,
            Some(String::new())
        );
        assert_eq!(
            cell_expression(&CellInput::Integer("0".into()), 1)
                .unwrap()
                .1,
            Some("0".into())
        );
        assert!(cell_expression(&CellInput::Integer("9223372036854775808".into()), 1).is_err());
        assert!(cell_expression(&CellInput::Real("NaN".into()), 1).is_err());
    }

    #[test]
    fn grid_query_escapes_like_and_identifiers() {
        let (sql, params) = grid_select(
            "odd table",
            &["select".into()],
            &[Filter {
                column: "select".into(),
                operator: FilterOperator::Contains,
                value: Some(CellInput::Text("50%_off".into())),
            }],
            &[],
            1,
            50,
            &["select".into()],
            &["select".into()],
        )
        .unwrap();
        assert!(sql.contains("FROM \"odd table\""));
        assert!(sql.contains("LIKE ?1 ESCAPE"));
        assert_eq!(params, vec!["%50\\%\\_off%"]);
    }

    #[test]
    fn parameters_ignore_literals_and_comments() {
        assert_eq!(
            positional_parameter_count("SELECT '?', ?1, ? -- ?\n, ?4 /* ? */").unwrap(),
            4
        );
        assert!(positional_parameter_count("SELECT ?101").is_err());
    }
}
