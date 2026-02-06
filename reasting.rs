use std::io;
fn main() {
    let (my, name) = ("yassin", "amrouss");
    println!("{}", my.trim());
    let name = my;
    assert!(name == my);
    println!("wah layam wahh!");
    println!("enter your name :");
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("wah al yam wah!");
    println!("age :");
    let mut age = String::new();
    io::stdin().read_line(&mut age).expect("eror wya maaaa!");
    let age: f64 = age.trim().parse().expect("fuuuuuuuuaaaaa");
    println!("7chihom fi ****** asi {input}")
}
