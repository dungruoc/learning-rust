use std::sync::Arc;

use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};

use crate::{
    models::user::{CreateUser, SearchString, UpdateUser, User},
    state::AppState,
};

pub async fn create_user(
    State(state): State<Arc<AppState>>,
    Json(create_user): Json<CreateUser>,
) -> (StatusCode, Json<User>) {
    let user = sqlx::query_as::<_, User>(
        "INSERT INTO users (name, email) VALUES (?, ?) RETURNING id, name, email",
    )
    .bind(create_user.name)
    .bind(create_user.email)
    .fetch_one(&state.db_pool)
    .await
    .unwrap();

    (StatusCode::CREATED, Json(user))
}

pub async fn get_users(State(state): State<Arc<AppState>>) -> (StatusCode, Json<Vec<User>>) {
    let users = sqlx::query_as::<_, User>("SELECT id, name, email FROM users")
        .fetch_all(&state.db_pool)
        .await
        .unwrap();

    (StatusCode::OK, Json(users))
}

pub async fn get_user_by_id(
    Path(id): Path<i64>,
    State(state): State<Arc<AppState>>,
) -> Result<Json<User>, StatusCode> {
    let user = sqlx::query_as::<_, User>("SELECT id, name, email FROM users WHERE id = ?")
        .bind(id)
        .fetch_optional(&state.db_pool)
        .await
        .unwrap();

    match user {
        Some(user) => Ok(Json(user)),
        _ => Err(StatusCode::NOT_FOUND),
    }
}

pub async fn update_user(
    Path(id): Path<i64>,
    State(state): State<Arc<AppState>>,
    Json(user): Json<UpdateUser>,
) -> Result<Json<User>, StatusCode> {
    let user = sqlx::query_as::<_, User>(
        "UPDATE users SET name = ?, email = ? WHERE id = ? RETURNING id, name, email",
    )
    .bind(user.name)
    .bind(user.email)
    .bind(id)
    .fetch_optional(&state.db_pool)
    .await
    .unwrap();

    match user {
        Some(user) => Ok(Json(user)),
        _ => Err(StatusCode::NOT_FOUND),
    }
}

pub async fn delete_user(Path(id): Path<i64>, State(state): State<Arc<AppState>>) -> StatusCode {
    let result = sqlx::query("DELETE FROM users WHERE id = ?")
        .bind(id)
        .execute(&state.db_pool)
        .await
        .unwrap();

    if result.rows_affected() == 0 {
        StatusCode::NOT_FOUND
    } else {
        StatusCode::NO_CONTENT
    }
}

pub async fn search_user(
    Query(search): Query<SearchString>,
    State(state): State<Arc<AppState>>,
) -> Json<Vec<User>> {
    let pattern = format!("%{}%", search.contains);
    let users = sqlx::query_as::<_, User>(
        "SELECT id, name, email FROM users WHERE name LIKE ? OR email LIKE ?",
    )
    .bind(pattern.clone())
    .bind(pattern)
    .fetch_all(&state.db_pool)
    .await
    .unwrap();

    Json(users)
}
