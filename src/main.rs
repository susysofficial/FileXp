use std::io::{self};
fn main() {
    let mut buffer = String::new();
    let std = io::stdin();
    println!("Enter the path\n");
    let inp_path = std.read_line(&mut buffer).expect("Failed to take input");
    println!("the given path is {}\n", buffer.trim());
    let dir_open =
        std::fs::read_dir(buffer.trim()).expect("failed to get a read on the given path\n");
    for entry in dir_open {
        // println!("{:?}", entries);
        match entry {
            Ok(entry) => {
                println!(
                    "{} {} ",
                    entry.file_name().display(),
                    entry.path().display()
                )
            }
            Err(error) => {
                println!("{}", error)
            } //error
        }
    }
} //main 
