use laravel::prelude::*;
use serde::Serialize;
use serde_json::json;

#[derive(Serialize)]
struct CrmStatus {
    application: &'static str,
    online: bool,
}

async fn status() -> Json<CrmStatus> {
    Json(CrmStatus {
        application: "Harbour CRM",
        online: true,
    })
}

pub fn routes(route: &mut Router) {
    route.get("/crm-status", status);
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));
}
