mod auth;
mod mail;
mod settings;
mod state;

use axum::{
  middleware,
  http::StatusCode,
  response::{IntoResponse, Html},
  routing::get,
  Router,
};
use std::{collections::HashSet, env, fs, net::SocketAddr, sync::Arc, time::Instant};
use tower_http::services::ServeDir;
use tokio::sync::Mutex;

#[derive(Clone)]
pub struct AppState {
  pub checklist: mail::SharedChecklist,
  pub sessions: Arc<Mutex<HashSet<String>>>,
  pub fails: Arc<Mutex<(u32, Instant)>>,
  pub pin_hash: Arc<String>,
}

#[tokio::main]
async fn main() {
  dotenvy::dotenv().ok();

  let args: Vec<String> = env::args().collect();
  if args.get(1).map(|s| s.as_str()) == Some("hash") {
    println!("{}", auth::hash_pin(args.get(2).expect("usage: cargo run -- hash YOURPIN")));
    return;
  }

    fs::create_dir_all("data/seed").ok();
  let pin_hash = env::var("APP_PIN_HASH")
    .expect("APP_PIN_HASH missing. Run: cargo run -- hash YOURPIN");

  let app_state = AppState {
    checklist: Arc::new(Mutex::new(mail::load_checklist_from_file())),
    sessions: Arc::new(Mutex::new(HashSet::new())),
    fails: Arc::new(Mutex::new((0, Instant::now()))),
    pin_hash: Arc::new(pin_hash),
  };

  let mail_checklist = Arc::clone(&app_state.checklist);
  tokio::spawn(async move {
    loop {
      match mail::run_mail_listener(Arc::clone(&mail_checklist)).await {
        Ok(()) => break,
        Err(e) => {
            println!("[MAIL DAEMON ERROR] {}. Restart in 10s", e);
            tokio::time::sleep(std::time::Duration::from_secs(10)).await;
        }
      }
    }
  });

  let protected = Router::new()
    .route("/app", get(serve_app))
    .route("/api/state/:module", get(state::get_state).put(state::put_state))
    .route("/api/settings", get(settings::get_settings).put(settings::put_settings))
    .route("/api/mail-checklist", get(mail::get_checklist).post(mail::update_checklist))
    .route_layer(middleware::from_fn_with_state(app_state.clone(), auth::require_auth));

  let app = Router::new()
    .route("/", get(serve_index))
    .route("/login", get(serve_login).post(auth::login_handler))
    .nest_service("/css", ServeDir::new("../css"))
    .nest_service("/js", ServeDir::new("../js"))
    .nest_service("/assets", ServeDir::new("../assets"))
    .merge(protected)
    .with_state(app_state);

  let addr = SocketAddr::from(([0, 0, 0, 0], 3000));
  let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
  println!("Server running at: http://localhost:3000");

  axum::serve(listener, app).await.unwrap();
}

async fn serve_index() -> impl IntoResponse {
  match fs::read_to_string("../index.html") {
    Ok(html) => Html(html).into_response(),
    Err(_) => (StatusCode::NOT_FOUND, "index.html not found").into_response(),
  }
}

async fn serve_app() -> impl IntoResponse {
  match fs::read_to_string("../app.html") {
    Ok(html) => Html(html).into_response(),
    Err(_) => (StatusCode::NOT_FOUND, "app.html not found").into_response(),
  }
}

async fn serve_login() -> impl IntoResponse {
  Html(r#"
      <!DOCTYPE html>
      <html lang="en">
      <head><title>Wojtech Auth</title></head>
      <body style="background:#01072a; display:flex; justify-content:center; align-items:center; height:100vh; font-family:sans-serif;">
        <form method="POST" action="/login" style="display:flex; flex-direction:column; gap:16px; background:rgba(255,255,255,0.03); padding:32px; border-radius:16px; border:1px solid rgba(255,255,255,0.08);">
          <h2 style="color:#fcf1e5; margin:0; text-align:center;">Enter PIN</h2>
          <input type="password" name="pin" autofocus style="padding:12px; border-radius:8px; border:1px solid #00dff3; background:transparent; color:#fff; outline:none;">
          <button type="submit" style="padding:12px; background:#00dff3; color:#01072a; border:none; border-radius:8px; font-weight:bold; cursor:pointer;">Unlock</button>
        </form>
      </body>
      </html>
    "#)
}
