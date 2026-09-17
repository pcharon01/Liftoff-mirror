use std::{assert_eq, time::Duration};

use super::*;

#[test]
fn test_adc_imm() {
    let mut mem = TestMem::new(2048);
    mem.send(0, OP_ADC_IMM, true).expect("Failed to write to memory");
    mem.send(1, 0xA0, true).expect("Failed to write to  memory");

    let mut cpu = CPU::new(&mut mem);
    cpu.a = 0x0A;

    cpu.run(Duration::from_micros(10), false);

    assert_eq!(0xAA, cpu.a);
}

#[test]
fn test_adc_abs() {
    let mut mem = TestMem::new(2048);
    mem.send(0, OP_ADC_ABS, true).expect("Failed to write to memory");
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
    mem.send(0, OP_ADC_ZP, true).expect("Failed to write to memory");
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
    mem.send(0, OP_ADC_ZPL, true).expect("Failed to write to memory");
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
    mem.send(0, OP_ADC_ABS_L, true).expect("Failed to write to memory");
    mem.send(1, 0x00, true).expect("Failed to write to memory");
    mem.send(2, 0x05, true).expect("Failed to write to memory");
    mem.send(0x5C7, 0xA4, true).expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);
    cpu.a = 0x06;
    cpu.l = 0xC7;

    cpu.run(Duration::from_millis(10), false);

    assert_eq!(0xAA, cpu.a);
}
