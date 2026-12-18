use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};

use crate::models::{CreateTask, Task, UpdateTask};
use crate::state::AppState;

pub async fn list_tasks(State(state): State<AppState>) -> Json<Vec<Task>> {
    let tasks = state.tasks.lock().unwrap();
    Json(tasks.values().cloned().collect())
}

pub async fn get_task(
    State(state): State<AppState>,
    Path(id): Path<u32>,
) -> Result<Json<Task>, StatusCode> {
    let tasks = state.tasks.lock().unwrap();
    tasks
        .get(&id)
        .cloned()
        .map(Json)
        .ok_or(StatusCode::NOT_FOUND)
}

pub async fn create_task(
    State(state): State<AppState>,
    Json(payload): Json<CreateTask>,
) -> (StatusCode, Json<Task>) {
    let mut tasks = state.tasks.lock().unwrap();
    let mut next_id = state.next_id.lock().unwrap();
    // edit: here we do NOT need id var 
    let id = *next_id;
    *next_id += 1;
    let task = Task {
        id,
        title: payload.title,
        done: false,
    };
    // why task.clon()? since we will use it later inside "Json(task)"
    tasks.insert(id, task.clone());
    (StatusCode::CREATED, Json(task))
}

pub async fn update_task(
    State(state): State<AppState>,
    Path(id): Path<u32>,
    Json(payload): Json<UpdateTask>,
) -> Result<Json<Task>, StatusCode> {
    let mut tasks = state.tasks.lock().unwrap();
    // why get_mut instead of get? because we want to make it mutable we wanna change it
    let task = tasks.get_mut(&id).ok_or(StatusCode::NOT_FOUND)?;

    if let Some(title) = payload.title {
        task.title = title;
    }
    if let Some(done) = payload.done {
        task.done = done;
    }

    Ok(Json(task.clone()))
}
