use axum::{
    extract::{Path, Query},
    routing::get, 
    Router
};

use std::collections::HashMap;

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(root))
        // .route("/health", get(health))
        // .route("/tasks", post(create_task).get(list_tasks))
        .route("/tasks/{id}", get(get_task))
        ;

    let listener = tokio::net::TcpListener::bind
        ("0.0.0.0:3000").await.unwrap();
    

    println!("running on http://localhost:3000");

    axum::serve(listener, app).await.unwrap();
}

async fn root() -> &'static str {
    "Taskr is alive"
}
 
async fn get_task(Path(id): Path<u32>) -> String {
    format!("Returning task number {}", id)
}