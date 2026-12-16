
use axum::{
    extract::{Path, Query},
    routing::get,
    Json,
    Router,
    http::StatusCode
};

use std::collections::HashMap;

#[derive(serde::Serialize)]
struct Task {
    id: u32,
    title: String,
    done: bool,
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(root))
        .route("/health", get(health))
        // .route("/tasks", post(create_task).get(list_tasks))
        .route("/tasks", get(list_tasks))
        .route("/tasks/{id}", get(get_task))
        ;

    let listener = tokio::net::TcpListener::bind
        ("0.0.0.0:3000").await.unwrap();

    println!("running on http://localhost:3000");

    axum::serve(listener, app).await.unwrap();
}

async fn health() -> &'static str {
    "Ok"
}

async fn root() -> &'static str {
    "Taskr is alive"
}

async fn get_task(Path(id): Path<u32>) -> Result<Json<Task>, StatusCode> {
    let tasks = vec![
        Task { id: 1, title: "Learn Rust".to_string(), done: false },
        Task { id: 2, title: "Build API".to_string(), done: true },
        Task { id: 3, title: "Learn Axum".to_string(), done: false },
    ];

    // Method 1: Using map() and ok_or()
    // can use .iter() instead; the diff is basically into_iter() takes ownership of the found task
    tasks.into_iter()
        .find(|task| task.id == id)
        .map(Json)
        .ok_or(StatusCode::NOT_FOUND)

    // Method 2: Using match
    /*
    match tasks.into_iter().find(|task| task.id == id) {
        Some(task) => Ok(Json(task)),
        None => Err(StatusCode::NOT_FOUND),
    }
    */
}

async fn list_tasks(Query(params): Query<HashMap<String, String>>) -> String {
    let filter = params
        .get("done")
        .map_or("everything".to_string(), |v| format!("done={}", v));

    format!("listening tasks, filter: {}", filter)
}
