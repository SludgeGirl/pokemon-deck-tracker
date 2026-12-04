mod middleware;
mod migrations;
mod templates;

use std::sync::Arc;

use crate::{
    middleware::user_middleware,
    migrations::run_migrations,
    templates::{index, login, register},
};
use axum::{
    Extension, Router,
    routing::{get, post},
};
use welds::connections::any::AnyClient;

#[derive(Clone)]
struct AppState {
    database: AnyClient,
}

#[tokio::main]
async fn main() {
    let database = welds::connections::connect("sqlite://meow.db")
        .await
        .unwrap();

    run_migrations(database.clone())
        .await
        .expect("Failed to run migrations");

    let state = Arc::new(AppState { database });

    // build our application with a single route
    let app = Router::new()
        .route("/", get(index))
        .route("/login", post(login))
        .route("/register", post(register))
        .route_layer(axum::middleware::from_fn_with_state(
            state.clone(),
            user_middleware,
        ))
        .with_state(state);

    // run our app with hyper, listening globally on port 3000
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
