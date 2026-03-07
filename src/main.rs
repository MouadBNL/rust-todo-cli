use crate::task_manager::TaskManager;

mod task;
mod task_manager;

fn main() {
    let mut manager = TaskManager::new();

    let t = task::model::Task::new();
    let id = t.id;
    manager.add_task(t);
    manager.add_task(task::model::Task::new());
    manager.add_task(task::model::Task::new());
    manager.add_task(task::model::Task::new());

    manager.mark_as_completed(id);

    manager.print();
    println!("TaskManager: {manager}");
}
