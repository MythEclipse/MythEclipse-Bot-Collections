use laravel::prelude::*;
use serde_json::{Value, json};

use crate::services::catalog::bot_products;

pub async fn bots() -> Json<Value> {
    Json(json!({ "bots": bot_products() }))
}
