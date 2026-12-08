#![no_std]
#![no_main]

#[macro_use]
extern crate user_lib;

#[path = "../shell/calc.rs"]
mod calc;
#[path = "../shell/input.rs"]
mod input;
#[path = "../shell/notes.rs"]
mod notes;

use input::LineEditor;

fn split_command(line: &str) -> (&str, Option<&str>) {
    let line = line.trim();
    if let Some(index) = line.find(|c: char| c.is_ascii_whitespace()) {
        (
            &line[..index],
            Some(line[index..].trim_start_matches(char::is_whitespace)),
        )
    } else {
        (line, None)
    }
}

fn show_help() {
    println!("Mini Shell commands:");
    println!("  help             Show this help");
    println!("  echo <text>      Print text");
    println!("  calc [expr]      Start calculator or evaluate an expression");
    println!("  notes            Open the in-memory notepad");
    println!("  clear            Clear the terminal");
    println!("  exit             Shut down the operating system");
}

#[unsafe(no_mangle)]
fn main() -> i32 {
    println!("================================");
    println!(" Mini Shell OS");
    println!(" RISC-V 64 / user mode");
    println!(" Type 'help' to list commands.");
    println!("================================");

    let mut editor = LineEditor::new();
    let mut note_store = notes::Notes::new();

    loop {
        print!("mini> ");
        let line = editor.read_line();
        let (command, args) = split_command(line);

        match command {
            "" => {}
            "help" => show_help(),
            "echo" => {
                println!("{}", args.unwrap_or(""));
            }
            "calc" => {
                if let Some(expression) = args {
                    calc::run_once(expression);
                } else {
                    calc::run();
                }
            }
            "notes" | "note" => note_store.run(),
            "clear" => {
                print!("\x1b[2J\x1b[H");
            }
            "exit" => {
                println!("Goodbye.");
                return 0;
            }
            _ => {
                println!("unknown command: {} (type 'help')", command);
            }
        }
    }
}
