use std::io;

fn main(){
loop {

println!("Enter your number sir:");
let mut num1 = String::new();
io::stdin()
    .read_line(&mut num1).unwrap();
let num1: f64 = num1.trim().parse().expect("Erors");

println!("Enter your operator:");
let mut op = String::new();
io::stdin()
    .read_line(&mut op).expect("Eror");
let op = op.trim();

println!("Enter your last number sir:");
let mut num2= String::new();
io::stdin()
    .read_line(&mut num2)
    .expect("ahhhahha");
let num2: f64 = num2.trim().parse().expect("ops something wrong!!");

match op {
    "+" => println!("{} + {} = {}",num1,num2,num1+num2),
    "-" => println!("{} - {} = {}",num1,num2,num1-num2),
    "x" => println!("{} x {} = {}",num1,num2,num1*num2),
    "/" if num2 != 0.0 => println!("{} / {} = {}",num1,num2,num1/num2),
    "/" => println!("Ops you are very stupid how's that possible?? {num1} / {num2} huh? "),

    _=> println!("Santax Error"),
}
}
}
