mod handlers;
mod models;
mod routes;
mod state;

use state::AppState;

#[tokio::main]
async fn main() {
    let app = routes::router(AppState::new());

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .unwrap();

    println!("running on http://localhost:3000");

    axum::serve(listener, app).await.unwrap();
}
