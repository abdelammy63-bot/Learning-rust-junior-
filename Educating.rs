#![allow(unused_imports, unused_mut, unused_variables)]
use std::io;
use std::io::{stdin, stdout, Write};
fn main() {
    type_of_variabale();
    mutbale();
    user_input();
    type_of_numbrs();
    block_socope_shadowing();
    type_of_tuples();
    rules_of_changing_type();
    for_loop();
}
fn type_of_variabale() {
    //there is 4 type of variables we know string - integer - flout - boolean
    let mut string: &str = "string";
    let mut integer: i32 = 32;
    let mut flout: f32 = 32.00;
    let mut boolean: bool = true;
}
fn mutbale() {
    println!("hello world!!");
    let number: i64 = 232;
    let mut number = number;
    number -= 232;
    println!("{number}");
}
fn user_input() {
    println!("hey there pls enter your server name:");
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("failed to find {input} >_<");
    println!("welcome mr. {} to my server!!", input.trim());
}
fn type_of_numbrs() {
    // this type of integers can be negative like: -8 -16 -32 -64 -128.
    let integer: i8 = 3; // has 3 of numbers
    let integer_1: i16 = 6; // has 6 of numbers
    let integer_2: i32 = 10; // has 10 of numbers
    let integer_3: i64 = 20; // has 20 of numbers
    let integer_4: i128 = 40; // has 40 of numbers

    // and this type cannot be negative like: -8 -16 -32 -64 -128.
    let integer: u8 = 3; // has 3 of numbers
    let integer: u16 = 6; // has 6 of numbers
    let integer: u32 = 10; // has 10 of numbers
    let integer: u64 = 20; // has 20 of numbers
    let integer: u128 = 40; // has 40 of numbers
}
fn block_socope_shadowing() {
    let my_name = "yassin";
    assert_eq!(my_name, "yassin");
    println!("{my_name} {}", "out block");
    {
        let my_name = "yassin";
        println!("{my_name} {}", "iner block");
    }
}
fn type_of_tuples() {
    // one type of tuples has a lot of data like bool , strin , integer , flout...
    let tuple1 = (64, "string", 64, 32, true); // normal tuple
    let tuple2 = (); // empty tuple OR unit type
    let mut tuple3 = (6, 7); // mutable tuple
    let (mut t1, mut t2) = (12, 34); // Disassembled and mutable tuple
    let tuple5 = ((1, 2), ("a", "b")); // tuple inside tuple

    // how to calling the value in tuple inside tuple
    println!("{}", (tuple5.0).1); // 2
    println!("{}", (tuple5.1).0); // a
}
fn rules_of_changing_type() {
    // as it's for change only the type
    let mut va = 100_i32 as u64;
    let na = String::from("ahmed");
    println!("{}", na);
    assert_eq!("u64".to_string(), type_of(&va));
    println!("[{}]", type_of(&na));
    println!(
        "{} {} {} {}",
        i128::MAX,
        i128::MIN,
        "\n",
        0x123af + 1 - 1_000 / 0b1010_101
    );
    let mut check_add = u64::checked_add(0xFF32, 0b000_1010).unwrap();
    println!("ecull = {check_add}");
    //
    assert!(0.001 as f32 + 0.002 as f32 == 0.003 as f32);
    assert_ne!(va, check_add);
    println!("Si! its work!")
}
fn type_of<T>(_: &T) -> String {
    format!("{}", std::any::type_name::<T>())
}
fn for_loop() {
    let mut sum: i32 = 0;
    for i in -3..=10 {
        sum += i
    }
    println!("{}", sum);

    println!("its {}", sum == -5);
    for c in 'a'..='~' {
        println!("{}", c as u8);
    }
    let my_name = "yassin.al.amrouss";
    for character in my_name.bytes() {
    print!("{:08b} ", character);
    }
    println!();

}
