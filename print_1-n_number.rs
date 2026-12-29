use std::io;

fn main() {
    let mut n = String::new();

    println!("Enter N:");
    io::stdin().read_line(&mut n).unwrap();

    let n: i32 = n.trim().parse().unwrap();

    for i in 1..=n {
        println!("{}", i);
    }
}
