use super::*;

#[test]
fn test_clc() {
    let mut mem = TestMem::new(2048);
    mem.send(0, OP_CLC, true)
        .expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);
    cpu.set_carry(true);

    cpu.run(Duration::from_micros(10), false);

    assert!(!cpu.get_carry());
}

#[test]
fn test_clv() {
    let mut mem = TestMem::new(2048);
    mem.send(0, OP_CLV, true)
        .expect("Failed to write to memory");
    let mut cpu = CPU::new(&mut mem);
    cpu.set_overflow(true);

    cpu.run(Duration::from_micros(10), false);

    assert!(!cpu.get_overflow());
}
