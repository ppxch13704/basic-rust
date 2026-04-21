use std::io::{self, Write};

fn main(){
    let mut vec_task = Vec::new();
    loop{
    io::stdout().flush().unwrap();
    print!("*     To-do Task     *\n\n\n1.Add Task\n2.Exit\nEnter number to select menu :\n");
    let mut select = String::new();
    io::stdin()
        .read_line(&mut select)
        .expect("Enter number to select menu !");

    match select.trim() {
        "1" =>{ print!("Name task :"); io::stdout().flush();
                let mut n_task = String::new();
                io::stdin().read_line(&mut n_task);
                vec_task.push(n_task.trim().to_string());
                println!("Task : {:?}",vec_task);
        }
        "2" => { println!("Exitting To-do Task...");break;}
        _ => {println!("Enter the number only");}
    }

}
}
