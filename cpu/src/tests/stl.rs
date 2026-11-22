use super::*;

#[test]
fn test_stl_abs() {
    let mut address = 0u16;

    for l in 0..=255 {
        while !(3..2047).contains(&address) {
            address = rand::random();
        }

        let addrl = (address & 0xFF) as u8;
        let addrh = ((address >> 8) & 0xFF) as u8;

        let mut mem = TestMem::new(2048);
        mem.send(0, OP_STL | ADDR_ABS, true)
            .expect("Failed to write to memory");
        mem.send(1, addrl, true).expect("Failed to write to memory");
        mem.send(2, addrh, true).expect("Failed to write to memory");

        let mut cpu = CPU::new(&mut mem);
        cpu.l = l;

        cpu.run(Duration::from_micros(10), false);

        println!("Test: STL ABS");

        assert!(mem.send(address, 0, false).unwrap() == l);
    }
}

#[test]
fn test_stl_zp() {
    let mut zp = 0u8;

    for l in 0..=255 {
        while !(2..=255).contains(&zp) {
            zp = rand::random();
        }

        let mut mem = TestMem::new(2048);
        mem.send(0, OP_STL | ADDR_ZP, true)
            .expect("Failed to write to memory");
        mem.send(1, zp, true).expect("Failed to write to memory");

        let mut cpu = CPU::new(&mut mem);
        cpu.l = l;

        cpu.run(Duration::from_micros(10), false);

        println!("Test: STL zeropage");

        assert!(mem.send(u16::from(zp), 0, false).unwrap() == l);
    }
}

#[test]
fn test_stl_zph() {
    let mut zp = 0u8;
    let mut h = 0u8;

    for l in 0..=255 {
        while !(2..=255).contains(&zp.overflowing_add(h).0) {
            zp = rand::random();
            h = rand::random();
        }

        let mut mem = TestMem::new(2048);
        mem.send(0, OP_STL | ADDR_ZPH, true)
            .expect("Failed to write to memory");
        mem.send(1, zp, true).expect("Failed to write to memory");

        let mut cpu = CPU::new(&mut mem);
        cpu.l = l;
        cpu.h = h;

        cpu.run(Duration::from_micros(10), false);

        println!("Test: STL ZPH");

        assert!(
            mem.send(u16::from(zp.overflowing_add(h).0), 0, false)
                .unwrap()
                == l
        );
    }
}
