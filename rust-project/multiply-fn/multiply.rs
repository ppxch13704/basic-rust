fn multiply (a: i32, b: i32)-> i32{
    let mut c = a*b;
    return c;
}
fn main(){
    let n1 = 23;
    let n2 = 4;
    let c = multiply(n1, n2);
    println!("Result of {n1} * {n2}: {c}");
}
