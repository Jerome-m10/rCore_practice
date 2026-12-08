use core::hint::spin_loop;
use user_lib::read;

const LINE_BUFFER_SIZE: usize = 256;

pub struct LineEditor {
    buffer: [u8; LINE_BUFFER_SIZE],
    length: usize,
}

impl LineEditor {
    pub const fn new() -> Self {
        Self {
            buffer: [0; LINE_BUFFER_SIZE],
            length: 0,
        }
    }

    pub fn read_line(&mut self) -> &str {
        self.length = 0;
        loop {
            let mut byte = [0u8; 1];
            if read(0, &mut byte) <= 0 {
                spin_loop();
                continue;
            }

            match byte[0] {
                b'\r' | b'\n' => {
                    println!("");
                    return core::str::from_utf8(&self.buffer[..self.length]).unwrap_or("");
                }
                8 | 127 => {
                    if self.length != 0 {
                        self.length -= 1;
                        print!("\x08 \x08");
                    }
                }
                b'\t' => {
                    if self.length == LINE_BUFFER_SIZE {
                        print!("\x07");
                    } else {
                        self.buffer[self.length] = b' ';
                        self.length += 1;
                        print!(" ");
                    }
                }
                0x20..=0x7e => {
                    if self.length == LINE_BUFFER_SIZE {
                        print!("\x07");
                    } else {
                        self.buffer[self.length] = byte[0];
                        self.length += 1;
                        print!("{}", byte[0] as char);
                    }
                }
                _ => {}
            }
        }
    }
}
