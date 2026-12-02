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

#[laravel::test]
async fn deal_stages_report_their_state(app: Application) {
    app.get("/api/deal-stages/won")
        .await
        .assert_ok()
        .assert_json(json!({ "stage": "won", "closed": true }));
    app.get("/api/deal-stages/ready").await.assert_not_found();
}
