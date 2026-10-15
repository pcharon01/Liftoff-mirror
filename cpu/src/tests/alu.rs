use std::{assert_eq, time::Duration};

use super::*;

#[test]
fn test_adc_imm() {
    // No carry, no overflow
    let mut mem = TestMem::new(2048);
    mem.send(0, OP_ADC | ADDR_IMM, true).expect("Failed to write to memory");
    mem.send(1, 0xA0, true).expect("Failed to write to  memory");

    let mut cpu = CPU::new(&mut mem);
    cpu.a = 0x0A;

    cpu.run(Duration::from_millis(10), false);

    assert_eq!(0xAA, cpu.a);
    assert!(!cpu.get_carry());
    assert!(!cpu.get_overflow());

    // Carry, no overflow
    let mut mem = TestMem::new(2048);
    mem.send(0, OP_ADC | ADDR_IMM, true).expect("Failed to write to memory");
    mem.send(1, 0xCC, true).expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);
    cpu.a = 0xCC;

    cpu.run(Duration::from_millis(10), false);

    assert_eq!(0x98, cpu.a);
    assert!(cpu.get_carry());
    assert!(!cpu.get_overflow());

    // No carry, overflow
    let mut mem = TestMem::new(2048);
    mem.send(0, OP_ADC | ADDR_IMM, true).expect("Failed to write to memory");
    mem.send(1, 0x75, true).expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);
    cpu.a = 0x65;

    cpu.run(Duration::from_millis(10), false);

    assert_eq!(0xDA, cpu.a);
    assert!(!cpu.get_carry());
    assert!(cpu.get_overflow());

    // Carry, overflow
    let mut mem = TestMem::new(2048);
    mem.send(0, OP_ADC | ADDR_IMM, true).expect("Failed to write to memory");
    mem.send(1, 0xAA, true).expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);
    cpu.a = 0xAA;

    cpu.run(Duration::from_millis(10), false);

    assert_eq!(0x54, cpu.a);
    assert!(cpu.get_carry());
    assert!(cpu.get_overflow());
}

#[test]
fn test_adc_abs() {
    let mut mem = TestMem::new(2048);
    mem.send(0, OP_ADC | ADDR_ABS, true).expect("Failed to write to memory");
    mem.send(1, 0xCC, true).expect("Failed to write to memory");
    mem.send(2, 0x04, true).expect("Failed to write to memory");
    mem.send(0x04CC, 0xA1, true).expect("Failed to write to  memory");

    let mut cpu = CPU::new(&mut mem);
    cpu.a = 0x09;

    cpu.run(Duration::from_micros(10), false);

    assert_eq!(0xAA, cpu.a);
}

#[test]
fn test_adc_zp() {
    let mut mem = TestMem::new(2048);
    mem.send(0, OP_ADC | ADDR_ZP, true).expect("Failed to write to memory");
    mem.send(1, 0xCA, true).expect("Failed to write to memory");
    mem.send(0xCA, 0xA2, true).expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);
    cpu.a = 0x08;

    cpu.run(Duration::from_millis(10), false);

    assert_eq!(0xAA, cpu.a);
}

#[test]
fn test_adc_zpl() {
    let mut mem = TestMem::new(2048);
    mem.send(0, OP_ADC | ADDR_ZPL, true).expect("Failed to write to memory");
    mem.send(1, 0xBA, true).expect("Failed to write to memory");
    mem.send(0x63, 0xA3, true).expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);
    cpu.a = 0x07;
    cpu.l = 0xA9;

    cpu.run(Duration::from_millis(10), false);

    assert_eq!(0xAA, cpu.a);
}

#[test]
fn test_adc_abs_l() {
    // Without page boundary crossing
    let mut mem = TestMem::new(2048);
    mem.send(0, OP_ADC | ADDR_ABSL, true).expect("Failed to write to memory");
    mem.send(1, 0x00, true).expect("Failed to write to memory");
    mem.send(2, 0x05, true).expect("Failed to write to memory");
    mem.send(0x5C7, 0xA4, true).expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);
    cpu.a = 0x06;
    cpu.l = 0xC7;

    cpu.run(Duration::from_millis(10), false);

    assert_eq!(0xAA, cpu.a);

    // With page boundary crossing
    let mut mem = TestMem::new(2048);
    mem.send(0, OP_ADC | ADDR_ABSL, true).expect("Failed to write to memory");
    mem.send(1, 0x02, true).expect("Failed to write to memory");
    mem.send(2, 0x03, true).expect("Failed to write to memory");
    mem.send(0x0401, 0xA5, true).expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);
    cpu.a = 0x05;
    cpu.l = 0xFF;

    cpu.run(Duration::from_millis(10), false);

    assert_eq!(0xAA, cpu.a);
}

#[test]
fn test_adc_abs_h() {
    // Without page boundary crossing
    let mut mem = TestMem::new(2048);
    mem.send(0, OP_ADC | ADDR_ABSH, true).expect("Failed to write to memory");
    mem.send(1, 0x04, true).expect("Failed to write to memory");
    mem.send(2, 0x04, true).expect("Failed to write to memory");
    mem.send(0x04CE, 0x25, true).expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);
    cpu.a = 0x04;
    cpu.h = 0xCA;

    cpu.run(Duration::from_millis(10), false);

    assert_eq!(0x29, cpu.a);

    // With page boundary crossing
    let mut mem = TestMem::new(2048);
    mem.send(0, OP_ADC | ADDR_ABSH, true).expect("Failed to write to memory");
    mem.send(1, 0x04, true).expect("Failed to write to memory");
    mem.send(2, 0x04, true).expect("Failed to write to memory");
    mem.send(0x0502, 0x5A, true).expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);
    cpu.a = 0x05;
    cpu.h = 0xFE;

    cpu.run(Duration::from_millis(10), false);

    assert_eq!(0x5F, cpu.a);
}

#[test]
fn test_adc_ind_l() {
    // Without zero-page wrapping
    let mut mem = TestMem::new(2048);
    mem.send(0, OP_ADC | ADDR_INDL, true).expect("Failed to write to memory");
    mem.send(1, 0x55, true).expect("Failed to write to memory");
    mem.send(0x59, 0xAA, true).expect("Failed to write to memory");
    mem.send(0x5A, 0x01, true).expect("Failed to write to memory");
    mem.send(0x1AA, 0xA6, true).expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);
    cpu.a = 0x04;
    cpu.l = 0x04;

    cpu.run(Duration::from_millis(10), false);

    assert_eq!(0xAA, cpu.a);

    // With zero-page wrapping
    let mut mem = TestMem::new(2048);
    mem.send(0, OP_ADC | ADDR_INDL, true).expect("Failed to write to memory");
    mem.send(1, 0xFE, true).expect("Failed to write to memory");
    mem.send(2, 0xFF, true).expect("Failed to write to memory");
    mem.send(3, 0x01, true).expect("Failed to write to memory");
    mem.send(0x1FF, 0xA6, true).expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);
    cpu.a = 0x04;
    cpu.l = 0x04;

    cpu.run(Duration::from_millis(10), false);

    assert_eq!(0xAA, cpu.a);
}

#[test]
fn test_adc_ind_h() {
    // Without page boundary crossing
    let mut mem = TestMem::new(2048);
    mem.send(0, OP_ADC | ADDR_INDH, true).expect("Failed to write to memory");
    mem.send(1, 0x55, true).expect("Failed to write to memory");
    mem.send(0x55, 0xF0, true).expect("Failed to write to memory");
    mem.send(0x56, 0x01, true).expect("Failed to write to memory");
    mem.send(0x01F7, 0x02, true).expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);
    cpu.a = 0x02;
    cpu.h = 0x07;

    cpu.run(Duration::from_millis(10), false);

    assert_eq!(0x04, cpu.a);

    // With page boundary crossing
    let mut mem = TestMem::new(2048);
    mem.send(0, OP_ADC | ADDR_INDH, true).expect("Failed to write to memory");
    mem.send(1, 0xAC, true).expect("Failed to write to memory");
    mem.send(0xAC, 0xFE, true).expect("Failed to write to memory");
    mem.send(0xAD, 0x01, true).expect("Failed to write to memory");
    mem.send(0x0205, 0xA7, true).expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);
    cpu.a = 0x02;
    cpu.h = 0x07;

    cpu.run(Duration::from_millis(10), false);

    assert_eq!(0xA9, cpu.a);

}

#[test]
fn test_adc_cmb() {
    let mut mem = TestMem::new(2048);
    mem.send(0, OP_ADC | ADDR_CMB, true).expect("Failed to write to memory");
    mem.send(0x0201, 0x12, true).expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);
    cpu.a = 0x25;
    cpu.l = 0x01;
    cpu.h = 0x02;

    cpu.run(Duration::from_millis(10), false);

    assert_eq!(0x37, cpu.a);
}

#[test]
fn test_sbc_imm() {
    // No carry, no overflow
    let mut mem = TestMem::new(2048);
    mem.send(0, OP_SBC | ADDR_IMM, true).expect("Failed to write to memory");
    mem.send(1, 0x01, true).expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);
    cpu.a = 0x01;

    cpu.run(Duration::from_millis(10), false);

    assert_eq!(0x00, cpu.a);
    assert!(!cpu.get_carry());
    assert!(!cpu.get_overflow());

    // Carry, no overflow
    let mut mem = TestMem::new(2048);
    mem.send(0, OP_SBC | ADDR_IMM, true).expect("Failed to write to memory");
    mem.send(1, 0x01, true).expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);
    cpu.a = 0x00;

    cpu.run(Duration::from_millis(10), false);

    assert_eq!(0xFF, cpu.a);
    assert!(cpu.get_carry());
    assert!(!cpu.get_overflow());

    // No carry, overflow
    let mut mem = TestMem::new(2048);
    mem.send(0, OP_SBC | ADDR_IMM, true).expect("Failed to write to memory");
    mem.send(1, 0x05, true).expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);
    cpu.a = 0x81;

    cpu.run(Duration::from_millis(10), false);

    assert_eq!(0x7C, cpu.a);
    assert!(!cpu.get_carry());
    assert!(cpu.get_overflow());
}

#[test]
fn test_sbc_abs() {
    let mut mem = TestMem::new(2048);
    mem.send(0, OP_SBC | ADDR_ABS, true).expect("Failed to write to memory");
    mem.send(1, 0xCC, true).expect("Failed to write to memory");
    mem.send(2, 0x04, true).expect("Failed to write to memory");
    mem.send(0x04CC, 0x01, true).expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);
    cpu.a = 0x09;

    cpu.run(Duration::from_millis(10), false);

    assert_eq!(0x08, cpu.a);
}

#[test]
fn test_sbc_zp() {
    let mut mem = TestMem::new(2048);
    mem.send(0, OP_SBC | ADDR_ZP, true).expect("Failed to write to memory");
    mem.send(1, 0xCA, true).expect("Failed to write to memory");
    mem.send(0xCA, 0xA2, true).expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);
    cpu.a = 0xA3;

    cpu.run(Duration::from_millis(10), false);

    assert_eq!(0x01, cpu.a);
}

#[test]
fn test_sbc_zpl() {
    let mut mem = TestMem::new(2048);
    mem.send(0, OP_SBC | ADDR_ZPL, true).expect("Failed to write to memory");
    mem.send(1, 0xCA, true).expect("Failed to write to memory");
    mem.send(0xCB, 0x08, true).expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);
    cpu.a = 0x08;
    cpu.l = 0x01;

    cpu.run(Duration::from_millis(10), false);

    assert_eq!(0x00, cpu.a);
}

#[test]
fn test_sbc_abs_l() {
    // Without page boundary crossing
    let mut mem = TestMem::new(2048);
    mem.send(0, OP_SBC | ADDR_ABSL, true).expect("Failed to write to memory");
    mem.send(1, 0x00, true).expect("Failed to write to memory");
    mem.send(2, 0x01, true).expect("Failed to write to memory");
    mem.send(0x157, 0x01, true).expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);
    cpu.a = 0x06;
    cpu.l = 0x57;

    cpu.run(Duration::from_millis(10), false);

    assert_eq!(0x05, cpu.a);

    // With page boundary crossing
    let mut mem = TestMem::new(2048);
    mem.send(0, OP_SBC | ADDR_ABSL, true).expect("Failed to write to memory");
    mem.send(1, 0x02, true).expect("Failed to write to memory");
    mem.send(2, 0x03, true).expect("Failed to write to memory");
    mem.send(0x0401, 0x07, true).expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);
    cpu.a = 0xA5;
    cpu.l = 0xFF;

    cpu.run(Duration::from_millis(10), false);

    assert_eq!(0x9E, cpu.a);
}

#[test]
fn test_sbc_abs_h() {
    // Without page boundary crossing
    let mut mem = TestMem::new(2048);
    mem.send(0, OP_SBC | ADDR_ABSH, true).expect("Failed to write to memory");
    mem.send(1, 0x02, true).expect("Failed to write to memory");
    mem.send(2, 0x04, true).expect("Failed to write to memory");
    mem.send(0x0404, 0x02, true).expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);
    cpu.a = 0x03;
    cpu.h = 0x02;

    cpu.run(Duration::from_millis(10), false);

    assert_eq!(0x01, cpu.a);

    // With page boundary crossing
    let mut mem = TestMem::new(2048);
    mem.send(0, OP_SBC | ADDR_ABSH, true).expect("Failed to write to memory");
    mem.send(1, 0x04, true).expect("Failed to write to memory");
    mem.send(2, 0x04, true).expect("Failed to write to memory");
    mem.send(0x0502, 0x02, true).expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);
    cpu.a = 0x03;
    cpu.h = 0xFE;

    cpu.run(Duration::from_millis(10), false);

    assert_eq!(0x01, cpu.a);
}

#[test]
fn test_sbc_ind_l() {
    // Without zero-page wrapping
    let mut mem = TestMem::new(2048);
    mem.send(0, OP_SBC | ADDR_INDL, true).expect("Failed to write to memory");
    mem.send(1, 0x55, true).expect("Failed to write to memory");
    mem.send(0x59, 0xAA, true).expect("Failed to write to memory");
    mem.send(0x5A, 0x01, true).expect("Failed to write to memory");
    mem.send(0x1AA, 0x04, true).expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);
    cpu.a = 0xA6;
    cpu.l = 0x04;

    cpu.run(Duration::from_millis(10), false);

    assert_eq!(0xA2, cpu.a);

    // With zero-page wrapping
    let mut mem = TestMem::new(2048);
    mem.send(0, OP_SBC | ADDR_INDL, true).expect("Failed to write to memory");
    mem.send(1, 0xFE, true).expect("Failed to write to memory");
    mem.send(2, 0xFF, true).expect("Failed to write to memory");
    mem.send(3, 0x01, true).expect("Failed to write to memory");
    mem.send(0x1FF, 0x04, true).expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);
    cpu.a = 0xA6;
    cpu.l = 0x04;

    cpu.run(Duration::from_millis(10), false);

    assert_eq!(0xA2, cpu.a);
}

#[test]
fn test_sbc_indh() {
    // Without page boundary crossing
    let mut mem = TestMem::new(2048);
    mem.send(0, OP_SBC | ADDR_INDH, true).expect("Failed to write to memory");
    mem.send(1, 0x1F, true).expect("Failed to write to memory");
    mem.send(0x1F, 0x01, true).expect("Failed to write to memory");
    mem.send(0x20, 0x01, true).expect("Failed to write to memory");
    mem.send(0x0104, 0x03, true).expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);
    cpu.a = 0x02;
    cpu.h = 0x03;

    cpu.run(Duration::from_millis(10), false);

    assert_eq!(0xFF, cpu.a);

    // With page boundary crossing
    let mut mem = TestMem::new(2048);
    mem.send(0, OP_SBC | ADDR_INDH, true).expect("Failed to write to memory");
    mem.send(1, 0xBA, true).expect("Failed to write to memory");
    mem.send(0xBA, 0xFF, true).expect("Failed to write to memory");
    mem.send(0xBB, 0x02, true).expect("Failed to write to memory");
    mem.send(0x0305, 0x05, true).expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);
    cpu.a = 0x05;
    cpu.h = 0x06;

    cpu.run(Duration::from_millis(10), false);

    assert_eq!(0x00, cpu.a);
}

#[test]
fn test_sbc_cmb() {
    let mut mem = TestMem::new(2048);
    mem.send(0, OP_SBC | ADDR_CMB, true).expect("Failed to write to memory");
    mem.send(0x0201, 0x25, true).expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);
    cpu.a = 0x37;
    cpu.l = 0x01;
    cpu.h = 0x02;

    cpu.run(Duration::from_millis(10), false);

    assert_eq!(0x12, cpu.a);
}
