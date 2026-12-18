use mysql::prelude::*;
use mysql::{Opts, Pool, Value as MySqlValue};
use postgres::{Client as PgClient, NoTls};
use rusqlite::{types::ValueRef, Connection};
use tauri::WebviewWindow;
use tauri_plugin_dialog::DialogExt;

const MAX_QUERY_ROWS: usize = 1000;

#[tauri::command]
pub async fn pick_sqlite_file(window: WebviewWindow) -> Result<Option<String>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let picked = window
            .dialog()
            .file()
            .set_title("选择 SQLite 数据库文件")
            .add_filter("SQLite 数据库", &["db", "sqlite", "sqlite3", "db3"])
            .add_filter("所有文件", &["*"])
            .blocking_pick_file();
        let Some(file) = picked else {
            return Ok(None);
        };
        let p = file.into_path().map_err(|e| e.to_string())?;
        Ok(Some(p.to_string_lossy().into_owned()))
    })
    .await
    .map_err(|e| e.to_string())?
}

/// 测试MySQL连接
#[tauri::command]
pub async fn test_mysql_connection(
    host: String,
    port: u16,
    username: String,
    password: String,
    database: String,
) -> Result<String, String> {
    let url = format!(
        "mysql://{}:{}@{}:{}/{}",
        username, password, host, port, database
    );

    let pool = Pool::new(Opts::from_url(&url).map_err(|e| format!("MySQL URL解析失败: {}", e))?)
        .map_err(|e| format!("MySQL连接失败: {}", e))?;

    let mut conn = pool
        .get_conn()
        .map_err(|e| format!("获取MySQL连接失败: {}", e))?;

    let version: String = conn
        .query_first("SELECT VERSION()")
        .map_err(|e| format!("查询MySQL版本失败: {}", e))?
        .ok_or_else(|| "无法获取MySQL版本".to_string())?;

    Ok(format!("MySQL连接成功！版本: {}", version))
}

/// 测试PostgreSQL连接
#[tauri::command]
pub fn test_postgres_connection(
    host: String,
    port: u16,
    username: String,
    password: String,
    database: String,
) -> Result<String, String> {
    let mut client = PgClient::connect(
        &format!(
            "host={} port={} user={} password={} dbname={}",
            host, port, username, password, database
        ),
        NoTls,
    )
    .map_err(|e| format!("PostgreSQL连接失败: {}", e))?;

    let row = client
        .query_one("SELECT version()", &[])
        .map_err(|e| format!("查询PostgreSQL版本失败: {}", e))?;

    let version: String = row.get(0);

    Ok(format!("PostgreSQL连接成功！版本: {}", version))
}

/// 测试SQLite连接
#[tauri::command]
pub fn test_sqlite_connection(file_path: String) -> Result<String, String> {
    let _conn = Connection::open(file_path.trim())
        .map_err(|e| format!("SQLite连接失败: {}", e))?;

    Ok(format!("SQLite连接成功！文件: {}", file_path.trim()))
}

fn format_mysql_value(val: MySqlValue) -> String {
    match val {
        MySqlValue::NULL => "NULL".to_string(),
        MySqlValue::Bytes(b) => String::from_utf8_lossy(&b).into_owned(),
        MySqlValue::Int(i) => i.to_string(),
        MySqlValue::UInt(u) => u.to_string(),
        MySqlValue::Float(f) => f.to_string(),
        MySqlValue::Double(d) => d.to_string(),
        MySqlValue::Date(y, m, d, h, min, s, us) => {
            if h == 0 && min == 0 && s == 0 && us == 0 {
                format!("{:04}-{:02}-{:02}", y, m, d)
            } else {
                format!("{:04}-{:02}-{:02} {:02}:{:02}:{:02}", y, m, d, h, min, s)
            }
        }
        MySqlValue::Time(neg, d, h, m, s, _us) => {
            let sign = if neg { "-" } else { "" };
            if d > 0 {
                format!("{}{}d {:02}:{:02}:{:02}", sign, d, h, m, s)
            } else {
                format!("{}{:02}:{:02}:{:02}", sign, h, m, s)
            }
        }
    }
}

/// 执行MySQL查询
#[tauri::command]
pub async fn execute_mysql_query(
    host: String,
    port: u16,
    username: String,
    password: String,
    database: String,
    query: String,
) -> Result<serde_json::Value, String> {
    let url = format!(
        "mysql://{}:{}@{}:{}/{}",
        username, password, host, port, database
    );

    let pool = Pool::new(Opts::from_url(&url).map_err(|e| format!("MySQL URL解析失败: {}", e))?)
        .map_err(|e| format!("MySQL连接失败: {}", e))?;

    let mut conn = pool
        .get_conn()
        .map_err(|e| format!("获取MySQL连接失败: {}", e))?;

    let result = conn
        .query_iter(query.trim())
        .map_err(|e| format!("查询执行失败: {}", e))?;

    let columns: Vec<String> = result
        .columns()
        .as_ref()
        .iter()
        .map(|c| c.name_str().into_owned())
        .collect();

    if columns.is_empty() {
        let affected = result.affected_rows();
        return Ok(serde_json::json!({
            "columns": ["affected_rows"],
            "rows": [[affected.to_string()]],
            "rowCount": 1,
            "affectedRows": affected,
            "truncated": false
        }));
    }

    let mut rows: Vec<Vec<String>> = Vec::new();
    let mut truncated = false;
    for row_res in result {
        let row = row_res.map_err(|e| format!("读取行失败: {}", e))?;
        if rows.len() >= MAX_QUERY_ROWS {
            truncated = true;
            break;
        }
        let mut values = Vec::with_capacity(columns.len());
        for i in 0..columns.len() {
            let val: MySqlValue = row.get(i).unwrap_or(MySqlValue::NULL);
            values.push(format_mysql_value(val));
        }
        rows.push(values);
    }

    let row_count = rows.len();
    Ok(serde_json::json!({
        "columns": columns,
        "rows": rows,
        "rowCount": row_count,
        "truncated": truncated
    }))
}

fn read_pg_cell(row: &postgres::Row, idx: usize) -> String {
    if let Ok(v) = row.try_get::<_, Option<String>>(idx) {
        return v.unwrap_or_else(|| "NULL".to_string());
    }
    if let Ok(v) = row.try_get::<_, Option<i64>>(idx) {
        return v.map(|x| x.to_string()).unwrap_or_else(|| "NULL".to_string());
    }
    if let Ok(v) = row.try_get::<_, Option<i32>>(idx) {
        return v.map(|x| x.to_string()).unwrap_or_else(|| "NULL".to_string());
    }
    if let Ok(v) = row.try_get::<_, Option<i16>>(idx) {
        return v.map(|x| x.to_string()).unwrap_or_else(|| "NULL".to_string());
    }
    if let Ok(v) = row.try_get::<_, Option<f64>>(idx) {
        return v.map(|x| x.to_string()).unwrap_or_else(|| "NULL".to_string());
    }
    if let Ok(v) = row.try_get::<_, Option<f32>>(idx) {
        return v.map(|x| x.to_string()).unwrap_or_else(|| "NULL".to_string());
    }
    if let Ok(v) = row.try_get::<_, Option<bool>>(idx) {
        return v.map(|x| x.to_string()).unwrap_or_else(|| "NULL".to_string());
    }
    if let Ok(v) = row.try_get::<_, Option<Vec<u8>>>(idx) {
        return v
            .map(|bytes| {
                String::from_utf8(bytes)
                    .unwrap_or_else(|e| format!("<BYTEA {} bytes>", e.as_bytes().len()))
            })
            .unwrap_or_else(|| "NULL".to_string());
    }
    "<unsupported>".to_string()
}

/// 执行PostgreSQL查询
#[tauri::command]
pub fn execute_postgres_query(
    host: String,
    port: u16,
    username: String,
    password: String,
    database: String,
    query: String,
) -> Result<serde_json::Value, String> {
    let mut client = PgClient::connect(
        &format!(
            "host={} port={} user={} password={} dbname={}",
            host, port, username, password, database
        ),
        NoTls,
    )
    .map_err(|e| format!("PostgreSQL连接失败: {}", e))?;

    let stmt = client
        .prepare(query.trim())
        .map_err(|e| format!("SQL准备失败: {}", e))?;

    let columns: Vec<String> = stmt
        .columns()
        .iter()
        .map(|c| c.name().to_string())
        .collect();

    if columns.is_empty() {
        let affected = client
            .execute(&stmt, &[])
            .map_err(|e| format!("SQL执行失败: {}", e))?;
        return Ok(serde_json::json!({
            "columns": ["affected_rows"],
            "rows": [[affected.to_string()]],
            "rowCount": 1,
            "affectedRows": affected,
            "truncated": false
        }));
    }

    let pg_rows = client
        .query(&stmt, &[])
        .map_err(|e| format!("查询执行失败: {}", e))?;

    let truncated = pg_rows.len() > MAX_QUERY_ROWS;
    let mut rows = Vec::with_capacity(pg_rows.len().min(MAX_QUERY_ROWS));
    for row in pg_rows.into_iter().take(MAX_QUERY_ROWS) {
        let mut values = Vec::with_capacity(columns.len());
        for i in 0..columns.len() {
            values.push(read_pg_cell(&row, i));
        }
        rows.push(values);
    }

    let row_count = rows.len();
    Ok(serde_json::json!({
        "columns": columns,
        "rows": rows,
        "rowCount": row_count,
        "truncated": truncated
    }))
}

fn format_sqlite_value(val: ValueRef<'_>) -> String {
    match val {
        ValueRef::Null => "NULL".to_string(),
        ValueRef::Integer(i) => i.to_string(),
        ValueRef::Real(r) => r.to_string(),
        ValueRef::Text(t) => String::from_utf8_lossy(t).into_owned(),
        ValueRef::Blob(b) => format!("<BLOB {} bytes>", b.len()),
    }
}

/// 执行SQLite查询
#[tauri::command]
pub fn execute_sqlite_query(file_path: String, query: String) -> Result<serde_json::Value, String> {
    let conn =
        Connection::open(file_path.trim()).map_err(|e| format!("SQLite连接失败: {}", e))?;

    let mut stmt = conn
        .prepare(query.trim())
        .map_err(|e| format!("SQL准备失败: {}", e))?;

    let col_count = stmt.column_count();
    if col_count == 0 {
        drop(stmt);
        let affected = conn
            .execute(query.trim(), [])
            .map_err(|e| format!("SQL执行失败: {}", e))?;
        return Ok(serde_json::json!({
            "columns": ["affected_rows"],
            "rows": [[affected.to_string()]],
            "rowCount": 1,
            "affectedRows": affected,
            "truncated": false
        }));
    }

    let column_names: Vec<String> = stmt
        .column_names()
        .iter()
        .map(|&s| s.to_string())
        .collect();

    let mut rows = Vec::new();
    let mut truncated = false;
    let mut row_data = stmt
        .query([])
        .map_err(|e| format!("查询执行失败: {}", e))?;

    while let Some(row) = row_data
        .next()
        .map_err(|e| format!("读取行失败: {}", e))?
    {
        if rows.len() >= MAX_QUERY_ROWS {
            truncated = true;
            break;
        }
        let mut values = Vec::with_capacity(col_count);
        for i in 0..col_count {
            let v = row
                .get_ref(i)
                .map(format_sqlite_value)
                .unwrap_or_else(|_| "NULL".to_string());
            values.push(v);
        }
        rows.push(values);
    }

    let row_count = rows.len();
    Ok(serde_json::json!({
        "columns": column_names,
        "rows": rows,
        "rowCount": row_count,
        "truncated": truncated
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sqlite_query_all_types_and_dml() {
        let db_path = std::env::temp_dir().join(format!("tbox_sqlite_test_{}.db", std::process::id()));
        let _ = std::fs::remove_file(&db_path);
        let path_str = db_path.to_string_lossy().to_string();

        execute_sqlite_query(
            path_str.clone(),
            "CREATE TABLE items (id INTEGER PRIMARY KEY, name TEXT, score REAL)".to_string(),
        )
        .unwrap();
        let ins = execute_sqlite_query(
            path_str.clone(),
            "INSERT INTO items (id, name, score) VALUES (1, 'alpha', 9.5)".to_string(),
        )
        .unwrap();
        assert_eq!(ins["affectedRows"], 1);

        let sel = execute_sqlite_query(
            path_str,
            "SELECT id, name, score, NULL AS empty_col FROM items".to_string(),
        )
        .unwrap();
        assert_eq!(sel["rowCount"], 1);
        assert_eq!(sel["rows"][0][0], "1");
        assert_eq!(sel["rows"][0][1], "alpha");
        assert_eq!(sel["rows"][0][2], "9.5");
        assert_eq!(sel["rows"][0][3], "NULL");

        let _ = std::fs::remove_file(&db_path);
    }
}
