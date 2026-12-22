use std::sync::Arc;

use axum::{Router, routing::get};

use crate::{
    handlers::users::{
        create_user, delete_user, get_user_by_id, get_users, search_user, update_user,
    },
    state::AppState,
};

pub fn user_routes(state: Arc<AppState>) -> Router {
    let user_routes = Router::new()
        .route("/", get(get_users).post(create_user))
        .route(
            "/{id}",
            get(get_user_by_id)
                .delete(delete_user)
                .put(update_user)
                .patch(update_user),
        )
        .route("/search", get(search_user))
        .with_state(state);

    user_routes
}
