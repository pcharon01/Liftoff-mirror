use super::*;

#[test]
fn test_ldh_imm() {
    for h in 0..=255 {
        let mut mem = TestMem::new(2048);
        mem.send(0, OP_LDH | ADDR_IMM, true)
            .expect("Failed to write to memory");
        mem.send(1, h, true).expect("Failed to write to memory");

        let mut cpu = CPU::new(&mut mem);

        cpu.run(Duration::from_micros(10), false);

        println!("Test: LDH immediate");

        assert!(
            cpu.h == h,
            "Unexpected h: expected {h:02X}, got {:02X}",
            cpu.h
        );
        assert!(cpu.get_zero() == (h == 0));
        assert!(cpu.get_neg() == (h & 0x80 != 0));
    }
}

#[test]
fn test_ldh_abs() {
    let mut address = 0u16;

    for h in 0..=255 {
        while !(3..2047).contains(&address) {
            address = rand::random();
        }

        let addrl = (address & 0xFF) as u8;
        let addrh = ((address >> 8) & 0xFF) as u8;

        let mut mem = TestMem::new(2048);
        mem.send(0, OP_LDH | ADDR_ABS, true)
            .expect("Failed to write to memory");
        mem.send(1, addrl, true).expect("Failed to write to memory");
        mem.send(2, addrh, true).expect("Failed to write to memory");
        mem.send(address, h, true)
            .expect("Failed to write to memory");

        let mut cpu = CPU::new(&mut mem);
        cpu.run(Duration::from_micros(10), false);

        println!("Test: LDH absolute");

        assert!(
            cpu.h == h,
            "Unexpected h: expected {h:02X}, got {:02X}",
            cpu.h
        );
        assert!(cpu.get_zero() == (h == 0));
        assert!(cpu.get_neg() == (h & 0x80 != 0));
    }
}

#[test]
fn test_ldh_zp() {
    let mut zp = 0u8;

    for h in 0..=255 {
        while !(2..=255).contains(&zp) {
            zp = rand::random();
        }

        let mut mem = TestMem::new(2048);
        mem.send(0, OP_LDH | ADDR_ABS, true)
            .expect("Failed to write to memory");
        mem.send(1, zp, true).expect("Failed to write to memory");
        mem.send(u16::from(zp), h, true)
            .expect("Failed to write to memory");

        let mut cpu = CPU::new(&mut mem);
        cpu.run(Duration::from_micros(10), false);

        println!("Test: LDH zero page");

        assert!(
            cpu.h == h,
            "Unexpected h: expected {h:02X}, got {:02X}",
            cpu.h
        );
        assert!(cpu.get_zero() == (h == 0));
        assert!(cpu.get_neg() == (h & 0x80 != 0));
    }
}

#[test]
fn test_ldh_zpl() {
    let mut zp = 0u8;
    let mut l = 0u8;

    for h in 0..=255 {
        while !(2..=255).contains(&zp.overflowing_add(l).0) {
            zp = rand::random();
            l = rand::random();
        }

        let mut mem = TestMem::new(2048);
        mem.send(0, OP_LDH | ADDR_ZPL, true)
            .expect("Failed to write to memory");
        mem.send(1, zp, true).expect("Failed to write to memory");
        mem.send(u16::from(zp.overflowing_add(l).0), h, true)
            .expect("Failed to write to memory");

        let mut cpu = CPU::new(&mut mem);
        cpu.l = l;

        cpu.run(Duration::from_micros(10), false);

        println!("Test: LDH zero page L");
        assert!(
            cpu.h == h,
            "Unexpected h: expected {h:02X}, got {:02X}",
            cpu.h
        );
        assert!(cpu.get_zero() == (h == 0));
        assert!(cpu.get_neg() == (h & 0x80 != 0));
    }
}

#[test]
fn test_ldh_absl() {
    let mut address = 0u16;
    let mut l = 0u8;

    for h in 0..=255 {
        while !(3..2047).contains(&address.overflowing_add(u16::from(l)).0) {
            address = rand::random();
            l = rand::random();
        }

        let addrl = (address & 0xFF) as u8;
        let addrh = ((address >> 8) & 0xFF) as u8;

        let mut mem = TestMem::new(2048);
        mem.send(0, OP_LDH | ADDR_ABSL, true)
            .expect("Failed to write to memory");
        mem.send(1, addrl, true).expect("Failed to write to memory");
        mem.send(2, addrh, true).expect("Failed to write to memory");
        mem.send(address.overflowing_add(u16::from(l)).0, h, true)
            .expect("Failed to write to memory");

        let mut cpu = CPU::new(&mut mem);
        cpu.l = l;

        cpu.run(Duration::from_micros(10), true);

        println!("Test: LDH absolute h");

        assert!(
            cpu.h == h,
            "Unexpected h: expected {h:02X}, got {:02X}",
            cpu.h
        );
        assert!(cpu.get_zero() == (h == 0));
        assert!(cpu.get_neg() == (h & 0x80 != 0));
    }
}

#[test]
fn test_ldh_cmb() {
    let mut address = 0u16;

    for h in 0..=255 {
        while !(2..2047).contains(&address) {
            address = rand::random();
        }

        let addrl = (address & 0xFF) as u8;
        let addrh = ((address >> 8) & 0xFF) as u8;

        let mut mem = TestMem::new(2048);
        mem.send(0, OP_LDH | ADDR_CMB, true)
            .expect("Failed to write to memory");
        mem.send(address, h, true)
            .expect("Failed to write to memory");

        let mut cpu = CPU::new(&mut mem);
        cpu.l = addrl;
        cpu.h = addrh;

        cpu.run(Duration::from_micros(10), false);

        println!("Test: LDH combined");

        assert!(
            cpu.h == h,
            "Unexpected h: expected {h:02X}, got {:02X}",
            cpu.h
        );
        assert!(cpu.get_zero() == (h == 0));
        assert!(cpu.get_neg() == (h & 0x80 != 0));
    }
}
