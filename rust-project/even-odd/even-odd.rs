use std::io;

fn mod2(a: i32){
    if a%2==0{
        println!("This number is Even Number");
    }else {
        println!("This number is Odd Number");
    }
}
fn main(){
    println!("Enter number : ");
    let mut n = String::new();
    io::stdin()
        .read_line(&mut n)
        .expect("Failed to readline");
    let num: i32 = n.trim().parse()
        .expect("Please type a number !");
    mod2(num);
    
}
