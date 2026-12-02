use laravel::testing::prelude::*;

#[laravel::test]
async fn the_api_reports_laravels_version(app: Application) {
    app.get("/api/version")
        .await
        .assert_ok()
        .assert_json(json!({ "laravel": laravel::VERSION }));
}

#[laravel::test]
async fn the_crm_reports_its_status(app: Application) {
    app.get("/api/crm-status")
        .await
        .assert_ok()
        .assert_json(json!({ "application": "Harbour CRM", "online": true }));
}
