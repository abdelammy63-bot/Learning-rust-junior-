use std::io;
fn main () {
    let mut binnery_name= String::new();
    io::stdin()
        .read_line(&mut binnery_name)
        .expect("خطأ");
    for character in binnery_name.trim().bytes(){
        print!("{:08b} ", character);
    }
    println!();
}