use laravel::prelude::*;
use laravel::routing::{Action, resource};
use serde_json::json;

use crate::http::handlers::tasks;

pub fn routes(route: &mut Router) {
    route.get("/version", async || {
        Json(json!({ "laravel": laravel::VERSION }))
    });

    resource!(tasks).except([Action::Create, Action::Edit]);
}
