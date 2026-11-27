#![warn(clippy::all, clippy::pedantic)]
#![allow(clippy::redundant_field_names, clippy::similar_names)]

use crate::*;

mod adc;
mod and;
mod cmp;
mod eor;
mod flags;
mod lda;
mod ldh;
mod ldl;
mod ora;
mod sbc;
mod sta;
mod sth;
mod stl;
mod transfers;

struct TestMem {
    pub contents: Vec<u8>,
}

impl Peripheral for TestMem {
    fn new(size: u16) -> Self
    where
        Self: Sized,
    {
        Self {
            contents: vec![0u8; usize::from(size)],
        }
    }

    fn send(&mut self, address: u16, data: u8, write: bool) -> Result<u8, String> {
        if write {
            self.contents[usize::from(address)] = data;
            Ok(data)
        } else if address == 0xFFFE || address == 0xFFFF {
            Ok(0)
        } else {
            Ok(self.contents[usize::from(address)])
        }
    }

    fn size(&self) -> u16 {
        u16::try_from(self.contents.len()).unwrap()
    }
}

#[test]
fn test_memory() {
    let mut mem = TestMem::new(2048);

    assert_eq!(mem.size(), 2048);

    for i in 0..2048 {
        assert_eq!(
            u8::try_from(i % 256).unwrap(),
            mem.send(i, u8::try_from(i % 256).unwrap(), true).unwrap(),
        );

        assert_eq!(u8::try_from(i % 256).unwrap(), mem.contents[usize::from(i)]);

        assert_eq!(
            u8::try_from(i % 256).unwrap(),
            mem.send(i, u8::try_from(i % 256).unwrap(), false).unwrap(),
        );
    }

    for i in 0..2048 {
        assert_eq!(0u8, mem.send(i, 0u8, true).unwrap());
        assert_eq!(0u8, mem.contents[usize::from(i)]);
        assert_eq!(0u8, mem.send(i, 0u8, false).unwrap());
    }

    assert_eq!(0, mem.send(0xFFFE, 0, false).unwrap());
    assert_eq!(0, mem.send(0xFFFF, 0, false).unwrap());
}

#[test]
fn test_alu_adc() {
    let mut mem = TestMem::new(2048);
    let mut cpu = CPU::new(&mut mem);

    assert!(!cpu.get_neg());
    assert!(!cpu.get_zero());
    assert!(!cpu.get_carry());
    assert!(!cpu.get_overflow());

    cpu.a = 5;
    assert_eq!(10, cpu.alu(cpu.a, 5, 0x00, true));
    assert!(!cpu.get_neg());
    assert!(!cpu.get_zero());
    assert!(!cpu.get_carry());
    assert!(!cpu.get_overflow());

    cpu.sr = 0;

    cpu.a = 0xFF;
    assert_eq!(0, cpu.alu(cpu.a, 1, 0x00, true));
    assert!(!cpu.get_neg());
    assert!(cpu.get_zero());
    assert!(cpu.get_carry());
    assert!(!cpu.get_overflow());

    cpu.sr = 0;

    cpu.a = 127;
    assert_eq!(254, cpu.alu(cpu.a, 127, 0x00, true));
    assert!(cpu.get_neg());
    assert!(!cpu.get_zero());
    assert!(!cpu.get_carry());
    assert!(cpu.get_overflow());
}
