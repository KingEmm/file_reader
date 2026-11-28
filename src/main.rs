// use std::{alloc::System, os::windows::process};

fn main(){

    // 1. Declare a variable called process_name
    // Give it the value "KIG"
    let process_name = "KIG";
    
    // 2. Declare a mutable variable called process_id
    // Give it the value 1024
    let mut process_id = 1024;

    // 3. Change process_id to 2048
    process_id = 2048;

    // 4. Declare a variable called memory_usage
    // Give it the value 128.5
    let memory_usage = 128.5;

    // 5. Declare a boolean called is_running
    // Give it the value true
    let is_running = true;

    // 6. Print all four variables
    println!(" WiinndowsProcess ID: {} \n Process Name: {}\n Memory Usage: {}mb\n Running: {}", process_id, process_name, memory_usage, is_running);
    return ();
}