use std::fs::File;
use std::io::Write;
use std::fs::OpenOptions;
use std::fs;

fn main() {
/*    let mut file = File::create("notes.txt").expect("Could not create file");
    writeln!(file, "These are my notes.").expect("Could not write to file");
    println!("Notes written to notes.txt");

let mut file = OpenOptions::new()
    .append(true)
    .create(true)
    .open("notes.txt")
    .expect("Could not open or create file");

    writeln!(file, "\nAppended line.").expect("Could not write to file");
    println!("Line appended to notes.txt");


match fs::read_to_string("notes.txt") {
    Ok(contents) => println!("File contents:\n{}", contents),
    Err(e) => println!("Error reading file: {}", e),



let mut file = OpenOptions::new()
    .append(true)
    .create(true)
    .open("notes.txt")
    .expect("Could not open or create file");

    writeln!(file, "\nAppended line1.").expect("Could not write to file");
    writeln!(file, "\nAppended line2.").expect("Could not write to file");
    writeln!(file, "\nAppended line3.").expect("Could not write to file");
    writeln!(file, "\nAppended line4.").expect("Could not write to file");
    writeln!(file, "\nAppended line5.").expect("Could not write to file");
    writeln!(file, "\nAppended line6.").expect("Could not write to file");

    println!("6 lines appended to notes.txt");

match fs::read_to_string("notes.txt") {
    Ok(contents) => println!("File contents:\n{}", contents),
    Err(e) => println!("Error reading file: {}", e),

}

}
}*/

let zoo: Vec<Box<dyn Animal>> = vec![
    Box::new(Dog),
    Box::new(Cat),
];

for animal in zoo {
    animal.speak();
}
}
trait Animal {
    fn speak(&self);
}


let x = vec![1,2,3].len() == 0;
let x = vec![1,2,3].len() == 0;
let x = vec![1,2,3].len() == 0;
let x = vec![1,2,3].len() == 0;
let x = vec![1,2,3].len() == 0;
let x = vec![1,2,3].len() == 0;