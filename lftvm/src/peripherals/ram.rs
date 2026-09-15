#![warn(clippy::all, clippy::pedantic)]
#![allow(clippy::redundant_field_names)]

use cpu::peripheral::Peripheral;

pub struct RandomAccessMemories {
    contents: Vec<u8>,
}

impl Peripheral for RandomAccessMemories {
    fn new(size: u16) -> Self {
        Self {
            contents: vec![0; size as usize],
        }
    }

    fn send(&mut self, address: u16, data: u8, write: bool) -> Result<u8, String> {
        if (address as usize) < self.contents.len() {
            if write {
                self.contents[address as usize] = data;
                Ok(data)
            } else {
                Ok(self.contents[address as usize])
            }
        } else {
            Err(format!("Address {address} out of RAM range"))
        }
    }

    fn size(&self) -> u16 {
        u16::try_from(self.contents.len()).unwrap()
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_init() {
        let ram = RandomAccessMemories::new(2048);

        assert_eq!(ram.size(), 2048);

        for i in 0..2048 {
            assert_eq!(ram.contents[i], 0);
        }
    }

    #[test]
    fn test_seq_write() {
        let mut ram = RandomAccessMemories::new(2048);

        assert_eq!(ram.size(), 2048);

        for i in 0..2048 {
            assert_eq!(
                ram.send(i, u8::try_from(i % 256).unwrap(), true),
                Ok(u8::try_from(i % 256).unwrap())
            );
        }

        for i in 2049..65535 {
            assert_eq!(
                ram.send(i, u8::try_from(i % 256).unwrap(), true),
                Err(format!("Address {i} out of RAM range"))
            );
        }

        for i in 0..2048 {
            assert_eq!(ram.contents[i], u8::try_from(i % 256).unwrap());
        }
    }

    #[test]
    fn test_seq_read() {
        let mut ram = RandomAccessMemories::new(2048);

        assert_eq!(ram.size(), 2048);

        for i in 0..2048 {
            assert_eq!(
                ram.send(i, u8::try_from(i % 256).unwrap(), true),
                Ok(u8::try_from(i % 256).unwrap())
            );
        }

        for i in 2049..65535 {
            assert_eq!(
                ram.send(i, u8::try_from(i % 256).unwrap(), true),
                Err(format!("Address {i} out of RAM range"))
            );
        }

        for i in 0..2048 {
            assert_eq!(ram.send(i, 0, false), Ok(u8::try_from(i % 256).unwrap()));
        }

        for i in 2049..65535 {
            assert_eq!(
                ram.send(i, 0, false),
                Err(format!("Address {i} out of RAM range"))
            );
        }

        for i in 0..2048 {
            assert_eq!(ram.contents[i], u8::try_from(i % 256).unwrap());
        }
    }
}
