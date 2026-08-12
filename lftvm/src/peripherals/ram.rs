use cpu::peripheral::Peripheral;

pub struct RandomAccessMemories {
    contents: Vec<u8>
}

impl Peripheral for RandomAccessMemories {
    fn new(size: u16) -> Self {
        Self {
            contents: vec![0; size as usize]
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
        self.contents.len() as u16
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
            assert_eq!(ram.send(i, (i % 256) as u8, true), Ok((i % 256) as u8));
        }

        for i in 2049..65535 {
            assert_eq!(
                ram.send(i, (i % 256) as u8, true),
                Err(format!("Address {i} out of RAM range"))
            );
        }

        for i in 0..2048 {
            assert_eq!(ram.contents[i], (i % 256) as u8);
        }
    }

    #[test]
    fn test_seq_read() {
        let mut ram = RandomAccessMemories::new(2048);

        assert_eq!(ram.size(), 2048);

        for i in 0..2048 {
            assert_eq!(ram.send(i, (i % 256) as u8, true), Ok((i % 256) as u8));
        }

        for i in 2049..65535 {
            assert_eq!(
                ram.send(i, (i % 256) as u8, true),
                Err(format!("Address {i} out of RAM range"))
            );
        }

        for i in 0..2048 {
            assert_eq!(ram.send(i, 0, false), Ok((i % 256) as u8));
        }

        for i in 2049..65535 {
            assert_eq!(
                ram.send(i, 0, false),
                Err(format!("Address {i} out of RAM range"))
            );
        }

        for i in 0..2048 {
            assert_eq!(ram.contents[i], (i % 256) as u8);
        }
    }
}
