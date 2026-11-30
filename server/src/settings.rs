use axum::{http::StatusCode, Json};
use serde::{Deserialize, Serialize};
use std::fs;

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct Settings {
  pub mail_enabled: bool
}

pub fn load() -> Settings {
  fs::read_to_string("data/settings.json")
    .ok()
    .and_then(|d| serde_json::from_str(&d).ok())
    .unwrap_or_default()
}

pub fn mail_enabled() -> bool {
  load().mail_enabled
}

pub async fn get_settings() -> Json<Settings> {
  Json(load())
}

pub async fn put_settings(Json(s): Json<Settings>) -> StatusCode {
  match serde_json::to_string_pretty(&s) {
    Ok(j) if fs::write("data/settings.json", j.clone()).is_ok() => StatusCode::OK,
    _ => StatusCode::INTERNAL_SERVER_ERROR
  }
}
