use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use crate::models::Task;

#[derive(Clone)]
pub struct AppState {
    pub tasks: Arc<Mutex<HashMap<u32, Task>>>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            tasks: Arc::new(Mutex::new(HashMap::new())),
        }
    }
}
