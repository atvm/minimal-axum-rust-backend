#[derive(serde::Serialize, Clone)]
pub struct Task {
    pub id: u32,
    pub title: String,
    pub done: bool,
}

#[derive(serde::Deserialize)]
pub struct CreateTask {
    pub title: String,
}

#[derive(serde::Deserialize)]
pub struct UpdateTask {
    pub title: Option<String>,
    pub done: Option<bool>,
}
