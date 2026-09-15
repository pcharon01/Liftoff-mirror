#![warn(clippy::all, clippy::pedantic)]
#![allow(clippy::redundant_field_names)]

use cpu::peripheral::Peripheral;

struct AddressDecoderPeripheral {
    peripheral: Box<dyn Peripheral>,
    start_address: u16,
    end_address: u16,
}

impl AddressDecoderPeripheral {
    fn new(peripheral: Box<dyn Peripheral>, start_address: u16, end_address: u16) -> Self {
        Self {
            peripheral: peripheral,
            start_address: start_address,
            end_address: end_address,
        }
    }

    fn send(&mut self, address: u16, data: u8, write: bool) -> Result<u8, String> {
        self.peripheral
            .send(address - self.start_address, data, write)
    }
}

pub struct AddressDecoder {
    peripherals: Vec<AddressDecoderPeripheral>,
}

impl AddressDecoder {
    pub fn register_peripheral(&mut self, peripheral: Box<dyn Peripheral>, start_address: u16) {
        let end_address = start_address.overflowing_add(peripheral.size() - 1).0;

        self.peripherals.push(AddressDecoderPeripheral::new(
            peripheral,
            start_address,
            end_address,
        ));
    }
}

impl Peripheral for AddressDecoder {
    fn new(_size: u16) -> Self {
        Self {
            peripherals: Vec::new(),
        }
    }

    fn send(&mut self, address: u16, data: u8, write: bool) -> Result<u8, String> {
        for peripheral in &mut self.peripherals {
            if address >= peripheral.start_address && address <= peripheral.end_address {
                return peripheral.send(address, data, write);
            }
        }

        Err(format!(
            "Address 0x{address:04X} not mapped to any peripheral"
        ))
    }

    fn size(&self) -> u16 {
        u16::MAX
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::peripherals::ram::RandomAccessMemories;

    #[test]
    fn test_init() {
        let adec = AddressDecoder::new(0);
        assert_eq!(adec.peripherals.len(), 0);
    }

    #[test]
    fn test_register() {
        let mut adec = AddressDecoder::new(0);

        let ram1 = RandomAccessMemories::new(16);
        let ram2 = RandomAccessMemories::new(24);

        adec.register_peripheral(Box::new(ram1), 0x00);
        adec.register_peripheral(Box::new(ram2), 0x10);

        assert_eq!(adec.peripherals[0].start_address, 0);
        assert_eq!(adec.peripherals[0].end_address, 15);

        assert_eq!(adec.peripherals[1].start_address, 16);
        assert_eq!(adec.peripherals[1].end_address, 39);

        for i in 0..=65535 {
            if i < 40 {
                assert_eq!(adec.send(i, 0, false), Ok(0));
            } else {
                assert_eq!(
                    adec.send(i, 0, false),
                    Err(format!("Address 0x{i:04X} not mapped to any peripheral"))
                );
            }
        }
    }

    #[test]
    fn test_read_write() {
        let mut adec = AddressDecoder::new(0);

        let ram1 = RandomAccessMemories::new(16);
        let ram2 = RandomAccessMemories::new(24);

        adec.register_peripheral(Box::new(ram1), 0x00);
        adec.register_peripheral(Box::new(ram2), 0x10);

        for i in 0..16 {
            assert_eq!(
                adec.send(i, u8::try_from(i).unwrap(), true),
                Ok(u8::try_from(i).unwrap())
            );
        }

        for i in 0..=65535 {
            if i < 16 {
                assert_eq!(adec.send(i, 0, false), Ok(u8::try_from(i).unwrap()));
            } else if i < 40 {
                assert_eq!(adec.send(i, 0, false), Ok(0));
            } else {
                assert_eq!(
                    adec.send(i, 0, false),
                    Err(format!("Address 0x{i:04X} not mapped to any peripheral"))
                );
            }
        }

        for i in 0..24 {
            assert_eq!(
                adec.send(16 + i, u8::try_from(i).unwrap(), true),
                Ok(u8::try_from(i).unwrap())
            );
        }

        for i in 0..=65535 {
            if i < 16 {
                assert_eq!(adec.send(i, 0, false), Ok(u8::try_from(i).unwrap()));
            } else if i < 40 {
                assert_eq!(adec.send(i, 0, false), Ok(u8::try_from(i - 16).unwrap()));
            } else {
                assert_eq!(
                    adec.send(i, 0, false),
                    Err(format!("Address 0x{i:04X} not mapped to any peripheral"))
                );
            }
        }
    }
}
