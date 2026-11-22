use super::*;

#[test]
fn test_sth_abs() {
    let mut address = 0u16;

    for h in 0..=255 {
        while !(2..2047).contains(&address) {
            address = rand::random();
        }

        let addrl = (address & 0xFF) as u8;
        let addrh = ((address >> 8) & 0xFF) as u8;

        let mut mem = TestMem::new(2048);
        mem.send(0, OP_STH | ADDR_ABS, true)
            .expect("Failed to write to memory");
        mem.send(1, addrl, true).expect("Failed to write to memory");
        mem.send(2, addrh, true).expect("Failed to write to memory");

        let mut cpu = CPU::new(&mut mem);
        cpu.h = h;

        cpu.run(Duration::from_micros(10), false);

        println!("Test: STH absolute");

        assert!(mem.send(address, 0, false).unwrap() == h);
    }
}

#[test]
fn test_sth_zp() {
    let mut zp = 0u8;

    for h in 0..=255 {
        while !(2..255).contains(&zp) {
            zp = rand::random();
        }

        let mut mem = TestMem::new(2048);
        mem.send(0, OP_STH | ADDR_ZP, true)
            .expect("Failed to write to memory");
        mem.send(1, zp, true).expect("Failed to write to memory");

        let mut cpu = CPU::new(&mut mem);
        cpu.h = h;

        cpu.run(Duration::from_micros(10), false);

        println!("Test: STH zeropage");

        assert!(mem.send(u16::from(zp), 0, false).unwrap() == h);
    }
}

#[test]
fn test_sth_zpl() {
    let mut zp = 0u8;
    let mut l = 0u8;

    for h in 0..=255 {
        while !(2..=255).contains(&zp.overflowing_add(l).0) {
            zp = rand::random();
            l = rand::random();
        }

        let mut mem = TestMem::new(2048);
        mem.send(0, OP_STH | ADDR_ZPL, true)
            .expect("Failed to write to memory");
        mem.send(1, zp, true).expect("Failed to write to memory");

        let mut cpu = CPU::new(&mut mem);
        cpu.h = h;
        cpu.l = l;

        cpu.run(Duration::from_micros(10), false);

        println!("Test: STH ZPL");

        assert!(
            mem.send(u16::from(zp.overflowing_add(l).0), 0, false)
                .unwrap()
                == h
        );
    }
}
