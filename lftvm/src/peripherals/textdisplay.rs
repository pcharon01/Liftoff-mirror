use std::io::Write;

use crate::peripherals::Peripheral;

pub struct TextDisplay {
    buffer: Vec<u8>,
    buffer_capacity: u8,
    buffer_filled: u8
}

impl Peripheral for TextDisplay {
    fn new(buffer_capacity: usize) -> Self {
        Self {
            buffer: vec![0; buffer_capacity],
            buffer_capacity: buffer_capacity as u8,
            buffer_filled: 0
        }
    }

    fn send(&mut self, address: u16, data: u8, write: bool) -> Result<u8, String> {
        if address == 0 {
            if self.buffer_filled < self.buffer_capacity {
                self.buffer.insert(self.buffer_filled as usize, data);
                self.buffer_filled += 1;
            }

            Ok(data)
        } else if address == 1{
            for c in &self.buffer {
                print!("{}", *c as char);
                std::io::stdout().flush().unwrap();
            }

            self.buffer.clear();

            self.buffer_filled = 0;

            Ok(0)
        } else {
            Err(format!("Unmapped address on TextDisplay: {}", address))
        }
    }

    fn size(&self) -> u16 {
        2
    }
}
