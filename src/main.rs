use axum::{
    extract::{DefaultBodyLimit, State},
    http::{header, StatusCode},
    response::{IntoResponse, Response},
    routing::get,
    Json, Router,
};
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    path::PathBuf,
    sync::{Arc, Mutex},
    time::{SystemTime, UNIX_EPOCH},
};

#[derive(Debug, Deserialize, Serialize)]
struct Measurement {
    moisture: f64,
    temperature: f64,
    humidity: f64,
    light: f64,
}

impl Measurement {
    fn valid(&self) -> bool {
        (0.0..=100.0).contains(&self.moisture)
            && (-40.0..=80.0).contains(&self.temperature)
            && (0.0..=100.0).contains(&self.humidity)
            && (0.0..=200000.0).contains(&self.light)
    }
    fn advice(&self) -> Vec<&'static str> {
        let mut a = Vec::new();
        if self.moisture < 30.0 {
            a.push("Water your plant");
        }
        if self.light < 500.0 {
            a.push("Move your plant to a brighter spot");
        }
        if self.temperature > 30.0 {
            a.push("Your plant is too hot");
        }
        if self.temperature < 15.0 {
            a.push("Your plant is too cold");
        }
        if a.is_empty() {
            a.push("Your plant is doing well");
        }
        a
    }
}

type Db = Arc<Mutex<Connection>>;

fn store(db: &Db, m: Measurement) -> Result<Value, Box<dyn std::error::Error + Send + Sync>> {
    let ms = SystemTime::now().duration_since(UNIX_EPOCH)?.as_millis() as u64;
    let advice = m.advice();
    let mut payload = serde_json::to_value(&m)?;
    payload["time"] = json!(ms);
    payload["source"] = json!("sensor");
    let conn = db.lock().map_err(|_| "Database lock poisoned")?;
    conn.execute(
        "INSERT INTO readings(payload) VALUES (?1)",
        params![payload.to_string()],
    )?;
    Ok(json!({"ok":true,"advice":advice}))
}

fn history(db: &Db) -> Result<Vec<Value>, Box<dyn std::error::Error + Send + Sync>> {
    let conn = db.lock().map_err(|_| "Database lock poisoned")?;
    let mut stmt = conn.prepare("SELECT payload FROM readings ORDER BY id DESC LIMIT 100")?;
    let rows = stmt.query_map([], |r| r.get::<_, String>(0))?;
    let mut result = Vec::new();
    for row in rows {
        result.push(serde_json::from_str(&row?)?);
    }
    Ok(result)
}

fn failure() -> Response {
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        Json(json!({"error":"Storage unavailable"})),
    )
        .into_response()
}

async fn read(State(db): State<Db>) -> Response {
    match tokio::task::spawn_blocking(move || history(&db)).await {
        Ok(Ok(rows)) => Json(rows).into_response(),
        _ => failure(),
    }
}

async fn write(State(db): State<Db>, Json(m): Json<Measurement>) -> Response {
    if !m.valid() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({"error":"Invalid reading"})),
        )
            .into_response();
    }
    match tokio::task::spawn_blocking(move || store(&db, m)).await {
        Ok(Ok(result)) => (StatusCode::CREATED, Json(result)).into_response(),
        _ => failure(),
    }
}

fn app(db: Db) -> Router {
    Router::new()
        .route(
            "/",
            get(|| async { axum::response::Html(include_str!("../web/index.html")) }),
        )
        .route(
            "/style.css",
            get(|| async {
                (
                    [(header::CONTENT_TYPE, "text/css; charset=utf-8")],
                    include_str!("../web/style.css"),
                )
            }),
        )
        .route(
            "/app.js",
            get(|| async {
                (
                    [(header::CONTENT_TYPE, "text/javascript; charset=utf-8")],
                    include_str!("../web/app.js"),
                )
            }),
        )
        .route("/api/readings", get(read).post(write))
        .layer(DefaultBodyLimit::max(2048))
        .with_state(db)
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::var_os("PLANT_DB")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("plant.sqlite3"));
    let conn = Connection::open(&path)?;
    conn.execute_batch("PRAGMA journal_mode=WAL; CREATE TABLE IF NOT EXISTS readings (id INTEGER PRIMARY KEY, payload TEXT NOT NULL);")?;
    let listener = tokio::net::TcpListener::bind("0.0.0.0:8000").await?;
    println!("Plant Care: http://localhost:8000");
    axum::serve(listener, app(Arc::new(Mutex::new(conn))))
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample() -> Measurement {
        Measurement {
            moisture: 45.0,
            temperature: 22.0,
            humidity: 55.0,
            light: 800.0,
        }
    }
    #[test]
    fn checks_ranges() {
        let mut m = sample();
        assert!(m.valid());
        m.moisture = -1.0;
        assert!(!m.valid());
        m.moisture = f64::NAN;
        assert!(!m.valid());
    }
    #[test]
    fn stores_and_reads_measurements() {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch("CREATE TABLE readings (id INTEGER PRIMARY KEY, payload TEXT NOT NULL)")
            .unwrap();
        let db = Arc::new(Mutex::new(conn));
        store(&db, sample()).unwrap();
        let rows = history(&db).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["moisture"], 45.0);
    }
    #[test]
    fn recommends_care() {
        let mut m = sample();
        assert_eq!(m.advice(), vec!["Your plant is doing well"]);
        m.moisture = 20.0;
        m.light = 100.0;
        assert_eq!(m.advice().len(), 2);
    }
}
