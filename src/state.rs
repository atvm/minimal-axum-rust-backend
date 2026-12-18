use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use crate::models::Task;

#[derive(Clone)]
pub struct AppState {
    pub tasks: Arc<Mutex<HashMap<u32, Task>>>,
    pub next_id: Arc<Mutex<u32>>,
}

impl AppState {
    pub fn new() -> Self {
        let tasks = HashMap::from([
            (
                1,
                Task {
                    id: 1,
                    title: "Learn Rust".to_string(),
                    done: false,
                },
            ),
            (
                2,
                Task {
                    id: 2,
                    title: "Build API".to_string(),
                    done: true,
                },
            ),
            (
                3,
                Task {
                    id: 3,
                    title: "Learn Axum".to_string(),
                    done: false,
                },
            ),
        ]);

        Self {
            tasks: Arc::new(Mutex::new(tasks)),
            next_id: Arc::new(Mutex::new(4)),
        }
    }
}
