


#[derive(serde::Serialize)]
pub struct Task {
    pub id: u32,
    pub title: String,
    pub done: bool,
}

pub struct CreateTask {

}

pub struct UpdateTask {
    
}