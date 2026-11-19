use std::time::Duration;

use super::*;

#[test]
fn test_lda_imm() {
    let mut mem = TestMem::new(2048);

    mem.send(0, OP_LDA | ADDR_IMM, true)
        .expect("Failed to write to memory");
    mem.send(1, 42, true).expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);

    cpu.run(Duration::from_millis(10), false);

    assert_eq!(42, cpu.a);
    assert!(!cpu.get_neg());
    assert!(!cpu.get_zero());

    let mut mem = TestMem::new(2048);

    mem.send(0, OP_LDA | ADDR_IMM, true)
        .expect("Failed to write to memory");
    mem.send(1, 0xFE, true).expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);

    cpu.run(Duration::from_millis(10), false);

    assert_eq!(0xFE, cpu.a);
    assert!(cpu.get_neg());
    assert!(!cpu.get_zero());

    let mut mem = TestMem::new(2048);

    mem.send(0, OP_LDA | ADDR_IMM, true)
        .expect("Failed to write to memory");
    mem.send(1, 0x00, true).expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);

    cpu.run(Duration::from_millis(10), false);

    assert_eq!(0x00, cpu.a);
    assert!(!cpu.get_neg());
    assert!(cpu.get_zero());
}

#[test]
fn test_lda_abs() {
    let mut mem = TestMem::new(2048);

    mem.send(0, OP_LDA | ADDR_ABS, true)
        .expect("Failed to write to memory");
    mem.send(1, 0x01, true).expect("Failed to write to memory");
    mem.send(2, 0x04, true).expect("Failed to write to memory");
    mem.send(0x0401, 0xAA, true)
        .expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);

    cpu.run(Duration::from_millis(10), false);

    assert_eq!(0xAA, cpu.a);
}

#[test]
fn test_lda_zp() {
    let mut mem = TestMem::new(2048);

    mem.send(0, OP_LDA | ADDR_ZP, true)
        .expect("Failed to write to memory");
    mem.send(1, 0xCA, true).expect("Failed to write to memory");
    mem.send(0xCA, 0xAA, true)
        .expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);

    cpu.run(Duration::from_millis(10), false);

    assert_eq!(0xAA, cpu.a);
}

#[test]
fn test_lda_zpl() {
    // Without zero-page wrapping
    let mut mem = TestMem::new(2048);

    mem.send(0, OP_LDA | ADDR_ZPL, true)
        .expect("Failed to write to memory");
    mem.send(1, 0xA1, true).expect("Failed to write to memory");
    mem.send(0xB3, 0xAA, true)
        .expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);
    cpu.l = 0x12;

    cpu.run(Duration::from_millis(10), false);

    assert_eq!(0xAA, cpu.a);

    // With zero-page wrapping
    let mut mem = TestMem::new(2048);

    mem.send(0, OP_LDA | ADDR_ZPL, true)
        .expect("Failed to write to memory");
    mem.send(1, 0xE5, true).expect("Failed to write to memory");
    mem.send(0xB3, 0x9C, true)
        .expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);
    cpu.l = 0xCE;

    cpu.run(Duration::from_millis(10), false);

    assert_eq!(0x9C, cpu.a);
}

#[test]
fn test_lda_abs_l() {
    // No boundary crossing
    let mut mem = TestMem::new(2048);

    mem.send(0, OP_LDA | ADDR_ABSL, true)
        .expect("Failed to write to memory");
    mem.send(1, 0xA1, true).expect("Failed to write to memory");
    mem.send(2, 0x02, true).expect("Failed to write to memory");
    mem.send(0x2B3, 0xAA, true)
        .expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);
    cpu.l = 0x12;

    cpu.run(Duration::from_millis(10), false);

    assert_eq!(0xAA, cpu.a);

    // With boundary crossing
    let mut mem = TestMem::new(2048);

    mem.send(0, OP_LDA | ADDR_ABSL, true)
        .expect("Failed to write to memory");
    mem.send(1, 0xE5, true).expect("Failed to write to memory");
    mem.send(2, 0x01, true).expect("Failed to write to memory");
    mem.send(0x2B3, 0x9C, true)
        .expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);
    cpu.l = 0xCE;

    cpu.run(Duration::from_millis(10), false);

    assert_eq!(0x9C, cpu.a);
}

#[test]
fn test_lda_abs_h() {
    // No boundary crossing
    let mut mem = TestMem::new(2048);

    mem.send(0, OP_LDA | ADDR_ABSH, true)
        .expect("Failed to write to memory");
    mem.send(1, 0xC1, true).expect("Failed to write to memory");
    mem.send(2, 0x03, true).expect("Failed to write to memory");
    mem.send(0x03D3, 0xAA, true)
        .expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);
    cpu.h = 0x12;

    cpu.run(Duration::from_millis(10), false);

    assert_eq!(0xAA, cpu.a);

    // With boundary crossing
    let mut mem = TestMem::new(2048);

    mem.send(0, OP_LDA | ADDR_ABSH, true)
        .expect("Failed to write to memory");
    mem.send(1, 0x04, true).expect("Failed to write to memory");
    mem.send(2, 0x03, true).expect("Failed to write to memory");
    mem.send(0x0400, 0x9C, true)
        .expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);
    cpu.h = 0xFC;

    cpu.run(Duration::from_millis(10), false);

    assert_eq!(0x9C, cpu.a);
}

#[test]
fn test_lda_ind_l() {
    // Without zero-page wrapping
    let mut mem = TestMem::new(2048);

    mem.send(0, OP_LDA | ADDR_INDL, true)
        .expect("Failed to write to memory");
    mem.send(1, 0x1F, true).expect("Failed to write to memory");
    mem.send(0x31, 0xCC, true)
        .expect("Failed to write to memory");
    mem.send(0x32, 0x02, true)
        .expect("Failed to write to memory");
    mem.send(0x2CC, 0xAA, true)
        .expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);
    cpu.l = 0x12;

    cpu.run(Duration::from_millis(10), false);

    assert_eq!(0xAA, cpu.a);

    // With zero-page wrapping
    let mut mem = TestMem::new(2048);

    mem.send(0, OP_LDA | ADDR_INDL, true)
        .expect("Failed to write to memory");
    mem.send(1, 0xEC, true).expect("Failed to write to memory");
    mem.send(0xD8, 0xCC, true)
        .expect("Failed to write to memory");
    mem.send(0xD9, 0x02, true)
        .expect("Failed to write to memory");
    mem.send(0x2CC, 0xAA, true)
        .expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);
    cpu.l = 0xEC;

    cpu.run(Duration::from_millis(10), false);

    assert_eq!(0xAA, cpu.a);
}

#[test]
fn test_lda_ind_h() {
    // Without page boundary crossing
    let mut mem = TestMem::new(2048);

    mem.send(0, OP_LDA | ADDR_INDH, true)
        .expect("Failed to write to memory");
    mem.send(1, 0xBE, true).expect("Failed to write to memory");
    mem.send(0xBE, 0x05, true)
        .expect("Failed to write to memory");
    mem.send(0xBF, 0x05, true)
        .expect("Failed to write to memory");
    mem.send(0x0509, 0xAA, true)
        .expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);
    cpu.h = 0x04;

    cpu.run(Duration::from_millis(10), false);

    assert_eq!(0xAA, cpu.a);

    // With page boundary crossing
    let mut mem = TestMem::new(2048);

    mem.send(0, OP_LDA | ADDR_INDH, true)
        .expect("Failed to write to memory");
    mem.send(1, 0xBE, true).expect("Failed to write to memory");
    mem.send(0xBE, 0xFC, true)
        .expect("Failed to write to memory");
    mem.send(0xBF, 0x05, true)
        .expect("Failed to write to memory");
    mem.send(0x0605, 0xAA, true)
        .expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);
    cpu.h = 0x09;

    cpu.run(Duration::from_millis(10), false);

    assert_eq!(0xAA, cpu.a);
}

#[test]
fn test_lda_cmb() {
    let mut mem = TestMem::new(2048);

    mem.send(0, OP_LDA | ADDR_CMB, true)
        .expect("Failed to write to memory");
    mem.send(0x0305, 0xAA, true)
        .expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);
    cpu.h = 0x03;
    cpu.l = 0x05;

    cpu.run(Duration::from_millis(10), false);

    assert_eq!(0xAA, cpu.a);
}
