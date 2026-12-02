use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::crm::DealStage;
use crate::models::{Deal, User};

#[laravel::input]
#[validate(authenticated)]
pub struct DealInput {
    #[validate(required, max_length(120))]
    name: String,
    #[validate(required, min_value(0), max_value(1000000000))]
    amount_cents: i64,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StageInput {
    stage: DealStage,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let deals = Deal::query()
        .filter(Deal::workspace_id.eq(user.require_workspace()?))
        .order_by(Deal::id.desc())
        .get()
        .await?;

    Ok(inertia::render(
        "Crm/Deals",
        props! { deals, can_edit => user.can_edit },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<DealInput>,
) -> laravel::Result<Redirect> {
    let workspace_id = user.editor_workspace()?;
    create!(Deal {
        workspace_id,
        name: input.name.trim(),
        amount_cents: input.amount_cents,
        stage: DealStage::Prospect,
    })
    .await?;
    Ok(Redirect::to("/crm/deals"))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<i64>,
    Valid(input): Valid<StageInput>,
) -> laravel::Result<Redirect> {
    let mut deal = Deal::query()
        .filter(Deal::id.eq(id) & Deal::workspace_id.eq(user.editor_workspace()?))
        .first_or_fail()
        .await?;
    update!(deal { stage: input.stage }).await?;
    Ok(Redirect::to("/crm/deals"))
}
