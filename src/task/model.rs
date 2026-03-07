use std::fmt;

use chrono::{DateTime, Local};
use uuid::Uuid;

#[derive(Debug)]
pub struct Task {
    pub id: Uuid,
    pub name: String,
    pub due_at: Option<DateTime<Local>>,
}


impl fmt::Display for Task {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "T: {}", self.name)?;
        if let Some(due_at) = self.due_at {
            write!(f, " due at {}", due_at)?;
        }

        write!(f, " (#{})", self.id)
    }
}
