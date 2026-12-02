mod support;

use app::crm::DealStage;
use app::models::Deal;
use laravel::testing::prelude::*;
use support::member;

#[laravel::test]
async fn an_editor_can_create_a_deal_and_change_its_stage(app: Application) -> laravel::Result<()> {
    let editor = member("North", true).await?;
    app.post("/crm/deals")
        .acting_as(&editor)
        .form([("name", "Renewal"), ("amount_cents", "12500")])
        .await
        .assert_redirect_to("/crm/deals");

    let deal = Deal::query().first_or_fail().await?;
    assert_eq!(deal.stage, DealStage::Prospect);
    assert_eq!(deal.amount_cents, 12500);

    let url = format!("/crm/deals/{}", deal.id);
    app.patch(&url)
        .acting_as(&editor)
        .form([("stage", "won")])
        .await
        .assert_redirect_to("/crm/deals");
    app.patch(&url)
        .acting_as(&editor)
        .json(json!({ "stage": "unknown" }))
        .await
        .assert_unprocessable();
    assert_eq!(Deal::find_or_fail(deal.id).await?.stage, DealStage::Won);

    app.post("/crm/deals")
        .acting_as(&editor)
        .json(json!({ "name": "Refund", "amount_cents": -1 }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["amount_cents"]);
    Ok(())
}
