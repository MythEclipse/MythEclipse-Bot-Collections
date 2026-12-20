use laravel::prelude::*;
use serde_json::{Value, json};

pub async fn show() -> Json<Value> {
    Json(json!({ "ok": true, "service": "booster-role-api" }))
}
