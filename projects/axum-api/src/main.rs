use std::sync::Arc;

use axum_api::{
    persistency::db::{create_table, init_db},
    routes::app_routes,
    state::AppState,
};

#[tokio::main]
async fn main() {
    let pool = init_db().await;
    create_table(&pool).await;

    let state = Arc::new(AppState { db_pool: pool });

    let app = app_routes(state);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:8080")
        .await
        .unwrap();
    println!("Server started: http://127.0.0.1:8080");
    axum::serve(listener, app).await.unwrap();
}
