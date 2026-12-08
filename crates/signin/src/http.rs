//! Loopback HTTP. Status is plain text. Export is redacted JSON Lines.

use crate::clock::Clock;
use crate::error::Error;
use axum::extract::{Query, State};
use axum::http::{header, StatusCode};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{json, Value};
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use tokio::net::TcpListener;
use tokio::sync::Notify;

#[derive(Clone)]
struct App {
    clock: Arc<Mutex<Clock>>,
    stop: Arc<Notify>,
}

pub fn require_loopback(listen: &str) -> Result<SocketAddr, Error> {
    let addr: SocketAddr = listen.parse().map_err(|_| Error::Bad(format!("cannot parse listen address {listen}")))?;
    if !addr.ip().is_loopback() {
        return Err(Error::Refused(format!("refusing to listen on {listen}: not a loopback address")));
    }
    Ok(addr)
}

pub async fn serve(clock: Clock, listen: &str) -> Result<(), Error> {
    let addr = require_loopback(listen)?;
    let stop = Arc::new(Notify::new());
    let app = App { clock: Arc::new(Mutex::new(clock)), stop: stop.clone() };
    let listener = TcpListener::bind(addr).await.map_err(|e| Error::Io(e.to_string()))?;
    let local = listener.local_addr().map_err(|e| Error::Io(e.to_string()))?;
    println!("workshop-signin listening on http://{local}");
    let _ = std::io::Write::flush(&mut std::io::stdout());
    let router = router(app);
    axum::serve(listener, router)
        .with_graceful_shutdown(async move { stop.notified().await })
        .await
        .map_err(|e| Error::Io(e.to_string()))
}

fn router(app: App) -> Router {
    Router::new()
        .route("/status", get(status))
        .route("/export", get(export))
        .route("/v1/sign-in", post(sign_in))
        .route("/v1/sign-out", post(sign_out))
        .route("/v1/register", post(register))
        .route("/v1/start", post(start))
        .route("/v1/stop", post(stop_work))
        .route("/v1/service-stop", post(service_stop))
        .with_state(app)
}

#[derive(Deserialize)]
struct SlotBody {
    request_id: String,
    slot: String,
}

#[derive(Deserialize)]
struct PassBody {
    request_id: String,
    slot: String,
    page: String,
    pass: String,
}

#[derive(Deserialize)]
struct RegisterBody {
    request_id: String,
    slot: String,
    page: String,
    pass: String,
    pack_hash: String,
    branch: String,
    start: String,
}

#[derive(Deserialize)]
struct ExportQuery {
    page: String,
    pass: String,
}

async fn status(State(app): State<App>) -> Result<(StatusCode, [(header::HeaderName, &'static str); 1], String), HttpError> {
    let text = lock(&app)?.status_text()?;
    Ok((StatusCode::OK, [(header::CONTENT_TYPE, "text/plain; charset=utf-8")], text))
}

async fn export(State(app): State<App>, Query(q): Query<ExportQuery>) -> Result<(StatusCode, [(header::HeaderName, &'static str); 1], String), HttpError> {
    let text = lock(&app)?.export_jsonl(&q.page, &q.pass)?;
    Ok((StatusCode::OK, [(header::CONTENT_TYPE, "application/jsonl; charset=utf-8")], text))
}

async fn sign_in(State(app): State<App>, Json(b): Json<SlotBody>) -> Result<Json<Value>, HttpError> {
    Ok(Json(outcome_json(lock(&app)?.sign_in(&b.request_id, &b.slot)?)))
}

async fn sign_out(State(app): State<App>, Json(b): Json<SlotBody>) -> Result<Json<Value>, HttpError> {
    Ok(Json(outcome_json(lock(&app)?.sign_out(&b.request_id, &b.slot)?)))
}

async fn register(State(app): State<App>, Json(b): Json<RegisterBody>) -> Result<Json<Value>, HttpError> {
    Ok(Json(outcome_json(lock(&app)?.register(&b.request_id, &b.slot, &b.page, &b.pass, &b.pack_hash, &b.branch, &b.start)?)))
}

async fn start(State(app): State<App>, Json(b): Json<PassBody>) -> Result<Json<Value>, HttpError> {
    Ok(Json(outcome_json(lock(&app)?.start(&b.request_id, &b.slot, &b.page, &b.pass)?)))
}

async fn stop_work(State(app): State<App>, Json(b): Json<PassBody>) -> Result<Json<Value>, HttpError> {
    Ok(Json(outcome_json(lock(&app)?.stop(&b.request_id, &b.slot, &b.page, &b.pass)?)))
}

async fn service_stop(State(app): State<App>) -> StatusCode {
    let stop = app.stop.clone();
    tokio::spawn(async move {
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        stop.notify_one();
    });
    StatusCode::OK
}

fn lock(app: &App) -> Result<std::sync::MutexGuard<'_, Clock>, Error> {
    app.clock.lock().map_err(|_| Error::Io("clock lock poisoned".into()))
}

fn outcome_json(o: crate::Outcome) -> Value {
    json!({"event_id": o.event_id, "time": o.time, "state": o.state, "replay": o.replay})
}

struct HttpError(Error);

impl From<Error> for HttpError {
    fn from(e: Error) -> Self {
        HttpError(e)
    }
}

impl axum::response::IntoResponse for HttpError {
    fn into_response(self) -> axum::response::Response {
        let (status, error) = match &self.0 {
            Error::Mismatch { field, .. } => (StatusCode::CONFLICT, (*field).to_string()),
            Error::Conflict(_) => (StatusCode::CONFLICT, "conflict".into()),
            Error::Refused(_) => (StatusCode::CONFLICT, "refused".into()),
            Error::Unavailable => (StatusCode::CONFLICT, "unavailable".into()),
            Error::Bad(_) => (StatusCode::BAD_REQUEST, "bad".into()),
            Error::Io(_) => (StatusCode::INTERNAL_SERVER_ERROR, "io".into()),
        };
        let body = Json(json!({"error": error, "detail": self.0.to_string()}));
        (status, body).into_response()
    }
}
