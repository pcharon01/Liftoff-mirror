use super::*;

#[test]
fn test_ora_imm() {
    let mut mem = TestMem::new(2048);

    mem.send(0, OP_ORA | ADDR_IMM, true)
        .expect("Failed to write to memory");
    mem.send(1, 0x08, true).expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);
    cpu.a = 0xE7;

    cpu.run(Duration::from_micros(10), false);

    println!("Test: AND immediate");
    assert!(cpu.a == 0xEF);
    assert!(!cpu.get_zero());
    assert!(cpu.get_neg());
}

#[test]
fn test_ora_abs() {
    let mut address = 0u16;

    while !(3..2047).contains(&address) {
        address = rand::random();
    }

    let addrl = (address & 0xFF) as u8;
    let addrh = ((address >> 8) & 0xFF) as u8;

    let mut mem = TestMem::new(2048);
    mem.send(0, OP_ORA | ADDR_ABS, true)
        .expect("Failed to write to memory");
    mem.send(1, addrl, true).expect("Failed to write to memory");
    mem.send(2, addrh, true).expect("Failed to write to memory");
    mem.send(address, 0x08, true)
        .expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);
    cpu.a = 0xE7;

    cpu.run(Duration::from_micros(10), false);

    println!("Test: AND absolute");

    assert!(cpu.a == 0xEF);
    assert!(!cpu.get_zero());
    assert!(cpu.get_neg());
}

#[test]
fn test_ora_zp() {
    let mut zp = 0u8;

    while zp < 2 {
        zp = rand::random();
    }

    let mut mem = TestMem::new(2048);
    mem.send(0, OP_ORA | ADDR_ZP, true)
        .expect("Failed to write to memory");
    mem.send(1, zp, true).expect("Failed to write to memory");
    mem.send(u16::from(zp), 0x08, true)
        .expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);
    cpu.a = 0xE7;

    cpu.run(Duration::from_micros(10), false);

    println!("Test: AND zeropage");

    assert!(cpu.a == 0xEF);
    assert!(!cpu.get_zero());
    assert!(cpu.get_neg());
}

#[test]
fn test_ora_zpl() {
    let mut zp = 0u8;
    let mut l = 0u8;

    while zp.overflowing_add(l).0 < 2 {
        l = rand::random();
        zp = rand::random();
    }

    let mut mem = TestMem::new(2048);
    mem.send(0, OP_ORA | ADDR_ZPL, true)
        .expect("Failed to write to memory");
    mem.send(1, zp, true).expect("Failed to write to memory");
    mem.send(u16::from(l.overflowing_add(zp).0), 0x08, true)
        .expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);
    cpu.a = 0xE7;
    cpu.l = l;

    cpu.run(Duration::from_micros(10), false);

    println!("Test: AND zeropage L");

    assert!(cpu.a == 0xEF);
    assert!(!cpu.get_zero());
    assert!(cpu.get_neg());
}

#[test]
fn test_ora_abs_l() {
    let mut address = 0u16;
    let mut l = 0u8;

    while !(3..2047).contains(&address.overflowing_add(u16::from(l)).0) {
        address = rand::random();
        l = rand::random();
    }

    let addrl = (address & 0xFF) as u8;
    let addrh = ((address >> 8) & 0xFF) as u8;

    let mut mem = TestMem::new(2048);
    mem.send(0, OP_ORA | ADDR_ABSL, true)
        .expect("Failed to write to memory");
    mem.send(1, addrl, true).expect("Failed to write to memory");
    mem.send(2, addrh, true).expect("Failed to write to memory");
    mem.send(address.overflowing_add(u16::from(l)).0, 0x08, true)
        .expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);
    cpu.a = 0xE7;
    cpu.l = l;

    cpu.run(Duration::from_micros(10), false);

    println!("Test: AND absolute L");

    assert!(cpu.a == 0xEF);
    assert!(!cpu.get_zero());
    assert!(cpu.get_neg());
}

#[test]
fn test_ora_abs_h() {
    let mut address = 0u16;
    let mut h = 0u8;

    while !(3..2047).contains(&address.overflowing_add(u16::from(h)).0) {
        address = rand::random();
        h = rand::random();
    }

    let addrl = (address & 0xFF) as u8;
    let addrh = ((address >> 8) & 0xFF) as u8;

    let mut mem = TestMem::new(2048);
    mem.send(0, OP_ORA | ADDR_ABSH, true)
        .expect("Failed to write to memory");
    mem.send(1, addrl, true).expect("Failed to write to memory");
    mem.send(2, addrh, true).expect("Failed to write to memory");
    mem.send(address.overflowing_add(u16::from(h)).0, 0x08, true)
        .expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);
    cpu.a = 0xE7;
    cpu.h = h;

    cpu.run(Duration::from_micros(10), false);

    println!("Test: AND absolute h");

    assert!(cpu.a == 0xEF);
    assert!(!cpu.get_zero());
    assert!(cpu.get_neg());
}

#[test]
fn test_ora_ind_l() {
    let mut address = 0u16;
    let mut base_zp = 0u8;
    let mut l = 0u8;

    while !(2..254).contains(&base_zp.overflowing_add(l).0) {
        base_zp = rand::random();
        l = rand::random();
    }

    while !(3..2047).contains(&address) {
        address = rand::random();
    }

    let addrl = (address & 0xFF) as u8;
    let addrh = ((address >> 8) & 0xFF) as u8;

    let mut mem = TestMem::new(2048);
    mem.send(0, OP_ORA | ADDR_INDL, true)
        .expect("Failed to write to memory");
    mem.send(1, base_zp, true)
        .expect("Failed to write to memory");
    mem.send(u16::from(base_zp.overflowing_add(l).0), addrl, true)
        .expect("Failed to write to memory");
    mem.send(
        u16::from(base_zp.overflowing_add(l).0.overflowing_add(1).0),
        addrh,
        true,
    )
    .expect("Failed to write to memory");
    mem.send(address, 0x08, true)
        .expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);
    cpu.a = 0xE7;
    cpu.l = l;

    cpu.run(Duration::from_micros(10), false);

    println!("Test: AND indirect l");

    assert!(cpu.a == 0xEF);
    assert!(!cpu.get_zero());
    assert!(cpu.get_neg());
}

#[test]
fn test_ora_ind_h() {
    let mut address = 0u16;
    let mut base_zp = 0u8;
    let mut h = 0u8;

    while !(2..254).contains(&base_zp) {
        base_zp = rand::random();
    }

    while !(256..2046).contains(&address.overflowing_add(u16::from(h)).0) {
        address = rand::random();
        h = rand::random();
    }

    let addrl = (address & 0xFF) as u8;
    let addrh = ((address >> 8) & 0xFF) as u8;

    let mut mem = TestMem::new(2048);
    mem.send(0, OP_ORA | ADDR_INDH, true)
        .expect("Failed to write to memory");
    mem.send(1, base_zp, true)
        .expect("Failed to write to memory");
    mem.send(u16::from(base_zp), addrl, true)
        .expect("Failed to write to memory");
    mem.send(u16::from(base_zp.overflowing_add(1).0), addrh, true)
        .expect("Failed to write to memory");
    mem.send(address.overflowing_add(u16::from(h)).0, 0x08, true)
        .expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);
    cpu.a = 0xE7;
    cpu.h = h;

    cpu.run(Duration::from_micros(10), false);

    println!("Test: AND indirect H");

    assert!(cpu.a == 0xEF);
    assert!(!cpu.get_zero());
    assert!(cpu.get_neg());
}

#[test]
fn test_ora_cmb() {
    let mut address = 0u16;

    while !(3..2047).contains(&address) {
        address = rand::random();
    }

    let addrl = (address & 0xFF) as u8;
    let addrh = ((address >> 8) & 0xFF) as u8;

    let mut mem = TestMem::new(2048);
    mem.send(0, OP_ORA | ADDR_CMB, true)
        .expect("Failed to write to memory");
    mem.send(address, 0x08, true)
        .expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);
    cpu.a = 0xE7;
    cpu.l = addrl;
    cpu.h = addrh;

    cpu.run(Duration::from_micros(10), false);

    println!("Test: AND combined");

    assert!(cpu.a == 0xEF);
    assert!(!cpu.get_zero());
    assert!(cpu.get_neg());
}
