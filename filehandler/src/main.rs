use std::io::prelude::*;
use std::fs::File;
use std::io;
use std::fs::OpenOptions;
use std::process::Command;


enum Menuvalg {
    Createfile,
    Writefile,
    Readfile,
    Clearfile,
    Endsession,
}

fn menu() -> Option<Menuvalg> {
    println!("┌─────────────────────────────┐");
    println!("│        FILE HANDLER         │");
    println!("├─────────────────────────────┤");
    println!("│ Choose option               │");
    println!("│ 1) Create file              │");
    println!("│ 2) Write to file            │");
    println!("│ 3) Read file                │");
    println!("│ 4) Clear file               │");
    println!("│ 5) End Session!             │");
    println!("└─────────────────────────────┘");
    println!("Choose: ");

    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read input");

    match input.trim() {
        "1" => Some(Menuvalg::Createfile),
        "2" => Some(Menuvalg::Writefile),
        "3" => Some(Menuvalg::Readfile),
        "4" => Some(Menuvalg::Clearfile),
        "5" => Some(Menuvalg::Endsession),
        _ => {
            println!("Invalid Choice!");
            None
        }
    }
}

fn create_file()  {
    let mut file = File::create("example.txt").expect("Could not create file");
    file.write_all(b"Hello, world!").expect("Could not write to file");
    println!("File created successfully.");
}

fn write_file()  {
    let mut file = OpenOptions::new().append(true).open("example.txt").expect("Could not open file");
    println!("Enter text to write to the file: ");
    let mut text = String::new();
    io::stdin().read_line(&mut text).expect("Failed to read input");
    file.write_all(text.as_bytes()).expect("Could not write to file");
    println!("Text written to file successfully.");
}

fn read_file()  {
    Command::new("open")
    .arg("example.txt")
    .spawn()
    .expect("Failed to open file");
    println!("File opened successfully.");
}

fn clear_file()  {
    File::create("example.txt").expect("Could not clear file");
    println!("File cleared successfully.");
}

fn main() {
    println!("Welcome to the File Handler!");

    loop{
        match menu() {
            Some(Menuvalg::Createfile) => {
                create_file();
            }

            Some(Menuvalg::Writefile) => {
                write_file();
            }

            Some(Menuvalg::Readfile) => {
                read_file();
            }

            Some(Menuvalg::Clearfile) => {
                clear_file();
            }

            Some(Menuvalg::Endsession) => {
                println!("Ending Session. Goodbye!");
                break;
            }
            None => {
                continue;
            }
        }
    }
}
