use std::{
    fmt,
    fs::File,
    io::{Read, Write},
    path::Path,
};

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::task::Task;

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct TaskManager {
    list: Vec<Task>,
}

impl TaskManager {
    pub fn new() -> Self {
        TaskManager { list: Vec::new() }
    }

    pub fn load(path: impl AsRef<Path>) -> Self {
        let mut file = match File::open(path) {
            Err(_) => return TaskManager::new(),
            Ok(file) => file,
        };

        let mut buff = String::new();
        match file.read_to_string(&mut buff) {
            Ok(_) => serde_json::from_str(buff.as_str()).expect("Error parsing the file"),
            Err(_) => {
                eprintln!("Error reading file content");
                TaskManager::new()
            }
        }
    }

    pub fn sync(&self, path: impl AsRef<Path>) {
        let mut file = match File::create(path) {
            Err(why) => panic!("Could not open file: {}", why),
            Ok(file) => file,
        };

        let buff = serde_json::to_string(self).expect("Could not serilize the TaskManager");
        match file.write_all(buff.as_bytes()) {
            Ok(_) => println!("Tasks synced!"),
            Err(why) => panic!("Could not write to file: {}", why),
        }
    }

    pub fn add_task(&mut self, task: Task) {
        self.list.push(task);
    }

    pub fn print(&self) {
        self.list
            .iter()
            .enumerate()
            .for_each(|(i, t)| println!("{i}:{t}"));
    }

    pub fn mark_as_completed(&mut self, id: Uuid) {
        if let Some(task) = self.list.iter_mut().find(|t| t.id == id) {
            task.mark_as_completed()
        }
    }

    pub fn get_mut_by_idx(&mut self, idx: usize) -> Option<&mut Task> {
        self.list.get_mut(idx)
    }
}

impl fmt::Display for TaskManager {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "TaskManager ({} tasks)", self.list.len())
    }
}
