mod auth;
mod db;
mod media;
#[cfg(test)]
mod tests;

use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, Query, State},
    http::{HeaderMap, StatusCode, header},
    response::{Html, IntoResponse, Redirect, Response},
    routing::{get, post},
};
use serde_json::{Value, json};
use sqlx::{MySqlPool, mysql::MySqlPoolOptions};
use std::{collections::HashMap, env, sync::Arc, time::Duration};
use url::Url;

type Params = HashMap<String, String>;
type Shared = Arc<App>;
type Result<T> = std::result::Result<T, Error>;
type Startup<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const BAD: Error = Error(StatusCode::BAD_REQUEST);
const MISSING: Error = Error(StatusCode::NOT_FOUND);
const DENIED: Error = Error(StatusCode::FORBIDDEN);
const UPSTREAM: Error = Error(StatusCode::BAD_GATEWAY);
#[derive(Debug)]
struct Error(StatusCode);
impl From<sqlx::Error> for Error {
    fn from(err: sqlx::Error) -> Self {
        // Do not expose SQL, credentials or user data in error responses or logs.
        eprintln!(
            "Database operation failed ({:?})",
            std::mem::discriminant(&err)
        );
        Self(StatusCode::INTERNAL_SERVER_ERROR)
    }
}
impl IntoResponse for Error {
    fn into_response(self) -> Response {
        let reason = self.0.canonical_reason().unwrap_or("Error");
        (
            self.0,
            [(header::CACHE_CONTROL, "private, no-store")],
            Json(json!({"error":reason})),
        )
            .into_response()
    }
}

struct App {
    db: MySqlPool,
    http: reqwest::Client,
    site: Url,
    steam_key: String,
    sessions: auth::Sessions,
    media: media::Media,
    index: String,
}
fn config(name: &str, fallback: &str) -> String {
    env::var(name).unwrap_or_else(|_| fallback.to_owned())
}
fn public_url(raw: &str) -> Startup<Url> {
    let url = Url::parse(raw)?;
    let local = matches!(url.host_str(), Some("localhost" | "127.0.0.1" | "[::1]"));
    if !(url.scheme() == "https" || local && url.scheme() == "http")
        || url.host().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
        || !url
            .path()
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"/._-".contains(&b))
    {
        return Err(
            "Use an HTTPS URL with no credentials, query or fragment (HTTP only on localhost)"
                .into(),
        );
    }
    Ok(url)
}
fn client() -> Startup<reqwest::Client> {
    Ok(reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(4))
        .timeout(Duration::from_secs(12))
        .redirect(reqwest::redirect::Policy::none())
        .user_agent("WeaponPaints-RS/2.0")
        .build()?)
}

#[tokio::main]
async fn main() -> Startup<()> {
    if std::path::Path::new(".env").exists() {
        dotenvy::from_filename(".env").map_err(|_| "Invalid .env file")?;
    }
    let http = client()?;
    let media = media::Media::load()?;
    let args = env::args().skip(1).collect::<Vec<_>>();
    if !args.is_empty() {
        return media.cli(&http, &args).await;
    }
    let site = public_url(&format!(
        "{}/",
        config("PUBLIC_URL", "http://127.0.0.1:8080").trim_end_matches('/')
    ))?;
    let cdn = config("WP_IMAGE_CDN", "");
    if !cdn.is_empty() && public_url(&cdn)?.scheme() != "https" {
        return Err("WP_IMAGE_CDN requires HTTPS".into());
    }
    let index = include_str!("../index.html").replace("__WP_CDN__", cdn.trim_end_matches('/'));
    let db = MySqlPoolOptions::new()
        .max_connections(10)
        .acquire_timeout(Duration::from_secs(5))
        .connect(&env::var("DATABASE_URL").map_err(|_| "Set DATABASE_URL")?)
        .await
        .map_err(|_| "Cannot connect to MySQL. Check DATABASE_URL")?;
    db::check_schema(&db)
        .await
        .map_err(|_| "Incompatible WeaponPaints tables. Check schema and unique indexes")?;
    let state = Arc::new(App {
        db,
        http,
        site,
        steam_key: config("STEAM_API_KEY", ""),
        sessions: Default::default(),
        media,
        index,
    });
    let addr = config("BIND_ADDR", "127.0.0.1:8080");
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    println!(
        "WeaponPaints listening on {addr}, public URL {}",
        state.site
    );
    axum::serve(listener, router(state))
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await?;
    Ok(())
}

fn router(app: Shared) -> Router {
    let routes = Router::new()
        .route("/", get(index))
        .route("/login", get(auth::login))
        .route("/login.php", get(auth::login))
        .route("/logout", post(auth::logout))
        .route("/logout.php", post(auth::logout))
        .route("/api/", get(fetch).post(save))
        .route("/api", get(fetch).post(save))
        .route("/image.php", get(media::image))
        .route("/healthz", get(health))
        .fallback(media::asset)
        .layer(DefaultBodyLimit::max(16 * 1024))
        .layer(axum::middleware::from_fn(security_headers))
        .with_state(app.clone());
    let prefix = app.site.path().trim_end_matches('/');
    if prefix.is_empty() {
        routes
    } else {
        let dest = app.site.path().to_owned();
        Router::new()
            .route(
                prefix,
                get(move || async move { Redirect::permanent(&dest) }),
            )
            .nest(&format!("{prefix}/"), routes)
    }
}
async fn health(State(app): State<Shared>) -> Result<&'static str> {
    sqlx::query("SELECT 1").execute(&app.db).await?;
    Ok("ok")
}
async fn index(State(app): State<Shared>) -> Html<String> {
    Html(app.index.clone())
}
async fn security_headers(req: axum::extract::Request, next: axum::middleware::Next) -> Response {
    let mut res = next.run(req).await;
    let headers = res.headers_mut();
    headers
        .entry(header::CACHE_CONTROL)
        .or_insert("private, no-store".parse().unwrap());
    headers.insert(header::X_CONTENT_TYPE_OPTIONS, "nosniff".parse().unwrap());
    headers.insert(header::X_FRAME_OPTIONS, "DENY".parse().unwrap());
    headers.insert(header::REFERRER_POLICY, "no-referrer".parse().unwrap());
    res
}
async fn fetch(
    State(app): State<Shared>,
    Query(q): Query<Params>,
    h: HeaderMap,
) -> Result<Response> {
    match q.get("action").map(String::as_str) {
        Some("check") => {
            let player = app.sessions.player(&h);
            Ok(Json(db::read(&app.db, player.as_ref()).await?).into_response())
        }
        Some(action) => media::catalog(&app, action, &q, &h).await,
        None => Err(BAD),
    }
}
fn same_origin(app: &App, h: &HeaderMap) -> Result<()> {
    if h.get("sec-fetch-site").is_some_and(|v| v != "same-origin")
        || h.get(header::ORIGIN)
            .is_some_and(|v| v != app.site.origin().ascii_serialization().as_str())
    {
        return Err(DENIED);
    }
    Ok(())
}
async fn save(
    State(app): State<Shared>,
    Query(q): Query<Params>,
    h: HeaderMap,
    Json(input): Json<Value>,
) -> Result<Json<Value>> {
    same_origin(&app, &h)?;
    let player = app
        .sessions
        .player(&h)
        .ok_or(Error(StatusCode::UNAUTHORIZED))?;
    db::write(&app.db, &player.id, q.get("action").ok_or(BAD)?, &input).await?;
    Ok(Json(json!({"ok":true})))
}
