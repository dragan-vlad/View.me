use argon2::{
  password_hash::{rand_core::OsRng, SaltString},
  Argon2, PasswordHash, PasswordHasher, PasswordVerifier,
};
use axum::{
  extract::{Form, Request, State},
  http::StatusCode,
  middleware::Next,
  response::{IntoResponse, Redirect, Response},
};
use axum_extra::extract::cookie::{Cookie, CookieJar, SameSite};
use rand::RngCore;
use serde::Deserialize;
use std::time::{Duration, Instant};

use crate::AppState;

pub fn hash_pin(pin: &str) -> String {
  let salt = SaltString::generate(&mut OsRng);
  Argon2::default()
    .hash_password(pin.as_bytes(), &salt)
    .unwrap()
    .to_string()
}

fn verify_pin(pin: &str, hash: &str) -> bool {
  PasswordHash::new(hash)
    .map(|h| Argon2::default().verify_password(pin.as_bytes(), &h).is_ok())
    .unwrap_or(false)
}

fn new_token() -> String {
  let mut b = [0u8; 32];
  rand::thread_rng().fill_bytes(&mut b);
  b.iter().map(|x| format!("{:02x}", x)).collect()
}

pub async fn require_auth(
  State(st): State<AppState>,
  jar: CookieJar,
  req: Request,
  next: Next,
) -> Response {
  let ok = match jar.get("wojtech_session") {
    Some(c) => st.sessions.lock().await.contains(c.value()),
    None => false
  };
  if ok {
    return next.run(req).await;
  }
  if req.uri().path().starts_with("/api") {
    StatusCode::UNAUTHORIZED.into_response()
  } else {
    Redirect::to("/login").into_response()
  }
}

#[derive(Deserialize)]
pub struct LoginPayload {
  pin: String
}

pub async fn login_handler(
  State(st): State<AppState>,
  jar: CookieJar,
  Form(p): Form<LoginPayload>,
) -> Response {
  {
    let mut f = st.fails.lock().await;
    if f.1.elapsed() > Duration::from_secs(60) {
      *f = (0, Instant::now());
    }
    if f.0 >= 5 {
      return (StatusCode::TOO_MANY_REQUESTS, "Too many tries. Wait 1 min.").into_response();
    }
  }

  if verify_pin(&p.pin, &st.pin_hash) {
    let token = new_token();
    st.sessions.lock().await.insert(token.clone());
    let cookie = Cookie::build(("wojtech_session", token))
      .path("/")
      .http_only(true)
      .same_site(SameSite::Strict)
      .max_age(time::Duration::days(30))
      .build();
    (jar.add(cookie), Redirect::to("/app")).into_response()
  } else {
    st.fails.lock().await.0 += 1;
    (jar, Redirect::to("/login")).into_response()
  }
}
