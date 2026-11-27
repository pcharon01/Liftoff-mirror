use super::*;

struct AdditionTestVector {
    m: u8,
    a: u8,
    expected_cout: bool,
    expected_nout: bool,
    expected_zout: bool,
}

const TEST_MATRIX: [AdditionTestVector; 9] = [
    AdditionTestVector {
        a: 0,
        m: 0,
        expected_cout: false,
        expected_nout: false,
        expected_zout: true,
    },
    AdditionTestVector {
        a: 1,
        m: 0,
        expected_cout: false,
        expected_nout: false,
        expected_zout: false,
    },
    AdditionTestVector {
        a: 0,
        m: 1,
        expected_cout: true,
        expected_nout: true,
        expected_zout: false,
    },
    AdditionTestVector {
        a: 235,
        m: 235,
        expected_cout: false,
        expected_nout: false,
        expected_zout: true,
    },
    AdditionTestVector {
        a: 254,
        m: 186,
        expected_cout: false,
        expected_nout: false,
        expected_zout: false,
    },
    AdditionTestVector {
        a: 186,
        m: 254,
        expected_cout: true,
        expected_nout: true,
        expected_zout: false,
    },
    AdditionTestVector {
        a: 255,
        m: 0,
        expected_cout: false,
        expected_nout: true,
        expected_zout: false,
    },
    AdditionTestVector {
        a: 0,
        m: 255,
        expected_cout: true,
        expected_nout: false,
        expected_zout: false,
    },
    AdditionTestVector {
        a: 255,
        m: 255,
        expected_cout: false,
        expected_nout: false,
        expected_zout: true,
    },
];

#[test]
fn test_cmp_imm() {
    for vector in TEST_MATRIX {
        let mut mem = TestMem::new(2048);

        mem.send(0, OP_CMP | ADDR_IMM, true)
            .expect("Failed to write to memory");
        mem.send(1, vector.m, true)
            .expect("Failed to write to memory");

        let mut cpu = CPU::new(&mut mem);
        cpu.a = vector.a;

        let expected_overflow = rand::random::<bool>();
        cpu.set_overflow(expected_overflow);

        cpu.run(Duration::from_micros(10), false);

        println!("Test: CMP immediate {} - {}", vector.a, vector.m);
        assert!(cpu.get_neg() == vector.expected_nout);
        assert!(cpu.get_zero() == vector.expected_zout);
        assert!(cpu.get_carry() == vector.expected_cout);
        assert!(cpu.get_overflow() == expected_overflow);
    }
}

#[test]
fn test_cmp_abs() {
    let mut address = 0u16;

    for vector in TEST_MATRIX {
        while !(3..2047).contains(&address) {
            address = rand::random();
        }

        let addrl = (address & 0xFF) as u8;
        let addrh = ((address >> 8) & 0xFF) as u8;

        let mut mem = TestMem::new(2048);

        mem.send(0, OP_CMP | ADDR_ABS, true)
            .expect("Failed to write to memory");
        mem.send(1, addrl, true).expect("Failed to write to memory");
        mem.send(2, addrh, true).expect("Failed to write to memory");
        mem.send(address, vector.m, true)
            .expect("Failed to write to memory");

        let mut cpu = CPU::new(&mut mem);
        cpu.a = vector.a;

        cpu.run(Duration::from_micros(10), false);

        println!("Test: CMP absolute {} - {}", vector.a, vector.m);
        assert!(cpu.get_neg() == vector.expected_nout);
        assert!(cpu.get_zero() == vector.expected_zout);
        assert!(cpu.get_carry() == vector.expected_cout);
    }
}

#[test]
fn test_cmp_zp() {
    let mut zp = 0;

    for vector in TEST_MATRIX {
        while zp < 2 {
            zp = rand::random();
        }

        let mut mem = TestMem::new(2048);
        mem.send(0, OP_CMP | ADDR_ZP, true)
            .expect("Failed to write to memory");
        mem.send(1, zp, true).expect("Failed to write to memory");
        mem.send(u16::from(zp), vector.m, true)
            .expect("Failed to write to memory");

        let mut cpu = CPU::new(&mut mem);
        cpu.a = vector.a;

        cpu.run(Duration::from_micros(10), false);

        println!("Test: CMP zeropage {} - {}", vector.a, vector.m);

        assert!(cpu.get_neg() == vector.expected_nout);
        assert!(cpu.get_zero() == vector.expected_zout);
        assert!(cpu.get_carry() == vector.expected_cout);
    }
}

#[test]
fn test_cmp_zpl() {
    let mut zp = 0u8;
    let mut l = 0u8;

    for vector in TEST_MATRIX {
        while zp.overflowing_add(l).0 < 2 {
            l = rand::random();
            zp = rand::random();
        }

        let mut mem = TestMem::new(2048);

        mem.send(0, OP_CMP | ADDR_ZPL, true)
            .expect("Failed to write to memory");
        mem.send(1, zp, true).expect("Failed to write to memory");
        mem.send(u16::from(l.overflowing_add(zp).0), vector.m, true)
            .expect("Failed to write to memory");

        let mut cpu = CPU::new(&mut mem);
        cpu.a = vector.a;
        cpu.l = l;

        cpu.run(Duration::from_micros(10), false);

        println!("Test: CMP zpl {} - {}", vector.a, vector.m);

        assert!(cpu.get_neg() == vector.expected_nout);
        assert!(cpu.get_zero() == vector.expected_zout);
        assert!(cpu.get_carry() == vector.expected_cout);
    }
}

#[test]
fn test_cmp_abs_l() {
    let mut address = 0u16;
    let mut l = 0u8;

    for vector in TEST_MATRIX {
        while !(3..2047).contains(&address.overflowing_add(u16::from(l)).0) {
            address = rand::random();
            l = rand::random();
        }

        let addrl = (address & 0xFF) as u8;
        let addrh = ((address >> 8) & 0xFF) as u8;

        let mut mem = TestMem::new(2048);
        mem.send(0, OP_CMP | ADDR_ABSL, true)
            .expect("Failed to write to memory");
        mem.send(1, addrl, true).expect("Failed to write to memory");
        mem.send(2, addrh, true).expect("Failed to write to memory");
        mem.send(address.overflowing_add(u16::from(l)).0, vector.m, true)
            .expect("Failed to write to memory");

        let mut cpu = CPU::new(&mut mem);
        cpu.a = vector.a;
        cpu.l = l;

        cpu.run(Duration::from_micros(10), false);

        println!("Test: CMP absolute L {} - {}", vector.a, vector.m);

        assert!(cpu.get_neg() == vector.expected_nout);
        assert!(cpu.get_zero() == vector.expected_zout);
        assert!(cpu.get_carry() == vector.expected_cout);
    }
}

#[test]
fn test_cmp_abs_h() {
    let mut address = 0u16;
    let mut h = 0u8;

    for vector in TEST_MATRIX {
        while !(3..2047).contains(&address.overflowing_add(u16::from(h)).0) {
            address = rand::random();
            h = rand::random();
        }

        let addrl = (address & 0xFF) as u8;
        let addrh = ((address >> 8) & 0xFF) as u8;

        let mut mem = TestMem::new(2048);
        mem.send(0, OP_CMP | ADDR_ABSH, true)
            .expect("Failed to write to memory");
        mem.send(1, addrl, true).expect("Failed to write to memory");
        mem.send(2, addrh, true).expect("Failed to write to memory");
        mem.send(address.overflowing_add(u16::from(h)).0, vector.m, true)
            .expect("Failed to write to memory");

        let mut cpu = CPU::new(&mut mem);
        cpu.a = vector.a;
        cpu.h = h;

        cpu.run(Duration::from_micros(10), false);

        println!("Test: CMP absolute H {} - {}", vector.a, vector.m);

        assert!(cpu.get_neg() == vector.expected_nout);
        assert!(cpu.get_zero() == vector.expected_zout);
        assert!(cpu.get_carry() == vector.expected_cout);
    }
}

#[test]
fn test_cmp_ind_l() {
    let mut address = 0u16;
    let mut base_zp = 0u8;
    let mut l = 0u8;

    for vector in TEST_MATRIX {
        while !(2..254).contains(&base_zp.overflowing_add(l).0) {
            base_zp = rand::random();
            l = rand::random();
        }

        while !(256..2046).contains(&address) {
            address = rand::random();
        }

        let addrl = (address & 0xFF) as u8;
        let addrh = ((address >> 8) & 0xFF) as u8;

        let mut mem = TestMem::new(2048);
        mem.send(0, OP_CMP | ADDR_INDL, true)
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
        mem.send(address, vector.m, true)
            .expect("Failed to write to memory");

        let mut cpu = CPU::new(&mut mem);
        cpu.a = vector.a;
        cpu.l = l;

        cpu.run(Duration::from_micros(10), false);

        println!("Test: CMP indirect L {} - {}", vector.a, vector.m);

        assert!(cpu.get_neg() == vector.expected_nout);
        assert!(cpu.get_zero() == vector.expected_zout);
        assert!(cpu.get_carry() == vector.expected_cout);
    }
}

#[test]
fn test_cmp_ind_h() {
    let mut address = 0u16;
    let mut base_zp = 0u8;
    let mut h = 0u8;

    for vector in TEST_MATRIX {
        while !(2..254).contains(&base_zp) {
            base_zp = rand::random();
        }

        while !(3..2046).contains(&address.overflowing_add(u16::from(h)).0) {
            address = rand::random();
            h = rand::random();
        }

        let addrl = (address & 0xFF) as u8;
        let addrh = ((address >> 8) & 0xFF) as u8;

        let mut mem = TestMem::new(2048);
        mem.send(0, OP_CMP | ADDR_INDH, true)
            .expect("Failed to write to memory");
        mem.send(1, base_zp, true)
            .expect("Failed to write to memory");
        mem.send(u16::from(base_zp), addrl, true)
            .expect("Failed to write to memory");
        mem.send(u16::from(base_zp.overflowing_add(1).0), addrh, true)
            .expect("Failed to write to memory");
        mem.send(address.overflowing_add(u16::from(h)).0, vector.m, true)
            .expect("Failed to write to memory");

        let mut cpu = CPU::new(&mut mem);
        cpu.a = vector.a;
        cpu.h = h;

        cpu.run(Duration::from_micros(10), false);

        println!("Test: CMP indirect H {} - {}", vector.a, vector.m);

        assert!(cpu.get_neg() == vector.expected_nout);
        assert!(cpu.get_zero() == vector.expected_zout);
        assert!(cpu.get_carry() == vector.expected_cout);
    }
}

#[test]
fn test_cmp_cmb() {
    let mut address = 0u16;

    for vector in TEST_MATRIX {
        while !(3..2047).contains(&address) {
            address = rand::random();
        }

        let addrl = (address & 0xFF) as u8;
        let addrh = ((address >> 8) & 0xFF) as u8;

        let mut mem = TestMem::new(2048);
        mem.send(0, OP_CMP | ADDR_CMB, true)
            .expect("Failed to write to memory");
        mem.send(address, vector.m, true)
            .expect("Failed to write to memory");

        let mut cpu = CPU::new(&mut mem);
        cpu.a = vector.a;
        cpu.l = addrl;
        cpu.h = addrh;

        cpu.run(Duration::from_micros(10), false);

        println!("Test: CMP combined {} - {}", vector.a, vector.m);

        assert!(cpu.get_neg() == vector.expected_nout);
        assert!(cpu.get_zero() == vector.expected_zout);
        assert!(cpu.get_carry() == vector.expected_cout);
    }
}
