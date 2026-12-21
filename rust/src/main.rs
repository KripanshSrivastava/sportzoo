mod sections;
use axum::{
    Form, Router,
    extract::Request,
    extract::{ConnectInfo, DefaultBodyLimit, Multipart, Path, State},
    http::{HeaderMap, HeaderValue, StatusCode as Code, header},
    middleware::{self, Next},
    response::{Html, IntoResponse, Redirect, Response},
    routing::{get, post},
};
use serde_json::{Value as V, json};
use std::{
    collections::HashMap,
    net::{IpAddr, SocketAddr},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
use tower_http::{
    compression::CompressionLayer,
    services::{ServeDir, ServeFile},
};
use uuid::Uuid;
mod admin;
mod dashboard;
mod feeds;
#[cfg(test)]
mod fixtures;
mod forms;
mod pages;
type Fields = HashMap<String, String>;
type App = Arc<Server>;
type Result<T> = std::result::Result<T, (Code, &'static str)>;
const DOWN: (Code, &str) = (
    Code::SERVICE_UNAVAILABLE,
    "Service unavailable. Please contact us directly.",
);
const BAD: (Code, &str) = (
    Code::BAD_REQUEST,
    "Please check your entries and try again.",
);
const MISS: (Code, &str) = (Code::NOT_FOUND, "Page not found");
struct Server {
    client: reqwest::Client,
    db: String,
    key: String,
    sessions: Mutex<HashMap<String, Instant>>,
    limits: Mutex<HashMap<(IpAddr, u8), (Instant, u32)>>,
}
fn env(k: &str) -> String {
    std::env::var(k).unwrap_or_default()
}
fn esc(s: &str) -> String {
    html_escape::encode_double_quoted_attribute(s).into_owned()
}
fn val<'a>(v: &'a V, k: &str) -> &'a str {
    v[k].as_str().unwrap_or("")
}
fn slug(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 150
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}
impl Server {
    fn configured(&self) -> bool {
        (self.db.starts_with("https://")
            || (cfg!(test) && self.db.starts_with("http://127.0.0.1:")))
            && !self.key.is_empty()
    }
    fn api(&self, method: reqwest::Method, path: &str) -> Result<reqwest::RequestBuilder> {
        if !self.configured() {
            return Err(DOWN);
        }
        let req = self
            .client
            .request(method, format!("{}{path}", self.db))
            .header("apikey", &self.key);
        Ok(if self.key.starts_with("sb_secret_") {
            req
        } else {
            req.bearer_auth(&self.key)
        })
    }
    async fn rows(&self, table: &str, query: &[(&str, String)]) -> Result<Vec<V>> {
        let r = self
            .api(reqwest::Method::GET, &format!("/rest/v1/{table}"))?
            .query(query)
            .send()
            .await
            .map_err(|_| DOWN)?;
        r.error_for_status()
            .map_err(|_| DOWN)?
            .json()
            .await
            .map_err(|_| DOWN)
    }
    async fn write(
        &self,
        table: &str,
        filter: Option<(&str, &str)>,
        body: Option<V>,
    ) -> Result<()> {
        let method = match (filter, body.is_some()) {
            (None, true) => reqwest::Method::POST,
            (Some(_), true) => reqwest::Method::PATCH,
            (Some(_), false) => reqwest::Method::DELETE,
            _ => return Err(BAD),
        };
        let mut req = self.api(method, &format!("/rest/v1/{table}"))?;
        if let Some((key, id)) = filter {
            if id.is_empty() || id.contains(['"', ',', '(', ')', '\\']) {
                return Err(BAD);
            }
            req = req.query(&[(key, format!("eq.{id}"))]);
        }
        if let Some(data) = body {
            req = req.json(&data);
        }
        let r = req.send().await.map_err(|_| DOWN)?;
        if !r.status().is_success() {
            return Err((
                Code::BAD_GATEWAY,
                "Database rejected this change. Check fields and constraints.",
            ));
        }
        Ok(())
    }
}
async fn protect(State(a): State<App>, req: Request, next: Next) -> Response {
    let path = req.uri().path();
    let admin = path.starts_with("/admin") || path.starts_with("/api/admin");
    if req.method() == "POST" {
        let origin = env("SITE_ORIGIN");
        if !origin.is_empty()
            && req.headers().get("origin").and_then(|v| v.to_str().ok()) != Some(origin.as_str())
        {
            return Code::FORBIDDEN.into_response();
        }
        if origin.is_empty()
            && admin
            && path != "/admin/login"
            && req
                .headers()
                .get("sec-fetch-site")
                .and_then(|v| v.to_str().ok())
                != Some("same-origin")
        {
            return Code::FORBIDDEN.into_response();
        }
        if let Some(ConnectInfo(addr)) = req.extensions().get::<ConnectInfo<SocketAddr>>() {
            let mut map = a.limits.lock().unwrap();
            map.retain(|_, (t, _)| t.elapsed().as_secs() < 60);
            let rate = map
                .entry((
                    addr.ip(),
                    if path == "/admin/login" {
                        0
                    } else if admin {
                        1
                    } else {
                        2
                    },
                ))
                .or_insert((Instant::now(), 0));
            rate.1 += 1;
            if rate.1 > if path == "/admin/login" { 6 } else { 30 } {
                return Code::TOO_MANY_REQUESTS.into_response();
            }
        }
    }
    if admin && path != "/admin/login" && !admin::valid(&a, req.headers()) {
        return Redirect::to("/admin/login").into_response();
    }
    let mut res = next.run(req).await;
    let h = res.headers_mut();
    for (k, v) in [
        ("x-content-type-options", "nosniff"),
        ("x-frame-options", "SAMEORIGIN"),
        ("referrer-policy", "strict-origin-when-cross-origin"),
        (
            "permissions-policy",
            "camera=(), microphone=(), geolocation=()",
        ),
        (
            "content-security-policy",
            "script-src 'self' 'wasm-unsafe-eval'; base-uri 'self'; object-src 'none'; frame-ancestors 'self'; form-action 'self'",
        ),
    ] {
        h.insert(k, HeaderValue::from_static(v));
    }
    if admin || env("NEXT_PUBLIC_SITE_ENV") != "production" {
        h.insert(
            "x-robots-tag",
            HeaderValue::from_static("noindex, nofollow"),
        );
    }
    if env("SITE_ORIGIN").starts_with("https://") {
        h.insert(
            "strict-transport-security",
            HeaderValue::from_static("max-age=31536000"),
        );
    }
    if admin {
        h.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    }
    res
}
#[tokio::main]
async fn main() {
    let address: SocketAddr = std::env::var("BIND")
        .unwrap_or("127.0.0.1:8080".into())
        .parse()
        .expect("BIND address");
    if !address.ip().is_loopback() {
        assert!(
            env("SITE_ORIGIN").starts_with("https://"),
            "Set HTTPS SITE_ORIGIN"
        )
    }
    if env("NEXT_PUBLIC_SITE_ENV") == "production" {
        for key in [
            "SUPABASE_URL",
            "SUPABASE_SERVICE_ROLE_KEY",
            "RESEND_API_KEY",
            "RESEND_FROM_EMAIL",
            "LEAD_NOTIFY_EMAIL",
        ] {
            assert!(!env(key).trim().is_empty(), "Missing {key}")
        }
        assert!(
            env("ADMIN_SESSION_SECRET").len() >= 32 && env("ADMIN_PASSWORD").len() >= 12,
            "Check admin secret and password lengths"
        );
        assert!(
            env("SITE_ORIGIN").starts_with("https://"),
            "Set SITE_ORIGIN to the public HTTPS origin"
        );
    }
    let a = Arc::new(Server {
        client: reqwest::Client::builder()
            .timeout(Duration::from_secs(10))
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .unwrap(),
        db: env("SUPABASE_URL").trim_end_matches('/').into(),
        key: env("SUPABASE_SERVICE_ROLE_KEY"),
        sessions: Default::default(),
        limits: Default::default(),
    });
    assert!(
        (a.db.is_empty() && a.key.is_empty()) || a.configured(),
        "Set both Supabase variables with a secure URL"
    );
    let mut app = Router::new()
        .route("/healthz", get(|| async { "ok" }))
        .route("/admin/login", get(dashboard::login).post(admin::signin))
        .route("/admin/logout", post(admin::logout))
        .route("/admin", get(dashboard::dashboard))
        .route(
            "/admin/pages/{key}",
            get(dashboard::builder).post(dashboard::update),
        )
        .route("/admin/{table}", get(admin::table).post(admin::save))
        .route(
            "/admin/media",
            post(admin::upload).layer(DefaultBodyLimit::max(10 * 1024 * 1024)),
        )
        .route("/api/lead", post(forms::lead))
        .route("/api/events/{slug}/register", post(forms::register))
        .route("/blog/rss.xml", get(feeds::rss))
        .route("/sitemap.xml", get(feeds::sitemap))
        .route_service("/og-default", ServeFile::new("assets/og.png"))
        .nest_service("/assets", ServeDir::new("assets"))
        .nest_service("/images", ServeDir::new("assets/images"))
        .route_service("/favicon.ico", ServeFile::new("assets/favicon.ico"));
    for file in ["icon.png", "apple-icon.png", "robots.txt"] {
        app = app.route_service(
            &format!("/{file}"),
            ServeFile::new(format!("assets/{file}")),
        );
    }
    let app = app
        .fallback(get(pages::page))
        .layer(DefaultBodyLimit::max(512 * 1024))
        .layer(CompressionLayer::new())
        .layer(middleware::from_fn_with_state(a.clone(), protect))
        .with_state(a);
    let listener = tokio::net::TcpListener::bind(address).await.unwrap();
    println!("Sportzoo listening on {address}");
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await
    .unwrap();
}
