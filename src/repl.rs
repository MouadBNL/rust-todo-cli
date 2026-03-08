use std::{
    io::{self, Write},
    str::FromStr,
};

use crate::{task::Task, task_manager::TaskManager};

pub struct TaskRepl<'a> {
    manager: &'a mut TaskManager,
}

trait Repl {
    fn menu(&self);
    fn read<T>(&self) -> Result<T, T::Err>
    where
        T: FromStr;
    fn clear(&self);
}

impl<'a> TaskRepl<'a> {
    pub fn new(manager: &'a mut TaskManager) -> Self {
        TaskRepl { manager }
    }

    pub fn start(&mut self) {
        loop {
            self.clear();
            self.list_tasks();
            println!("\n\n");
            self.menu();
            match self.read::<u8>() {
                Ok(1) => {
                    self.add_task();
                }
                Ok(2) => {
                    self.mark_task_as_completed();
                }
                Ok(0) => {
                    break;
                }
                _ => {
                    println!("Please enter a valide menu option");
                }
            };
        }
    }

    fn add_task(&mut self) {
        print!("Enter Task Name: ");
        io::stdout().flush().unwrap();
        let name: String = match self.read() {
            Ok(v) => v,
            Err(_) => panic!("Error parsing input"),
        };
        self.manager.add_task(Task::from(name.as_str()));
    }
    fn list_tasks(&self) {
        self.manager.print();
    }
    fn mark_task_as_completed(&mut self) {
        print!("Enter task index: ");
        io::stdout().flush().unwrap();
        let idx: usize = match self.read() {
            Ok(i) => i,
            Err(_) => panic!("Error parsing input"),
        };
        match self.manager.get_mut_by_idx(idx) {
            Some(task) => task.mark_as_completed(),
            None => println!("Invalide index"),
        }
    }
}

impl<'a> Repl for TaskRepl<'a> {
    fn menu(&self) {
        println!("Welcome to TaskRepl");
        println!("1: Add a new task");
        println!("2: Mark task with an index as completed");
        println!("0: Exit repl.");
    }

    fn read<T>(&self) -> Result<T, T::Err>
    where
        T: FromStr,
    {
        let mut input: String = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("unable to read stdin");
        input.trim().parse()
    }

    fn clear(&self) {
        print!("{esc}c", esc = 27 as char);
    }
}
