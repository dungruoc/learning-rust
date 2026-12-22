pub mod users;

use std::sync::Arc;

use axum::{Router, routing::get};

use crate::{
    routes::users::user_routes,
    services::{about, index},
    state::AppState,
};

fn main_routes(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/", get(index))
        .route("/about", get(about))
        .with_state(state)
}

pub fn app_routes(state: Arc<AppState>) -> Router {
    let main_routes = main_routes(state.clone());
    let user_routes = user_routes(state.clone());

    Router::new()
        .nest("/api", main_routes)
        .nest("/api/users", user_routes)
}
