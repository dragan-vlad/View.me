use axum::{extract::Path, http::StatusCode, response::{IntoResponse, Response}, Json};
use serde_json::{json, Value};
use std::{fs, path::PathBuf, time::{SystemTime, UNIX_EPOCH}};

const MODULES: [&str; 7] = [
  "calisthenics", "languages", "coding", "cyber", "habits", "wallet", "rubiks"
];

fn real(m: &str) -> PathBuf {
  PathBuf::from(format!("data/{}.json", m))
}

fn seed(m: &str) -> PathBuf {
  PathBuf::from(format!("data/seed/{}.json", m))
}

pub async fn get_state(Path(m): Path<String>) -> Response {
  if !MODULES.contains(&m.as_str()) {
    return StatusCode::NOT_FOUND.into_response();
  }
  let p = real(&m);
  if !p.exists() {
    if seed(&m).exists() {
      let _ = fs::copy(seed(&m), &p);
    } else {
      return Json(json!({})).into_response();
    }
  }
  match fs::read_to_string(&p).ok().and_then(|s| serde_json::from_str::<Value>(&s).ok()) {
    Some(v) => Json(v).into_response(),
    None => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
  }
}

pub async fn put_state(Path(m): Path<String>, Json(mut body): Json<Value>) -> Response {
  if !MODULES.contains(&m.as_str()) {
    return StatusCode::NOT_FOUND.into_response();
  }
  if let Some(o) = body.as_object_mut() {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();
    o.insert("updated_at".into(), json!(now));
  }
  let s = match serde_json::to_string_pretty(&body) {
    Ok(s) => s,
    Err(_) => return StatusCode::BAD_REQUEST.into_response(),
  };
  let p = real(&m);
  let tmp = p.with_extension("json.tmp");
  if fs::write(&tmp, s).is_err() || fs::rename(&tmp, &p).is_err() {
    return StatusCode::INTERNAL_SERVER_ERROR.into_response();
  }
  StatusCode::OK.into_response()
}
