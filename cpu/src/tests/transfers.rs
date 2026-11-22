use super::*;

#[test]
fn test_tah() {
    let a = rand::random();

    let mut mem = TestMem::new(2048);
    mem.send(0, OP_TAH, true)
        .expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);
    cpu.a = a;

    cpu.run(Duration::from_micros(10), false);

    assert!(cpu.h == a);
}

#[test]
fn test_tal() {
    let a = rand::random();

    let mut mem = TestMem::new(2048);
    mem.send(0, OP_TAL, true)
        .expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);
    cpu.a = a;

    cpu.run(Duration::from_micros(10), false);

    assert!(cpu.l == a);
}

#[test]
fn test_tla() {
    let l = rand::random();

    let mut mem = TestMem::new(2048);
    mem.send(0, OP_TLA, true)
        .expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);
    cpu.l = l;

    cpu.run(Duration::from_micros(10), false);

    assert!(cpu.a == l);
}

#[test]
fn test_tha() {
    let h = rand::random();

    let mut mem = TestMem::new(2048);
    mem.send(0, OP_THA, true)
        .expect("Failed to write to memory");

    let mut cpu = CPU::new(&mut mem);
    cpu.h = h;

    cpu.run(Duration::from_micros(10), false);

    assert!(cpu.a == h);
}
