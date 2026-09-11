#![warn(clippy::all, clippy::pedantic)]
#![allow(clippy::redundant_field_names)]

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};

use cpu::peripheral::Peripheral;

pub struct ReadOnlyMemory {
    contents: Vec<u8>,
}

impl Peripheral for ReadOnlyMemory {
    fn new(size: u16) -> Self {
        Self {
            contents: vec![0; size as usize],
        }
    }

    fn send(&mut self, address: u16, _data: u8, _write: bool) -> Result<u8, String> {
        if (address as usize) < self.contents.len() {
            Ok(self.contents[address as usize])
        } else {
            Err(format!("Address {address} out of ROM range"))
        }
    }

    fn size(&self) -> u16 {
        u16::try_from(self.contents.len()).unwrap()
    }
}

impl ReadOnlyMemory {
    pub fn load_bytes(&mut self, filename: String) -> Result<usize, std::io::Error> {
        let mut f = File::open(filename)?;
        f.seek(SeekFrom::Start(0))?;
        f.read(&mut self.contents)
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_init() {
        let rom = ReadOnlyMemory::new(32768);

        assert_eq!(rom.size(), 32768);

        for i in 0..32768 {
            assert_eq!(rom.contents[i], 0);
        }
    }
}
