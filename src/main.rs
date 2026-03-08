use clap::Parser;

use crate::cli::{Args, TodoCommands};
use crate::task::Task;
use crate::task_manager::TaskManager;

mod cli;
mod repl;
mod task;
mod task_manager;

fn main() {
    let args = Args::parse();
    let path = "tasks.json";
    let mut manager = TaskManager::load(path);

    match args.commands {
        TodoCommands::Repl => {
            let mut repl = repl::TaskRepl::new(&mut manager);

            repl.start();
        }
        TodoCommands::Add { name } => {
            manager.add_task(Task::from(name.as_str()));
        }
        TodoCommands::List => {
            manager.print();
        }
        TodoCommands::Done { id } => {
            manager.mark_as_completed(id);
        }
    }

    manager.sync(path);
}
