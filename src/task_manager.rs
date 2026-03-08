use std::fmt;

use uuid::Uuid;

use crate::task::Task;

#[derive(Debug)]
pub struct TaskManager {
    pub list: Vec<Task>,
}

impl TaskManager {
    pub fn new() -> Self {
        TaskManager { list: Vec::new() }
    }

    pub fn add_task(&mut self, task: Task) {
        self.list.push(task);
    }

    pub fn print(&self) {
        self.list.iter().enumerate().for_each(|(i, t)| println!("{i}:{t}"));
    }

    pub fn mark_as_completed(&mut self, id: Uuid) {
        if let Some(task) = self.list.iter_mut().find(|t| t.id == id) {
            task.mark_as_completed()
        }
    }
}

impl fmt::Display for TaskManager {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "TaskManager ({} tasks)", self.list.len())
    }
}
