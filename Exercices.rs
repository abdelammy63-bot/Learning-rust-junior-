#![allow(unused_imports,unused_mut,unused_variables)]
use std::io;
fn main(){
    let v = 8_u8 as u16;
    println!("{v}");
    let mm = true ;
    println!("{}",like_of(&mm));
    //
    let mut user_input = String::new();println!("Enter your full name:");
    io::stdin()
        .read_line(&mut user_input)
        .expect("failed to read line (>_<)");
    println!(" Hello mr. '{}' to ur app.",user_input.trim());
}
fn like_of<T>(_:&T) -> String {
    format!("{}", std::any::type_name::<T>())
} 
