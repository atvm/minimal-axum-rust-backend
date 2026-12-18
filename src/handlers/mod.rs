pub mod tasks;

pub async fn health() -> &'static str {
    "Ok"
}

pub async fn root() -> &'static str {
    "Taskr is alive"
}
