use super::*;

#[test]
fn test_ldl_imm() {
    for l in 0..=255 {
        let mut mem = TestMem::new(2048);
        mem.send(0, OP_LDL | ADDR_IMM, true)
            .expect("Failed to write to memory");
        mem.send(1, l, true).expect("Failed to write to memory");

        let mut cpu = CPU::new(&mut mem);
        cpu.run(Duration::from_micros(10), false);

        println!("Test: LDL immediate");

        assert!(
            cpu.l == l,
            "Unexpected l: expected {l:02X}, got {:02X}",
            cpu.l
        );
        assert!(cpu.get_zero() == (l == 0));
        assert!(cpu.get_neg() == (l & 0x80 != 0));
    }
}

#[test]
fn test_ldl_abs() {
    let mut address = 0u16;

    for l in 0..=255 {
        while !(3..2047).contains(&address) {
            address = rand::random();
        }

        let addrl = (address & 0xFF) as u8;
        let addrh = ((address >> 8) & 0xFF) as u8;

        let mut mem = TestMem::new(2048);
        mem.send(0, OP_LDL | ADDR_ABS, true)
            .expect("Failed to write to memory");
        mem.send(1, addrl, true).expect("Failed to write to memory");
        mem.send(2, addrh, true).expect("Failed to write to memory");
        mem.send(address, l, true)
            .expect("Failed to write to memory");

        let mut cpu = CPU::new(&mut mem);
        cpu.run(Duration::from_micros(10), false);

        println!("Test: LDL absolute");

        assert!(
            cpu.l == l,
            "Unexpected l: expected {l:02X}, got {:02X}",
            cpu.l
        );
        assert!(cpu.get_zero() == (l == 0));
        assert!(cpu.get_neg() == (l & 0x80 != 0));
    }
}

#[test]
fn test_ldl_zp() {
    let mut zp = 0u8;

    for l in 0..=255 {
        while !(3..=255).contains(&zp) {
            zp = rand::random();
        }

        let mut mem = TestMem::new(2048);
        mem.send(0, OP_LDL | ADDR_ZP, true)
            .expect("Failed to write to memory");
        mem.send(1, zp, true).expect("Failed to write to memory");
        mem.send(u16::from(zp), l, true)
            .expect("Failed to write to memory");

        let mut cpu = CPU::new(&mut mem);
        cpu.run(Duration::from_micros(10), false);

        println!("Test: LDL absolute");

        assert!(
            cpu.l == l,
            "Unexpected l: expected {l:02X}, got {:02X}",
            cpu.l
        );
        assert!(cpu.get_zero() == (l == 0));
        assert!(cpu.get_neg() == (l & 0x80 != 0));
    }
}

#[test]
fn test_ldl_zph() {
    let mut zp = 0u8;
    let mut h = 0u8;

    for l in 0..=255 {
        while !(2..255).contains(&zp.overflowing_add(h).0) {
            zp = rand::random();
            h = rand::random();
        }

        let mut mem = TestMem::new(2048);
        mem.send(0, OP_LDL | ADDR_ZPH, true)
            .expect("Failed to write to memory");
        mem.send(1, zp, true).expect("Failed to write memory");
        mem.send(u16::from(zp.overflowing_add(h).0), l, true)
            .expect("Failed to write to memory");

        let mut cpu = CPU::new(&mut mem);
        cpu.h = h;

        cpu.run(Duration::from_micros(10), false);

        println!("Test: LDL zeropage h");

        assert!(
            cpu.l == l,
            "Unexpected l: expected {l:02X}, got {:02X}",
            cpu.l
        );
        assert!(cpu.get_zero() == (l == 0));
        assert!(cpu.get_neg() == (l & 0x80 != 0));
    }
}

#[test]
fn test_ldl_absh() {
    let mut address = 0u16;
    let mut h = 0u8;

    for l in 0..=255 {
        while !(3..2047).contains(&address.overflowing_add(u16::from(h)).0) {
            address = rand::random();
            h = rand::random();
        }

        let addrl = (address & 0xFF) as u8;
        let addrh = ((address >> 8) & 0xFF) as u8;

        let mut mem = TestMem::new(2048);
        mem.send(0, OP_LDL | ADDR_ABSH, true)
            .expect("Failed to write to memory");
        mem.send(1, addrl, true).expect("Failed to write to memory");
        mem.send(2, addrh, true).expect("Failed to write to memory");
        mem.send(address.overflowing_add(u16::from(h)).0, l, true)
            .expect("Failed to write to memory");

        let mut cpu = CPU::new(&mut mem);
        cpu.h = h;

        cpu.run(Duration::from_micros(10), false);

        println!("Test: LDL absolute h");

        assert!(
            cpu.l == l,
            "Unexpected l: expected {l:02X}, got {:02X}",
            cpu.l
        );
        assert!(cpu.get_zero() == (l == 0));
        assert!(cpu.get_neg() == (l & 0x80 != 0));
    }
}

#[test]
fn test_ldl_cmb() {
    let mut address = 0u16;

    for l in 0..=255 {
        while !(1..2047).contains(&address) {
            address = rand::random();
        }

        let addrl = (address & 0xFF) as u8;
        let addrh = ((address >> 8) & 0xFF) as u8;

        let mut mem = TestMem::new(2048);
        mem.send(0, OP_LDL | ADDR_CMB, true)
            .expect("Failed to write to memory");
        mem.send(address, l, true)
            .expect("Failed to write to memory");

        let mut cpu = CPU::new(&mut mem);
        cpu.l = addrl;
        cpu.h = addrh;

        cpu.run(Duration::from_micros(10), false);

        println!("Test: LDL combined");

        assert!(
            cpu.l == l,
            "Unexpected l: expected {l:02X}, got {:02X}",
            cpu.l
        );
        assert!(cpu.get_zero() == (l == 0));
        assert!(cpu.get_neg() == (l & 0x80 != 0));
    }
}
