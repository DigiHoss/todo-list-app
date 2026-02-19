// Welcome to todo-list-app, manage your tasks with a simple and powerful way

// import libraries
use std::io::{self, Write};
use std::fs::{self, File};
use std::task::Context;
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Debug)]

struct Task {
    id: usize, 
    description: String,
    completed: bool
}

fn main() {

    // create a dynamic table which contains tasks
    let mut tasks: Vec<Task> = load_tasks();
    
    loop {
        println!("--------Todo-list-app--------");
        println!("1. Add Task");
        println!("2. View Tasks");
        println!("3. Mark Task as Complete");
        println!("4. Remove Task");
        println!("5. Number of tasks not completed");
        println!("6. Modify a Task");
        println!("7. Exit");

        let choice: String = get_user_input("Enter your choice :");

        match choice.trim() {
            "1" =>  add_task(&mut tasks),
            "2" => view_tasks(&tasks),
            "3" => mark_task_completed(&mut tasks),
            "4" => remove_task(&mut tasks),
            "5" => get_uncompleted_tasks_number(&tasks),
            "6" => modify_task(&mut tasks),
            "7" => {
                save_tasks(&tasks);
                println!("Tasks Saved, See you in the next Time !");
                break;
            },
            _ => println!("Invalid choice, Please try again !"),

        }

    }

}

// Get User input from CLI
fn get_user_input(prompt: &str) -> String {

    print!("{}", prompt);
    io::stdout().flush().unwrap();
    // declare an empty string
    let mut input = String::new();
    match io::stdin().read_line(&mut input) {
        Ok(_) => input,
        Err(_) => {
            println!("Failed to get user value!");
            String::new()
        }
    }
}

// Add a new task 
fn add_task(tasks: &mut Vec<Task>) {
    let description = get_user_input("Enter task description : ");
    let id = tasks.len() + 1;
    tasks.push(
        Task {
            id,
            description: description.trim().to_string(),
            completed: false
        }
    );
    println!("Task added!")
}

// View all tasks
fn view_tasks(tasks: &Vec<Task>) {
    if tasks.is_empty() {
        println!("No tasks found!");
    } else {
        for task in tasks {
            let status = if task.completed {"YES"} else {"NO"};

            println!("{} - {}: {}", task.id, status, task.description);
        }
    }
}

// Mark a task as completed
fn mark_task_completed(tasks: &mut Vec<Task>) {
    let completed_task = get_user_input("Enter the ID of the completed task :");

    if let Ok(id) = completed_task.trim().parse::<usize>() {
        if let Some(task) = tasks.iter_mut().find(|t| t.id == id) {
            task.completed = true;
        } else {
            println!("Task not founded !");
        }
    }
    
}

// Remove a task from the task list
fn remove_task(tasks: &mut Vec<Task>) {
    let id = get_user_input("Enter task ID to delete : ");
    if let Ok(id) = id.trim().parse::<usize>() {
        if let Some(index) = tasks.iter().position(|t| t.id == id) {
            tasks.remove(index);
            println!("Task deleted !");
        } else {
            println!("Task not founded !");
        }
    }
}

// get the number of the non yet completed tasks
fn get_uncompleted_tasks_number(tasks: &Vec<Task>) {
    let uncompleted_count = tasks.iter().filter(|t| !t.completed).count();
    println!("You still have {} tasks to complete!", uncompleted_count);
}

// modify a task description in case of mistake
fn modify_task(tasks: &mut Vec<Task>) {
    // Read inputs
    let task_modify = get_user_input("Enter the ID of the task to modify :");
    let new_description = get_user_input("Enter the new task description :");

    // Parse the entered id as usize (Task.id is usize)
    if let Ok(id) = task_modify.trim().parse::<usize>() {
        // Find a mutable reference to the task with the matching id
        if let Some(task) = tasks.iter_mut().find(|t| t.id == id) {
            // Assign the trimmed new description to the task (use =, not ==)
            task.description = new_description.trim().to_string();
            println!("Task {} updated.", id);
        } else {
            // No task with that id found
            println!("Task not found!");
        }
    } else {
        // The id the user entered wasn't a valid number
        println!("Invalid ID entered!");
    }
}





// Save tasks to file
fn save_tasks(tasks: &Vec<Task>)  {
    let json = serde_json::to_string_pretty(tasks).expect("Failed to serialize tasks");
    let mut file = File::create("tasks.json").expect("Failed to save tasks");
    file.write_all(json.as_bytes()).expect("Failed to wrire tasks to file");

}

// Load tasks from file
fn load_tasks() -> Vec<Task> {
    match fs::read_to_string("tasks.json") {
        Ok(content) => serde_json::from_str(&content).unwrap_or_else(|_| Vec::new()),
        Err(_) => Vec::new(),
    }
}

