//! Invented wishlist handlers: sample code for the start rules, not a real project.

use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;

use crate::app::{AppError, CurrentUser, Db, TitleBody};

pub async fn remove_wishlist_item(
    State(db): State<Db>,
    Path(item_id): Path<i64>,
) -> Result<StatusCode, AppError> {
    db.drop_wishlist_item(item_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn change_wishlist_title(
    user: CurrentUser,
    State(db): State<Db>,
    Path(list_id): Path<i64>,
    Json(body): Json<TitleBody>,
) -> Result<StatusCode, AppError> {
    db.retitle_wishlist_of_owner(list_id, user.id, &body.title)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}
