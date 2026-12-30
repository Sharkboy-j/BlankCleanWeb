use crate::{BRIDGE, Host, State, api, keychain, password::Password, privacy};
use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, Path, State as Shared},
    http::{HeaderMap, StatusCode, header},
    response::{Html, IntoResponse, Response},
    routing::{get, post},
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    fs, io,
    path::PathBuf,
    sync::{Arc, LazyLock, Mutex},
    time::{Duration, Instant},
};
use subtle::ConstantTimeEq;
use tokio::sync::Mutex as AsyncMutex;
use tower_http::{compression::CompressionLayer, services::ServeDir};

const AUTH: &str = "__Host-blankclean";
const LIFETIME: Duration = Duration::from_secs(86400 * 14);
const TAB_IDLE: Duration = Duration::from_secs(1800);
type Server = Arc<Service>;

#[derive(Default)]
struct MapRefresh {
    started: Option<Instant>,
    pending: Option<(String, Instant, crate::Result<Value>)>,
}

struct Page {
    owner: String,
    host: Host,
    last: Instant,
    away: Option<(String, String, Option<Instant>)>,
    maps: Arc<AsyncMutex<MapRefresh>>,
    hidden: Option<Arc<()>>,
    last_poll: Instant,
}
#[derive(Default)]
struct Clients {
    sessions: HashMap<String, Instant>,
    pages: HashMap<String, Page>,
    failures: Vec<Instant>,
}
struct Service {
    password: Mutex<Password>,
    min_password_length: usize,
    clients: Mutex<Clients>,
    gate: Arc<Mutex<privacy::Gate>>,
    // Only one tab can hold the remote control at a time.
    remote: AsyncMutex<Option<(String, String, Instant)>>,
    page: String,
    login: String,
}
fn random_id() -> String {
    hex::encode(rand::random::<[u8; 32]>())
}
fn owner(headers: &HeaderMap, clients: &Clients) -> Option<String> {
    let id = headers
        .get(header::COOKIE)?
        .to_str()
        .ok()?
        .split(';')
        .filter_map(|s| s.trim().split_once('='))
        .find(|(k, _)| *k == AUTH)?
        .1;
    (clients.sessions.get(id)?.elapsed() < LIFETIME).then(|| id.to_owned())
}
fn accepted(headers: &HeaderMap) -> bool {
    headers.get("x-blankclean").is_some_and(|v| v == "1")
        && headers
            .get("sec-fetch-site")
            .is_none_or(|v| v == "same-origin")
}
fn auth_cookie(id: &str, seconds: u64) -> Response {
    (
        [(
            header::SET_COOKIE,
            format!("{AUTH}={id}; HttpOnly; Secure; SameSite=Strict; Path=/; Max-Age={seconds}"),
        )],
        Json(json!({"ok":true})),
    )
        .into_response()
}
#[derive(Deserialize)]
struct LoginRequest {
    key: String,
}
#[derive(Deserialize)]
struct ChangePassword {
    current: String,
    password: String,
}

async fn login(
    Shared(server): Shared<Server>,
    headers: HeaderMap,
    Json(body): Json<LoginRequest>,
) -> Response {
    authenticate(server, headers, body.key, None).await
}

async fn change_password(
    Shared(server): Shared<Server>,
    headers: HeaderMap,
    Json(body): Json<ChangePassword>,
) -> Response {
    if body.password.chars().count() < server.min_password_length
        || body.password.encode_utf16().count() > 128
        || body.password.contains(['\r', '\n'])
    {
        return StatusCode::BAD_REQUEST.into_response();
    }
    authenticate(server, headers, body.current, Some(body.password)).await
}

async fn authenticate(
    server: Server,
    headers: HeaderMap,
    current: String,
    replacement: Option<String>,
) -> Response {
    if accepted(&headers) == false {
        return StatusCode::FORBIDDEN.into_response();
    }
    // Serialize password checks and updates without blocking robot polling.
    tokio::task::spawn_blocking(move || {
        let Ok(mut password) = server.password.try_lock() else {
            return StatusCode::TOO_MANY_REQUESTS.into_response();
        };
        {
            let mut clients = server.clients.lock().unwrap();
            if replacement.is_some() && owner(&headers, &clients).is_none() {
                return StatusCode::UNAUTHORIZED.into_response();
            }
            clients.failures.retain(|t| t.elapsed().as_secs() < 60);
            if clients.failures.len() >= 12 {
                return StatusCode::TOO_MANY_REQUESTS.into_response();
            }
        }
        match password.verify(&current) {
            Ok(true) => {}
            Ok(false) => {
                server.clients.lock().unwrap().failures.push(Instant::now());
                return if replacement.is_some() {
                    StatusCode::FORBIDDEN.into_response()
                } else {
                    StatusCode::UNAUTHORIZED.into_response()
                };
            }
            Err(_) => return StatusCode::INTERNAL_SERVER_ERROR.into_response(),
        }
        if let Some(new_password) = replacement {
            if current == new_password {
                return StatusCode::CONFLICT.into_response();
            }
            if password.replace(&new_password).is_err() {
                return StatusCode::INTERNAL_SERVER_ERROR.into_response();
            }
            let mut clients = server.clients.lock().unwrap();
            clients.sessions.clear();
            clients.failures.clear();
            for page in clients.pages.values_mut() {
                page.away = None;
            }
            return auth_cookie("", 0);
        }
        let id = random_id();
        server
            .clients
            .lock()
            .unwrap()
            .sessions
            .insert(id.clone(), Instant::now());
        auth_cookie(&id, LIFETIME.as_secs())
    })
    .await
    .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
}

async fn logout(Shared(server): Shared<Server>, headers: HeaderMap) -> Response {
    if accepted(&headers) == false {
        return StatusCode::FORBIDDEN.into_response();
    }
    let mut clients = server.clients.lock().unwrap();
    if let Some(id) = owner(&headers, &clients) {
        clients.sessions.remove(&id);
    }
    auth_cookie("", 0)
}
async fn index(Shared(server): Shared<Server>, headers: HeaderMap) -> Response {
    let id = random_id();
    {
        let mut clients = server.clients.lock().unwrap();
        let Some(owner) = owner(&headers, &clients) else {
            return Html(server.login.clone()).into_response();
        };
        if clients.pages.len() >= 48 {
            return StatusCode::TOO_MANY_REQUESTS.into_response();
        }
        let host = Arc::new(State {
            gate: server.gate.clone(),
            ..State::default()
        });
        clients.pages.insert(
            id.clone(),
            Page {
                owner,
                host,
                last: Instant::now(),
                away: None,
                maps: Arc::default(),
                hidden: None,
                last_poll: Instant::now(),
            },
        );
    }
    let robots = keychain::directory();
    let payload = hex::encode(json!({
        "id": id, "robots": robots, "minPasswordLength": server.min_password_length
    }).to_string());
    Html(server.page.replace("BLANKCLEAN_DATA", &payload)).into_response()
}

async fn away(Shared(server): Shared<Server>, headers: HeaderMap) -> StatusCode {
    let Some(token) = headers
        .get(header::AUTHORIZATION)
        .and_then(|h| h.to_str().ok())
        .and_then(|h| h.strip_prefix("Bearer "))
    else {
        return StatusCode::UNAUTHORIZED;
    };
    let mut clients = server.clients.lock().unwrap();
    for page in clients.pages.values_mut() {
        if let Some((key, _, signal)) = &mut page.away
            && bool::from(key.as_bytes().ct_eq(token.as_bytes()))
            && page.last.elapsed().as_secs() < 90
        {
            *signal = Some(Instant::now());
            return StatusCode::ACCEPTED;
        }
    }
    StatusCode::FORBIDDEN
}

// Сервер читает интервал из того же каталога, что и интерфейс, независимо от настроек вкладки.
fn map_interval(model: &str) -> Option<Duration> {
    #[derive(Deserialize)]
    struct Timing {
        #[serde(rename = "mapIntervalMs")]
        interval: Option<u64>,
    }
    static INTERVALS: LazyLock<HashMap<String, Timing>> = LazyLock::new(|| {
        serde_json::from_str(include_str!(concat!(env!("BC_DESKTOP_SRC"), "/models.json")))
            .expect("compiled vacuum registry")
    });
    INTERVALS
        .get(model)?
        .interval
        .filter(|ms| *ms > 0)
        .map(Duration::from_millis)
}

// The server fetches the map when the browser throttles a hidden tab.
// The same lock prevents a manual refresh from starting a second CloudBridge process.
async fn background_maps(
    server: Server,
    tab: String,
    host: Host,
    unit: String,
    hidden: std::sync::Weak<()>,
) {
    let current = host.clone();
    let target = unit.clone();
    let interval = crate::task(move || {
        let guard = crate::lock(&current.robot)?;
        let robot = guard.as_ref().ok_or(crate::EXPIRED)?;
        crate::require_unit(robot, &target)?;
        Ok(map_interval(&robot.model))
    })
    .await;
    let Ok(Some(interval)) = interval else {
        return;
    };
    loop {
        let (maps, poll) = {
            let clients = server.clients.lock().unwrap();
            let Some(page) = clients.pages.get(&tab) else {
                return;
            };
            if hidden.upgrade().is_none()
                || page.last.elapsed() >= TAB_IDLE
                || clients.sessions.contains_key(&page.owner) == false
            {
                return;
            }
            (page.maps.clone(), page.last_poll.elapsed().as_secs() >= 10)
        };
        let mut map = maps.lock().await;
        if let Some(wait) = map.started.and_then(|at| interval.checked_sub(at.elapsed())) {
            drop(map);
            tokio::time::sleep(wait).await;
            continue;
        }
        if hidden.upgrade().is_none() {
            return;
        }
        let started = Instant::now();
        let current = host.clone();
        let target = unit.clone();
        let cleaning = crate::task(move || {
            let mut guard = crate::lock(&current.robot)?;
            let robot = guard.as_mut().ok_or(crate::EXPIRED)?;
            crate::require_unit(robot, &target)?;
            if robot.map_enabled == false {
                return Ok(false);
            }
            if poll {
                robot.poll()?;
            }
            Ok(matches!(robot.status, 4 | 16 | 17))
        })
        .await;
        if hidden.upgrade().is_none() {
            return;
        }
        if matches!(cleaning, Ok(true)) {
            map.started = Some(started);
            let result = crate::fetch_map(host.clone(), unit.clone()).await;
            map.pending = Some((unit.clone(), Instant::now() + interval, result));
        } else {
            drop(map);
            tokio::time::sleep(interval).await;
        }
    }
}

async fn invoke(
    Shared(server): Shared<Server>,
    Path(name): Path<String>,
    headers: HeaderMap,
    Json(args): Json<Value>,
) -> Response {
    if accepted(&headers) == false {
        return StatusCode::FORBIDDEN.into_response();
    }
    let tab = headers
        .get("x-blankclean-tab")
        .and_then(|t| t.to_str().ok())
        .unwrap_or_default();
    let mut map_refresh = None;
    let host = {
        let mut clients = server.clients.lock().unwrap();
        let Some(owner) = owner(&headers, &clients) else {
            return StatusCode::UNAUTHORIZED.into_response();
        };
        let Some(page) = clients.pages.get_mut(tab).filter(|p| p.owner == owner) else {
            return StatusCode::GONE.into_response();
        };
        page.last = Instant::now();
        if matches!(name.as_str(), "pair" | "map_access" | "xiaomi_mode")
            || (name == "device" && args["op"] == "disconnect")
        {
            page.hidden = None;
            page.maps = Arc::default();
        }
        match name.as_str() {
            "map_background" => {
                page.hidden = None;
                if let Some(unit) = args["unit"].as_str() {
                    let hidden = Arc::new(());
                    tokio::spawn(background_maps(
                        server.clone(),
                        tab.to_owned(),
                        page.host.clone(),
                        unit.to_owned(),
                        Arc::downgrade(&hidden),
                    ));
                    page.hidden = Some(hidden);
                }
                return Json(Value::Null).into_response();
            }
            "fetch_map" if args["hidden"].is_boolean() => {
                if args["hidden"] != true {
                    page.hidden = None;
                }
                map_refresh = Some(page.maps.clone());
                page.host.clone()
            }
            "device" if args["op"] == "poll" => {
                page.last_poll = Instant::now();
                page.host.clone()
            }
            "leave" => {
                page.hidden = None;
                page.last -= TAB_IDLE;
                return Json(Value::Null).into_response();
            }
            "away_key" => {
                if args["enabled"] == true && let Some(unit) = args["unit"].as_str() {
                    let key = random_id();
                    page.away = Some((key.clone(), unit.to_owned(), None));
                    return Json(json!(key)).into_response();
                }
                page.away = None;
                return Json(Value::Null).into_response();
            }
            "heartbeat" => {
                let signal = page
                    .away
                    .as_mut()
                    .and_then(|(_, _, s)| s.take())
                    .is_some_and(|at| at.elapsed().as_secs() < 30);
                // Cloud control has no local Robot instance, so the tab holds the control lease.
                let remote = server.remote.try_lock().ok().and_then(|lease| {
                    let Some((id, unit, _)) = lease.as_ref() else { return Some(false) };
                    if id != tab {
                        return Some(false);
                    }
                    if crate::vendor::valid_unit(unit) {
                        return Some(true);
                    }
                    page.host.robot.try_lock().ok()
                        .map(|r| r.as_ref().is_some_and(|robot| robot.remote))
                });
                let blocked = page.host.gate.try_lock().ok().map(|gate| gate.blocked);
                return Json(json!({"away":signal,"remote":remote,"blocked":blocked}))
                    .into_response();
            }
            "pair" => {
                // Ключ AWAY остаётся действительным только для того же сохранённого робота.
                if let Some((_, unit, signal)) = &mut page.away
                    && args["method"] == "saved" && args["slot"].as_str() == Some(unit.as_str())
                {
                    *signal = None;
                } else {
                    page.away = None;
                }
                page.host.clone()
            }
            _ => page.host.clone(),
        }
    };
    let result = if let Some(maps) = map_refresh {
        let mut map = maps.lock().await;
        if let Some((unit, expires, pending)) = map.pending.take()
            && args["unit"] == unit
            && Instant::now() < expires
        {
            pending
        } else {
            map.started = Some(Instant::now());
            api::dispatch(host, &name, args).await
        }
    } else if name == "pair" {
        let lease = server.remote.lock().await;
        if lease.as_ref().is_some_and(|(id, _, _)| id == tab) {
            return Json(json!({"error":"Сначала выйдите из пульта."})).into_response();
        }
        drop(lease);
        api::dispatch(host, &name, args).await
    } else if name == "cloud_privacy" && args["blocked"] == true {
        let mut lease = server.remote.lock().await;
        if let Some((id, unit, _)) = lease.as_ref()
            && crate::vendor::valid_unit(unit)
        {
            let owner = server.clients.lock().unwrap().pages.get(id).map(|p| p.host.clone());
            if let Some(owner) = owner {
                let _ = crate::device(owner, unit.clone(), "exit".into(), 0, vec![], None).await;
            }
            *lease = None;
        }
        let result = api::dispatch(host.clone(), &name, args).await;
        drop(lease);
        if result.is_ok() {
            let peers: Vec<_> = server
                .clients
                .lock()
                .unwrap()
                .pages
                .values_mut()
                .filter_map(|page| {
                    page.hidden = None;
                    page.maps = Arc::default();
                    (Arc::ptr_eq(&page.host, &host) == false).then(|| page.host.clone())
                })
                .collect();
            for peer in peers {
                let _ = privacy::disable_cloud(peer).await;
            }
        }
        result
    } else if name == "device"
        && matches!(
            args["op"].as_str(),
            Some("enter" | "exit" | "forward" | "left" | "right" | "disconnect")
        )
    {
        let mut lease = server.remote.lock().await;
        let op = args["op"].as_str().unwrap_or_default();
        let unit = args["unit"].as_str().unwrap_or_default().to_owned();
        if lease
            .as_ref()
            .is_some_and(|(id, bot, _)| id != tab && (bot == &unit || op == "enter"))
        {
            return Json(json!({"error":"Пульт занят в другой вкладке."})).into_response();
        }
        if matches!(op, "forward" | "left" | "right")
            && lease
                .as_ref()
                .is_none_or(|(id, bot, _)| id != tab || bot != &unit)
        {
            return Json(json!({"error":"Включите пульт заново."})).into_response();
        }
        let result = api::dispatch(host, &name, args.clone()).await;
        if result.is_ok() {
            if matches!(op, "exit" | "disconnect") {
                if lease.as_ref().is_some_and(|(id, _, _)| id == tab) {
                    *lease = None;
                }
            } else {
                *lease = Some((tab.to_owned(), unit, Instant::now()));
            }
        }
        result
    } else {
        if matches!(
            name.as_str(),
            "device" | "clean_zone" | "deerma_tool" | "roborock_tool" | "xiaomi_mode"
        ) && (name != "device" || args["op"] != "poll")
            && server
                .remote
                .lock()
                .await
                .as_ref()
                .is_some_and(|(id, bot, _)| {
                    id != tab && args["unit"].as_str() == Some(bot.as_str())
                })
        {
            return Json(json!({"error":"Пульт занят в другой вкладке."})).into_response();
        }
        api::dispatch(host, &name, args).await
    };
    match result {
        Ok(reply) => Json(reply).into_response(),
        Err(error) => Json(json!({"error":error})).into_response(),
    }
}

async fn reap(server: Server) {
    loop {
        tokio::time::sleep(Duration::from_secs(2)).await;
        let mut lease = server.remote.lock().await;
        let (expired, release) = {
            let mut clients = server.clients.lock().unwrap();
            clients.sessions.retain(|_, at| at.elapsed() < LIFETIME);
            let expired: Vec<_> = clients
                .pages
                .iter()
                .filter(|(_, page)| {
                    page.last.elapsed() >= TAB_IDLE
                        || clients.sessions.contains_key(&page.owner) == false
                })
                .map(|(id, _)| id.clone())
                .collect();
            let release = lease.as_ref().and_then(|(id, unit, at)| {
                let page = clients.pages.get(id)?;
                (expired.contains(id) || at.elapsed().as_secs() >= 45)
                    .then(|| (page.host.clone(), unit.clone()))
            });
            let dead: Vec<_> = expired
                .iter()
                .filter_map(|id| clients.pages.remove(id))
                .collect();
            (dead, release)
        };
        if let Some((host, unit)) = release {
            let _ = crate::device(host, unit, "exit".into(), 0, vec![], None).await;
            *lease = None;
        }
        drop(lease);
        if expired.is_empty() == false {
            tokio::task::spawn_blocking(move || drop(expired));
        }
    }
}

async fn shutdown(server: Server) {
    let mut term =
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()).unwrap();
    tokio::select! { _ = term.recv() => (), _ = tokio::signal::ctrl_c() => () }
    let mut lease = server.remote.lock().await;
    if let Some((tab, unit, _)) = lease.take() {
        let host = server
            .clients
            .lock()
            .unwrap()
            .pages
            .get(&tab)
            .map(|p| p.host.clone());
        if let Some(host) = host {
            let _ = crate::device(host, unit, "exit".into(), 0, vec![], None).await;
        }
    }
    drop(lease);
    server.gate.lock().unwrap().stop_all();
    // После остановки процесса таймер выхода из BIT уже не сработает.
    let hosts: Vec<_> = server
        .clients
        .lock()
        .unwrap()
        .pages
        .values()
        .map(|page| page.host.clone())
        .collect();
    let _ = tokio::task::spawn_blocking(move || {
        let mut handled = std::collections::HashSet::new();
        for host in hosts {
            if let Ok(mut current) = host.robot.lock()
                && let Some(robot) = current.as_mut()
                && robot.bit_active()
                && handled.insert(robot.did)
            {
                let _ = robot.deerma_tool("quitBitMode", &json!({"confirmed": true}));
            }
        }
    })
    .await;
}

pub async fn serve() -> io::Result<()> {
    let min_password_length = std::env::var("BC_MIN_PASSWORD_LENGTH")
        .unwrap_or_else(|_| "15".into())
        .parse::<usize>()
        .ok()
        .filter(|n| (1..=128).contains(n))
        .ok_or_else(|| io::Error::other("BC_MIN_PASSWORD_LENGTH must be between 1 and 128"))?;
    let password = Mutex::new(Password::load()?);
    keychain::init(PathBuf::from("storage/robots"), &fs::read("private/vault")?)?;
    let mut gate = privacy::Gate::default();
    gate.init(PathBuf::from("storage/local-only"));
    BRIDGE.set(fs::canonicalize("CloudBridge")?).unwrap();
    let page = fs::read_to_string("ui/index.html")?
        .replace("initial-scale=1", "initial-scale=1,viewport-fit=cover")
        .replace(
            "<head>",
            r##"<head>
    <link rel="manifest" href="/manifest.webmanifest">
    <link rel="apple-touch-icon" href="/web/icon.png">
    <meta name="theme-color" content="#136ff1">
    <script defer src="/web/client.js" data-boot="BLANKCLEAN_DATA"></script>
    <script defer src="/web/integrations.js"></script>"##,
        )
        .replace(
            "</head>",
            r#"<link rel="stylesheet" href="/web/integrations.css">
    <link rel="stylesheet" href="/web/mobile.css">
    <script defer src="/web/settings.js"></script>
    <script defer src="/web/mobile.js"></script>
  </head>"#,
        );
    let server = Arc::new(Service {
        password,
        min_password_length,
        page,
        login: fs::read_to_string("public/login.html")?,
        clients: Mutex::default(),
        gate: Arc::new(Mutex::new(gate)),
        remote: AsyncMutex::new(None),
    });
    let app = Router::new()
        .route("/", get(index))
        .route("/index.html", get(index))
        .route("/login", post(login))
        .route("/password", post(change_password))
        .route("/logout", post(logout))
        .route("/away", post(away))
        .route("/api/{name}", post(invoke))
        .route_service(
            "/sw.js",
            tower_http::services::ServeFile::new("public/sw.js"),
        )
        .route_service(
            "/manifest.webmanifest",
            tower_http::services::ServeFile::new("public/manifest.webmanifest"),
        )
        .nest_service("/web", ServeDir::new("public"))
        .fallback_service(ServeDir::new("ui").append_index_html_on_directories(false))
        .layer(DefaultBodyLimit::max(64 * 1024))
        .layer(CompressionLayer::new())
        .with_state(server.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:18765").await?;
    tokio::spawn(reap(server.clone()));
    eprintln!("BlankClean Web listening on {}", listener.local_addr()?);
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown(server))
        .await
}
