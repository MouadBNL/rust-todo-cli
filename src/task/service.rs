use chrono::Local;
use uuid::Uuid;

use super::model::Task;

impl Task {
    pub fn new() -> Self {
        Task {
            id: Uuid::new_v4(),
            name: String::from("New Task"),
            due_at: None,
        }
    }

    pub fn mark_as_completed(&mut self) {
        self.due_at = Some(Local::now());
    }
}
