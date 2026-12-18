use axum::{
    routing::get,
    Router,
};

use crate::handlers::{
    health,
    root,
    tasks::{create_task, delete_task, get_task, list_tasks, update_task},
};
use crate::state::AppState;

pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/", get(root))
        .route("/health", get(health))
        .route("/tasks", get(list_tasks).post(create_task))
        .route("/tasks/{id}", get(get_task).patch(update_task).delete(delete_task))
        .with_state(state)
}
