#![warn(clippy::all, clippy::pedantic)]
#![allow(clippy::redundant_field_names)]

use std::collections::VecDeque;

use cpu::peripheral::Peripheral;

pub struct TextDisplay {
    buffer: VecDeque<u8>,
    buffer_capacity: u8,
}

impl Peripheral for TextDisplay {
    fn new(buffer_capacity: u16) -> Self {
        Self {
            buffer: VecDeque::with_capacity(buffer_capacity as usize),
            buffer_capacity: u8::try_from(buffer_capacity).unwrap(),
        }
    }

    fn send(&mut self, address: u16, data: u8, _write: bool) -> Result<u8, String> {
        if address == 0 {
            if self.buffer.len() < self.buffer_capacity as usize {
                self.buffer.push_back(data);
            }

            Ok(data)
        } else if address == 1 {
            while !self.buffer.is_empty() {
                print!("{}", self.buffer.pop_front().unwrap() as char);
            }

            Ok(0)
        } else {
            Err(format!("Unmapped address on TextDisplay: {address}"))
        }
    }

    fn size(&self) -> u16 {
        2
    }
}
