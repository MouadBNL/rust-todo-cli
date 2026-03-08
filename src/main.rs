use std::str::FromStr;

use clap::Parser;
use uuid::Uuid;

use crate::cli::{Args, TodoCommands};
use crate::task::Task;
use crate::task_manager::TaskManager;

mod cli;
mod repl;
mod task;
mod task_manager;

fn main() {
    let args = Args::parse();
    let mut manager = TaskManager::new();
    manager.add_task("Task 1".into());
    manager.add_task("Task 2".into());

    match args.commands {
        TodoCommands::Repl => {
            let mut repl = repl::TaskRepl::new(manager);

            repl.start();
        }
        TodoCommands::Add { name } => {
            manager.add_task(Task::from(name.as_str()));
        }
        TodoCommands::List => {
            manager.print();
        }
        TodoCommands::Done { id } => {
            if let Ok(uuid) = Uuid::from_str(id.as_str()) {
                manager.mark_as_completed(uuid);
            } else {
                println!("Invalid UUID given");
            }
        }
    }
}
