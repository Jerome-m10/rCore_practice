use super::input::LineEditor;
use user_lib::write;

const NOTE_CAPACITY: usize = 2048;
const STDOUT: usize = 1;

pub struct Notes {
    data: [u8; NOTE_CAPACITY],
    length: usize,
}

impl Notes {
    pub const fn new() -> Self {
        Self {
            data: [0; NOTE_CAPACITY],
            length: 0,
        }
    }

    fn append(&mut self, text: &str) {
        let text = text.trim();
        if text.is_empty() {
            println!("usage: append <text>");
            return;
        }

        let needed = text.len() + 1;
        if self
            .length
            .checked_add(needed)
            .is_none_or(|length| length > NOTE_CAPACITY)
        {
            println!("note buffer is full");
            return;
        }

        let end = self.length + text.len();
        self.data[self.length..end].copy_from_slice(text.as_bytes());
        self.data[end] = b'\n';
        self.length = end + 1;
    }

    fn show(&self) {
        if self.length == 0 {
            println!("(empty note)");
        } else {
            write(STDOUT, &self.data[..self.length]);
        }
    }

    fn help() {
        println!("Notepad commands:");
        println!("  append <text>   Append a line");
        println!("  show            Show the note");
        println!("  status          Show buffer usage");
        println!("  clear           Erase the note");
        println!("  back            Return to Mini Shell");
    }

    pub fn run(&mut self) {
        println!("In-memory notepad. Contents disappear after shutdown.");
        Self::help();

        let mut editor = LineEditor::new();
        loop {
            print!("note> ");
            let line = editor.read_line();
            let (command, argument) = split_command(line);

            match command {
                "" => {}
                "append" | "add" => self.append(argument.unwrap_or("")),
                "show" | "cat" => self.show(),
                "status" => {
                    println!("{}/{} bytes used", self.length, NOTE_CAPACITY);
                }
                "clear" => {
                    self.length = 0;
                    println!("note cleared");
                }
                "help" => Self::help(),
                "back" => return,
                _ => {
                    println!("unknown notepad command: {}", command);
                }
            }
        }
    }
}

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
