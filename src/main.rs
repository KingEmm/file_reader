// use std::{alloc::System, os::windows::process};
use std::io::{BufRead, BufReader, Write};
use std::ops::Index;
use std::fs::{OpenOptions, File};
// use std::u32;

struct Editor {
    filename: String,
    contents: Vec<String>,
    cursor_row: usize,
    cursor_column: usize,
    is_modified: bool,
}

impl Editor {
    fn new(filename: String) -> Editor {
        Editor {
            filename,
            contents: Vec::new(),
            is_modified: false,
            cursor_column:0,
            cursor_row:0
        }
    }

    fn mark_modified(&mut self) {
        self.is_modified = true;
    }

    fn clear_document(&mut self) {
        self.contents.clear();
        self.is_modified = true;
    }
}

fn read_file(file_name: &str) -> Result<Editor, std::io::Error>{
    let file = File::open(file_name)?;
    let reader = BufReader::new(file);
    let mut lines:Vec<String> = Vec::new(); // = reader.lines();

    for line in reader.lines(){
        let ln = line?;
        // println!("{}", ln);
        lines.push(ln);
    }

    Ok(Editor{
        filename: String::from(file_name),
        contents: lines,
        cursor_row: 0,
        cursor_column: 0,
        is_modified: false
    })
    // let reader = std::fs::read_to_string(file_name)?;
    // println!("{}", reader);
    // Ok(my_file)
}

fn append_to_file(file_name: &str, text: &str) -> Result<(), std::io::Error>{
    let file = OpenOptions::new().append(true).create(true).open(file_name)?;

    writeln!(&file, "{text}")?;
    Ok(())
}

fn write_to_file(file_name: &str, data: &str) -> Result<(), std::io::Error>{
    Ok(append_to_file(file_name, data)?)
}

fn get_file_name() -> String{
    let mut filename = String::new();
    println!("Enter File Name: ");
    std::io::stdin().read_line(&mut filename).expect("Failed to receive Input");

    println!("You entered: {}", filename);
    return filename;
}

fn menu(){
    while true{
        let mut choice= String::new();
        println!("\n1. Read form a file: ");
        println!("2. Write to a file: ");
        println!("3. Append to a file: ");
        println!("4. Quit: ");
        println!("\nEnter: ");
    
        std::io::stdin().read_line(&mut choice).expect("Failed to receive Input");
    
        match choice.trim().parse::<u32>() {
            Ok(opt) => {
                match opt{
                    1 => {
                        let filename = get_file_name();
                        match read_file(&filename.trim()){
                            Ok(editor) => {
                                for line in editor.contents {
                                    println!("{line}");
                                }
                            }
                            Err(error) => {
                                println!("Error opening file {}: {}", filename, error);
                            }
                        }
                    }
                    2 => {
                        let filename = get_file_name();
                        let mut data = String::new();
                        println!("Enter :- ");
                        std::io::stdin().read_line(&mut data).expect("Failed to receive Input");
                        match write_to_file(&filename.trim(), &data){
                            Ok(()) => {
                                println!("Written Successfully");
                            }
                            Err(error) => {
                                println!("Error opening file {}: {}", filename, error);
                            }
                        }
                    }
                    3 => {
                        let filename = get_file_name();
                        let mut data = String::new();
                        println!("Enter :- ");
                        std::io::stdin().read_line(&mut data).expect("Failed to receive Input");
                        match write_to_file(&filename.trim(), &data){
                            Ok(()) => {
                                println!("Edited Successfully");
                            }
                            Err(error) => {
                                println!("Error opening file {}: {}", filename, error);
                            }
                        }
                    }
                    4 => {
                        return;
                    }
                    _ => {
                        println!("Enter a number from 1 - 4");
                    }
                }
            }
    
            Err(error) => {
                println!("Please enter a number \nError: {}", error);
            }
        }

    }
}

fn main(){
    println!("Welcome to our file reader program");

    let args: Vec<String> = std::env::args().collect();
    // let mut filename: String;

    if args.len() > 1 {
        let filename = String::clone(args.index(1));
        println!("File name: {}\n", args[1]);

        match read_file(&filename.trim()){
            Ok(editor) => {
                println!("Opened Successfully");
    
                for line in editor.contents {
                    println!("{line}");
                }
            }
            Err(error) => {
                println!("Error opening file {}: {}", filename, error);
            }
        }
    } else {
        menu();
    }
}