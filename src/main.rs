use axum::{
    extract::{DefaultBodyLimit, State},
    http::{header, StatusCode},
    response::{IntoResponse, Response},
    routing::get,
    Json, Router,
};
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::{
    sync::{Arc, Mutex},
    time::{SystemTime, UNIX_EPOCH},
};
type Db = Arc<Mutex<Connection>>;

#[derive(Clone, Serialize, Deserialize)]
struct Reading {
    temperature: f64,
    humidity: f64,
    co2: u32,
    light: f64,
}
#[derive(Serialize, Deserialize)]
struct Record {
    #[serde(flatten)]
    reading: Reading,
    time: u64,
}
impl Reading {
    fn valid(&self) -> bool {
        (-40.0..=85.0).contains(&self.temperature)
            && (0.0..=100.0).contains(&self.humidity)
            && (0.0..=200000.0).contains(&self.light)
            && self.co2 <= 40000
    }
}
fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}
fn failure() -> Response {
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        Json(json!({"error":"Storage unavailable"})),
    )
        .into_response()
}
async fn read(State(db): State<Db>) -> Response {
    match tokio::task::spawn_blocking(move || -> rusqlite::Result<Vec<Record>> {
        let c = db.lock().map_err(|_| rusqlite::Error::InvalidQuery)?;
        let mut stmt =
            c.prepare_cached("SELECT payload FROM readings ORDER BY id DESC LIMIT 240")?;
        let rows = stmt.query_map([], |r| r.get::<_, String>(0))?;
        let mut out = Vec::new();
        for row in rows {
            out.push(serde_json::from_str(&row?).map_err(|_| rusqlite::Error::InvalidQuery)?);
        }
        Ok(out)
    })
    .await
    {
        Ok(Ok(rows)) => Json(rows).into_response(),
        _ => failure(),
    }
}
async fn write(State(db): State<Db>, Json(reading): Json<Reading>) -> Response {
    if !reading.valid() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({"error":"Invalid reading"})),
        )
            .into_response();
    }
    let record = Record {
        reading,
        time: now(),
    };
    let payload = serde_json::to_string(&record).unwrap_or_default();
    match tokio::task::spawn_blocking(move || {
        let c = db.lock().map_err(|_| rusqlite::Error::InvalidQuery)?;
        c.execute(
            "INSERT INTO readings(payload) VALUES (?1)",
            params![payload],
        )
    })
    .await
    {
        Ok(Ok(_)) => (StatusCode::CREATED, Json(json!({"ok":true}))).into_response(),
        _ => failure(),
    }
}
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let c = Connection::open(
        std::env::var_os("ROOMSENSE_DB").unwrap_or_else(|| "roomsense.sqlite3".into()),
    )?;
    c.execute_batch("PRAGMA journal_mode=WAL; CREATE TABLE IF NOT EXISTS readings(id INTEGER PRIMARY KEY,payload TEXT NOT NULL);")?;
    let app = Router::new()
        .route(
            "/",
            get(|| async { axum::response::Html(include_str!("../web/index.html")) }),
        )
        .route(
            "/app.css",
            get(|| async {
                (
                    [(header::CONTENT_TYPE, "text/css")],
                    include_str!("../web/app.css"),
                )
            }),
        )
        .route(
            "/app.js",
            get(|| async {
                (
                    [(header::CONTENT_TYPE, "text/javascript")],
                    include_str!("../web/app.js"),
                )
            }),
        )
        .route("/api/readings", get(read).post(write))
        .layer(DefaultBodyLimit::max(2048))
        .with_state(Arc::new(Mutex::new(c)));
    let addr = std::env::var("ROOMSENSE_ADDR").unwrap_or_else(|_| "0.0.0.0:8083".into());
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    println!(
        "RoomSense: http://localhost:{}",
        listener.local_addr()?.port()
    );
    axum::serve(listener, app)
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await?;
    Ok(())
}
