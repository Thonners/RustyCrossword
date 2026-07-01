use axum::{
    extract::{Json, State},
    http::StatusCode,
};
use chrono::Utc;
use sea_orm::{
    entity::prelude::*,
    sea_query::OnConflict,
    ActiveValue::Set,
    DatabaseConnection,
    EntityTrait,
    InsertResult,
};
use shared_models::SyncProgressDTO;

use crate::entities::user_progress::{self, ActiveModel, Column, ProgressGridWrapper};

/// POST /api/progress/sync
///
/// Accepts a [`SyncProgressDTO`] payload and atomically upserts the caller's
/// progress row identified by the composite unique key `(user_id, crossword_id)`.
///
/// On conflict the handler overwrites:
/// - `current_board_state` — the serialised cell-entry grid
/// - `elapsed_seconds`     — cumulative time spent on the puzzle
/// - `updated_at`          — wall-clock timestamp of this sync
///
/// `is_completed` is intentionally excluded from the conflict-update list; once
/// a puzzle is marked complete it should not regress.  The initial INSERT still
/// carries the flag so a brand-new row is stored correctly.
///
/// # Responses
/// | Status | Meaning |
/// |--------|---------|
/// | 204 No Content | Upsert succeeded |
/// | 500 Internal Server Error | Database error |
pub async fn sync_progress(
    State(db): State<DatabaseConnection>,
    // user_id would normally come from a verified JWT claim; hard-coded to 1
    // here until the authentication middleware is wired up.
    Json(payload): Json<SyncProgressDTO>,
) -> StatusCode {
    // TODO: extract the real user_id from a JWT / session state once auth is
    //       implemented.  Using a placeholder of 1 for now.
    let user_id: i32 = 1;

    let now = Utc::now().fixed_offset();

    let model = ActiveModel {
        // id has no default value in SeaORM without an explicit sequence; we
        // leave it NotSet so the DB auto-assigns it on INSERT and the upsert
        // path never touches it.
        id: sea_orm::ActiveValue::NotSet,
        user_id: Set(user_id),
        crossword_id: Set(payload.crossword_id),
        current_board_state: Set(ProgressGridWrapper(payload.progress)),
        elapsed_seconds: Set(payload.elapsed_seconds),
        is_completed: Set(payload.is_completed),
        updated_at: Set(now),
    };

    // Single-statement INSERT … ON CONFLICT (user_id, crossword_id)
    // DO UPDATE SET current_board_state = …, elapsed_seconds = …, updated_at = …
    let conflict = OnConflict::columns([Column::UserId, Column::CrosswordId])
        .update_columns([
            Column::CurrentBoardState,
            Column::ElapsedSeconds,
            Column::UpdatedAt,
        ])
        .to_owned();

    let result: Result<InsertResult<ActiveModel>, DbErr> = user_progress::Entity::insert(model)
        .on_conflict(conflict)
        .exec(&db)
        .await;

    match result {
        Ok(_) => StatusCode::NO_CONTENT,
        Err(err) => {
            tracing::error!("progress sync failed: {:?}", err);
            StatusCode::INTERNAL_SERVER_ERROR
        }
    }
}
