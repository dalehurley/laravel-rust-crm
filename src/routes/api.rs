use crate::crm::DealStage;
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

async fn stage(Params(stage): Params<String>) -> laravel::Result<Json<serde_json::Value>> {
    let stage = stage.parse::<DealStage>().map_err(|_| laravel::abort(404))?;
    Ok(Json(json!({ "stage": stage.as_str(), "closed": stage.is_closed() })))
}

pub fn routes(route: &mut Router) {
    route.get("/crm-status", status);
    route.get("/deal-stages/{stage}", stage);
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));
}
