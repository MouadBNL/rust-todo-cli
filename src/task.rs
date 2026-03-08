use std::fmt;

use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize)]
pub struct Task {
    pub id: Uuid,
    pub name: String,
    pub due_at: Option<DateTime<Local>>,
}

impl From<&str> for Task {
    fn from(value: &str) -> Self {
        Task {
            id: Uuid::new_v4(),
            name: value.to_string(),
            due_at: None,
        }
    }
}

impl fmt::Display for Task {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.name)?;
        if let Some(due_at) = self.due_at {
            write!(f, " due at {}", due_at)?;
        }

        write!(f, " (#{})", self.id)
    }
}


impl Task {
    pub fn mark_as_completed(&mut self) {
        self.due_at = Some(Local::now());
    }
}
