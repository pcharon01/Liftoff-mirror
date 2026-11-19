use std::time::Duration;

use super::*;

#[test]
fn test_sta_abs() {
    let mut mem = TestMem::new(2048);

    mem.send(0, OP_STA | ADDR_ABS, true)
        .expect("Failed to write to memory");
    mem.send(1, 0x01, true).expect("Failed to write to memory");
    mem.send(2, 0x04, true).expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);
    cpu.a = 0xAA;

    cpu.run(Duration::from_millis(10), false);

    assert_eq!(0xAA, mem.send(0x0401, 0, false).unwrap());
}

#[test]
fn test_sta_zp() {
    let mut mem = TestMem::new(2048);

    mem.send(0, OP_STA | ADDR_ZP, true)
        .expect("Failed to write to memory");
    mem.send(1, 0x08, true).expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);
    cpu.a = 0xAA;

    cpu.run(Duration::from_millis(10), false);

    assert_eq!(0xAA, mem.send(0x08, 0, false).unwrap());
}

#[test]
fn test_sta_zpl() {
    // Without zero-page wrapping
    let mut mem = TestMem::new(2048);

    mem.send(0, OP_STA | ADDR_ZPL, true)
        .expect("Failed to write to memory");
    mem.send(1, 0x08, true).expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);
    cpu.l = 0x08;
    cpu.a = 0xA2;

    cpu.run(Duration::from_millis(10), true);

    assert_eq!(0xA2, mem.send(0x10, 0, false).unwrap());

    // With zero-page wrapping
    let mut mem = TestMem::new(2048);

    mem.send(0, OP_STA | ADDR_ZPL, true)
        .expect("Failed to write to memory");
    mem.send(1, 0xCD, true).expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);
    cpu.l = 0xCB;
    cpu.a = 0xA3;

    cpu.run(Duration::from_millis(10), false);

    assert_eq!(0xA3, mem.send(0x98, 0, false).unwrap());
}

#[test]
fn test_sta_abs_l() {
    // First page, no boundary crossing
    let mut mem = TestMem::new(2048);

    mem.send(0, OP_STA | ADDR_ABSL, true)
        .expect("Failed to write to memory");
    mem.send(1, 0x05, true).expect("Failed to write to memory");
    mem.send(2, 0x00, true).expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);
    cpu.l = 0x00;
    cpu.a = 0xAA;

    cpu.run(Duration::from_millis(10), false);

    assert_eq!(0xAA, mem.send(0x0005, 0, false).unwrap());

    // First page, with boundary crossing
    let mut mem = TestMem::new(2048);

    mem.send(0, OP_STA | ADDR_ABSL, true)
        .expect("Failed to write to memory");
    mem.send(1, 0xFF, true).expect("Failed to write to memory");
    mem.send(2, 0x00, true).expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);
    cpu.l = 0x02;
    cpu.a = 0xAA;

    cpu.run(Duration::from_millis(10), false);

    assert_eq!(0xAA, mem.send(0x0101, 0, false).unwrap());

    // Second page, without boundary crossing
    let mut mem = TestMem::new(2048);

    mem.send(0, OP_STA | ADDR_ABSL, true)
        .expect("Failed to write to memory");
    mem.send(1, 0x08, true).expect("Failed to write to memory");
    mem.send(2, 0x01, true).expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);
    cpu.l = 0x08;
    cpu.a = 0xAA;

    cpu.run(Duration::from_millis(10), false);

    assert_eq!(0xAA, mem.send(0x0110, 0, false).unwrap());

    // Second page, with boundary crossing
    let mut mem = TestMem::new(2048);

    mem.send(0, OP_STA | ADDR_ABSL, true)
        .expect("Failed to write to memory");
    mem.send(1, 0x01, true).expect("Failed to write to memory");
    mem.send(2, 0x02, true).expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);
    cpu.l = 0xFF;
    cpu.a = 0xAA;

    cpu.run(Duration::from_millis(10), false);

    assert_eq!(0xAA, mem.send(0x0300, 0, false).unwrap());
}

#[test]
fn test_sta_abs_h() {
    // First page, no boundary crossing
    let mut mem = TestMem::new(2048);

    mem.send(0, OP_STA | ADDR_ABSH, true)
        .expect("Failed to write to memory");
    mem.send(1, 0x05, true).expect("Failed to write to memory");
    mem.send(2, 0x00, true).expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);
    cpu.h = 0x00;
    cpu.a = 0xA4;

    cpu.run(Duration::from_millis(10), false);

    assert_eq!(0xA4, mem.send(0x0005, 0, false).unwrap());

    // First page, with boundary crossing
    let mut mem = TestMem::new(2048);

    mem.send(0, OP_STA | ADDR_ABSH, true)
        .expect("Failed to write to memory");
    mem.send(1, 0xFF, true).expect("Failed to write to memory");
    mem.send(2, 0x00, true).expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);
    cpu.h = 0x02;
    cpu.a = 0xA5;

    cpu.run(Duration::from_millis(10), false);

    assert_eq!(0xA5, mem.send(0x0101, 0, false).unwrap());

    // Second page, without boundary crossing
    let mut mem = TestMem::new(2048);

    mem.send(0, OP_STA | ADDR_ABSH, true)
        .expect("Failed to write to memory");
    mem.send(1, 0x08, true).expect("Failed to write to memory");
    mem.send(2, 0x01, true).expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);
    cpu.h = 0x08;
    cpu.a = 0xA6;

    cpu.run(Duration::from_millis(10), false);

    assert_eq!(0xA6, mem.send(0x0110, 0, false).unwrap());

    // Second page, with boundary crossing
    let mut mem = TestMem::new(2048);

    mem.send(0, OP_STA | ADDR_ABSH, true)
        .expect("Failed to write to memory");
    mem.send(1, 0x01, true).expect("Failed to write to memory");
    mem.send(2, 0x02, true).expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);
    cpu.h = 0xFF;
    cpu.a = 0xA7;

    cpu.run(Duration::from_millis(10), false);

    assert_eq!(0xA7, mem.send(0x0300, 0, false).unwrap());
}

#[test]
fn test_sta_ind_l() {
    // Without zero-page wrapping
    let mut mem = TestMem::new(2048);

    mem.send(0, OP_STA | ADDR_INDL, true)
        .expect("Failed to write to memory");
    mem.send(1, 0x05, true).expect("Failed to write to memory");
    mem.send(0x12, 0xCA, true)
        .expect("Failed to write to memory");
    mem.send(0x13, 0x01, true)
        .expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);
    cpu.l = 0x0D;
    cpu.a = 0xAA;

    cpu.run(Duration::from_millis(10), false);

    assert_eq!(0xAA, mem.send(0x01CA, 0, false).unwrap());

    // With zero-page wrapping
    let mut mem = TestMem::new(2048);

    mem.send(0, OP_STA | ADDR_INDL, true)
        .expect("Failed to write to memory");
    mem.send(1, 0x0D, true).expect("Failed to write to memory");
    mem.send(0x1A, 0xCA, true)
        .expect("Failed to write to memory");
    mem.send(0x1B, 0x01, true)
        .expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);
    cpu.l = 0x0D;
    cpu.a = 0xAB;

    cpu.run(Duration::from_millis(10), false);

    assert_eq!(0xAB, mem.send(0x01CA, 0, false).unwrap());
}

#[test]
fn test_sta_ind_h() {
    // Without page boundary crossing
    let mut mem = TestMem::new(2048);

    mem.send(0, OP_STA | ADDR_INDH, true)
        .expect("Failed to write to memory");
    mem.send(1, 0x05, true).expect("Failed to write to memory");
    mem.send(0x05, 0x01, true)
        .expect("Failed to write to memory");
    mem.send(0x06, 0x01, true)
        .expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);
    cpu.h = 0x0D;
    cpu.a = 0xAA;

    cpu.run(Duration::from_millis(10), false);

    assert_eq!(0xAA, mem.send(0x010E, 0, false).unwrap());

    // With page boundary crossing
    let mut mem = TestMem::new(2048);

    mem.send(0, OP_STA | ADDR_INDH, true)
        .expect("Failed to write to memory");
    mem.send(1, 0x05, true).expect("Failed to write to memory");
    mem.send(0x05, 0xCA, true)
        .expect("Failed to write to memory");
    mem.send(0x06, 0x01, true)
        .expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);
    cpu.h = 0xBD;
    cpu.a = 0xAA;

    cpu.run(Duration::from_millis(10), false);

    assert_eq!(0xAA, mem.send(0x0287, 0, false).unwrap());
}

#[test]
fn test_sta_cmb() {
    let mut mem = TestMem::new(2048);
    mem.send(0, OP_STA | ADDR_CMB, true)
        .expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);
    cpu.l = 0xF3;
    cpu.h = 0x05;
    cpu.a = 0xAA;

    cpu.run(Duration::from_millis(10), false);

    assert_eq!(0xAA, mem.send(0x05F3, 0, false).unwrap());
}
