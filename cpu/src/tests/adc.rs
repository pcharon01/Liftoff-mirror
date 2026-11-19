use super::*;

struct AdditionTestVector {
    m: u8,
    a: u8,
    result: u8,
    c: bool,
    expected_cout: bool,
    expected_vout: Option<bool>,
}

const TEST_MATRIX: [AdditionTestVector; 12] = [
    AdditionTestVector {
        m: 211,
        a: 13,
        result: 225,
        c: true,
        expected_cout: false,
        expected_vout: None,
    },
    AdditionTestVector {
        m: 6,
        a: 254,
        result: 5,
        c: true,
        expected_cout: true,
        expected_vout: None,
    },
    AdditionTestVector {
        m: 0x10,
        a: 0x02,
        result: 0x12,
        c: false,
        expected_cout: false,
        expected_vout: None,
    },
    AdditionTestVector {
        m: 0x10,
        a: 0x01,
        result: 0x11,
        c: false,
        expected_cout: false,
        expected_vout: None,
    },
    AdditionTestVector {
        m: 0x80,
        a: 0x80,
        result: 0x00,
        c: false,
        expected_cout: true,
        expected_vout: None,
    },
    AdditionTestVector {
        m: 0x00,
        a: 0x01,
        result: 0x02,
        c: true,
        expected_cout: false,
        expected_vout: None,
    },
    AdditionTestVector {
        a: 5,
        m: 7,
        result: 12,
        c: false,
        expected_cout: false,
        expected_vout: Some(false),
    },
    AdditionTestVector {
        a: 127,
        m: 2,
        result: 0x81, // -127
        c: false,
        expected_cout: false,
        expected_vout: Some(true),
    },
    AdditionTestVector {
        a: 5,
        m: 0xFD, // -3
        result: 2,
        c: false,
        expected_cout: true,
        expected_vout: Some(false),
    },
    AdditionTestVector {
        a: 5,
        m: 0xF9,      // -7
        result: 0xFE, // -2
        c: false,
        expected_cout: false,
        expected_vout: Some(false),
    },
    AdditionTestVector {
        a: 0xFB,      // -5
        m: 0xF9,      // -7
        result: 0xF4, // -12
        c: false,
        expected_cout: true,
        expected_vout: Some(false),
    },
    AdditionTestVector {
        a: 0xBE, // -66
        m: 0xBF, // -65
        result: 125,
        c: false,
        expected_cout: true,
        expected_vout: Some(true),
    },
];

#[test]
fn test_adc_imm() {
    for vector in TEST_MATRIX {
        let mut mem = TestMem::new(2048);
        mem.send(0, OP_ADC | ADDR_IMM, true)
            .expect("Failed to write to memory");
        mem.send(1, vector.m, true)
            .expect("Failed to write to memory");

        let mut cpu = CPU::new(&mut mem);
        cpu.a = vector.a;
        cpu.set_carry(vector.c);

        cpu.run(Duration::from_micros(10), false);

        println!(
            "Test: A = {}, M = {}, addressing mode immediate",
            vector.a, vector.m
        );

        assert!(
            cpu.a == vector.result,
            "Wrong addition: expected {}, got {}",
            vector.result,
            cpu.a
        );
        assert!(
            cpu.get_carry() == vector.expected_cout,
            "Wrong carry: expected {}, got {}",
            vector.expected_cout,
            cpu.get_carry()
        );

        if let Some(expected_vout) = vector.expected_vout {
            assert!(
                cpu.get_overflow() == expected_vout,
                "Wrong overflow: expected {}, got {}",
                expected_vout,
                cpu.get_overflow()
            );
        }
    }
}

#[test]
fn test_adc_abs() {
    let mut address = 0u16;

    for vector in TEST_MATRIX {
        while !(3..2047).contains(&address) {
            address = rand::random();
        }

        let addrl = (address & 0xFF) as u8;
        let addrh = ((address >> 8) & 0xFF) as u8;

        let mut mem = TestMem::new(2048);
        mem.send(0, OP_ADC | ADDR_ABS, true)
            .expect("Failed to write to memory");
        mem.send(1, addrl, true).expect("Failed to write to memory");
        mem.send(2, addrh, true).expect("Failed to write to memory");
        mem.send(address, vector.m, true)
            .expect("Failed to write to memory");

        let mut cpu = CPU::new(&mut mem);
        cpu.a = vector.a;
        cpu.set_carry(vector.c);

        cpu.run(Duration::from_micros(10), false);

        println!(
            "Test: A = {}, M = {}, addressing mode absolute",
            vector.a, vector.m
        );

        assert!(
            cpu.a == vector.result,
            "Wrong addition: expected {}, got {}",
            vector.result,
            cpu.a
        );
        assert!(
            cpu.get_carry() == vector.expected_cout,
            "Wrong carry: expected {}, got {}",
            vector.expected_cout,
            cpu.get_carry()
        );

        if let Some(expected_vout) = vector.expected_vout {
            assert!(
                cpu.get_overflow() == expected_vout,
                "Wrong overflow: expected {}, got {}",
                expected_vout,
                cpu.get_overflow()
            );
        }
    }
}

#[test]
fn test_adc_zp() {
    let mut zp = 0u8;

    for vector in TEST_MATRIX {
        while zp < 2 {
            zp = rand::random();
        }

        let mut mem = TestMem::new(2048);
        mem.send(0, OP_ADC | ADDR_ZP, true)
            .expect("Failed to write to memory");
        mem.send(1, zp, true).expect("Failed to write to memory");
        mem.send(u16::from(zp), vector.m, true)
            .expect("Failed to write to memory");

        let mut cpu = CPU::new(&mut mem);
        cpu.a = vector.a;
        cpu.set_carry(vector.c);

        cpu.run(Duration::from_micros(10), false);

        println!(
            "Test: A = {}, M = {}, addressing mode zero page",
            vector.a, vector.m
        );

        assert!(
            cpu.a == vector.result,
            "Wrong addition: expected {}, got {}",
            vector.result,
            cpu.a
        );
        assert!(
            cpu.get_carry() == vector.expected_cout,
            "Wrong carry: expected {}, got {}",
            vector.expected_cout,
            cpu.get_carry()
        );

        if let Some(expected_vout) = vector.expected_vout {
            assert!(
                cpu.get_overflow() == expected_vout,
                "Wrong overflow: expected {}, got {}",
                expected_vout,
                cpu.get_overflow()
            );
        }
    }
}

#[test]
fn test_adc_zpl() {
    let mut zp = 0u8;
    let mut l = 0u8;

    for vector in TEST_MATRIX {
        while zp.overflowing_add(l).0 < 2 {
            l = rand::random();
            zp = rand::random();
        }

        let mut mem = TestMem::new(2048);
        mem.send(0, OP_ADC | ADDR_ZPL, true)
            .expect("Failed to write to memory");
        mem.send(1, zp, true).expect("Failed to write to memory");
        mem.send(u16::from(l.overflowing_add(zp).0), vector.m, true)
            .expect("Failed to write to memory");

        let mut cpu = CPU::new(&mut mem);
        cpu.a = vector.a;
        cpu.set_carry(vector.c);
        cpu.l = l;

        cpu.run(Duration::from_micros(10), false);

        println!(
            "Test: A = {}, M = {}, addressing mode zero page L",
            vector.a, vector.m
        );

        assert!(
            cpu.a == vector.result,
            "Wrong addition: expected {}, got {}",
            vector.result,
            cpu.a
        );
        assert!(
            cpu.get_carry() == vector.expected_cout,
            "Wrong carry: expected {}, got {}",
            vector.expected_cout,
            cpu.get_carry()
        );

        if let Some(expected_vout) = vector.expected_vout {
            assert!(
                cpu.get_overflow() == expected_vout,
                "Wrong overflow: expected {}, got {}",
                expected_vout,
                cpu.get_overflow()
            );
        }
    }
}

#[test]
fn test_adc_abs_l() {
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
        mem.send(0, OP_ADC | ADDR_ABSL, true)
            .expect("Failed to write to memory");
        mem.send(1, addrl, true).expect("Failed to write to memory");
        mem.send(2, addrh, true).expect("Failed to write to memory");
        mem.send(address.overflowing_add(u16::from(l)).0, vector.m, true)
            .expect("Failed to write to memory");

        let mut cpu = CPU::new(&mut mem);
        cpu.a = vector.a;
        cpu.set_carry(vector.c);
        cpu.l = l;

        cpu.run(Duration::from_micros(10), false);

        println!(
            "Test: A = {}, M = {}, addressing mode absolute L",
            vector.a, vector.m
        );

        assert!(
            cpu.a == vector.result,
            "Wrong addition: expected {}, got {}",
            vector.result,
            cpu.a
        );
        assert!(
            cpu.get_carry() == vector.expected_cout,
            "Wrong carry: expected {}, got {}",
            vector.expected_cout,
            cpu.get_carry()
        );

        if let Some(expected_vout) = vector.expected_vout {
            assert!(
                cpu.get_overflow() == expected_vout,
                "Wrong overflow: expected {}, got {}",
                expected_vout,
                cpu.get_overflow()
            );
        }
    }
}

#[test]
fn test_adc_abs_h() {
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
        mem.send(0, OP_ADC | ADDR_ABSH, true)
            .expect("Failed to write to memory");
        mem.send(1, addrl, true).expect("Failed to write to memory");
        mem.send(2, addrh, true).expect("Failed to write to memory");
        mem.send(address.overflowing_add(u16::from(h)).0, vector.m, true)
            .expect("Failed to write to memory");

        let mut cpu = CPU::new(&mut mem);
        cpu.a = vector.a;
        cpu.set_carry(vector.c);
        cpu.h = h;

        cpu.run(Duration::from_micros(10), false);

        println!(
            "Test: A = {}, M = {}, addressing mode absolute L",
            vector.a, vector.m
        );

        assert!(
            cpu.a == vector.result,
            "Wrong addition: expected {}, got {}",
            vector.result,
            cpu.a
        );
        assert!(
            cpu.get_carry() == vector.expected_cout,
            "Wrong carry: expected {}, got {}",
            vector.expected_cout,
            cpu.get_carry()
        );

        if let Some(expected_vout) = vector.expected_vout {
            assert!(
                cpu.get_overflow() == expected_vout,
                "Wrong overflow: expected {}, got {}",
                expected_vout,
                cpu.get_overflow()
            );
        }
    }
}

#[test]
fn test_adc_ind_l() {
    let mut address = 0u16;
    let mut base_zp = 0u8;
    let mut l = 0u8;

    for vector in TEST_MATRIX {
        while base_zp.overflowing_add(l).0 < 2 || base_zp.overflowing_add(l).0 > 254 {
            base_zp = rand::random();
            l = rand::random();
        }

        while !(256..2046).contains(&address) {
            address = rand::random();
        }

        let addrl = (address & 0xFF) as u8;
        let addrh = ((address >> 8) & 0xFF) as u8;

        let mut mem = TestMem::new(2048);
        mem.send(0, OP_ADC | ADDR_INDL, true)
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
        cpu.set_carry(vector.c);

        cpu.run(Duration::from_micros(10), true);

        println!(
            "Test: A = {}, M = {}, addressing mode indirect L",
            vector.a, vector.m
        );

        assert!(
            cpu.a == vector.result,
            "Wrong addition: expected {}, got {}",
            vector.result,
            cpu.a
        );
        assert!(
            cpu.get_carry() == vector.expected_cout,
            "Wrong carry: expected {}, got {}",
            vector.expected_cout,
            cpu.get_carry()
        );

        if let Some(expected_vout) = vector.expected_vout {
            assert!(
                cpu.get_overflow() == expected_vout,
                "Wrong overflow: expected {}, got {}",
                expected_vout,
                cpu.get_overflow()
            );
        }
    }
}

#[test]
fn test_adc_ind_h() {
    let mut address = 0u16;
    let mut base_zp = 0u8;
    let mut h = 0u8;

    for vector in TEST_MATRIX {
        while !(2..254).contains(&base_zp) {
            //} < 2 || base_zp > 254 {
            base_zp = rand::random();
        }

        while address.overflowing_add(u16::from(h)).0 < 256
            || address.overflowing_add(u16::from(h)).0 > 2046
        {
            address = rand::random();
            h = rand::random();
        }

        let addrl = (address & 0xFF) as u8;
        let addrh = ((address >> 8) & 0xFF) as u8;

        let mut mem = TestMem::new(2048);
        mem.send(0, OP_ADC | ADDR_INDH, true)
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
        cpu.set_carry(vector.c);
        cpu.h = h;

        cpu.run(Duration::from_micros(10), true);

        println!(
            "Test: A = {}, M = {}, addressing mode indirect H",
            vector.a, vector.m
        );

        assert!(
            cpu.a == vector.result,
            "Wrong addition: expected {}, got {}",
            vector.result,
            cpu.a
        );
        assert!(
            cpu.get_carry() == vector.expected_cout,
            "Wrong carry: expected {}, got {}",
            vector.expected_cout,
            cpu.get_carry()
        );

        if let Some(expected_vout) = vector.expected_vout {
            assert!(
                cpu.get_overflow() == expected_vout,
                "Wrong overflow: expected {}, got {}",
                expected_vout,
                cpu.get_overflow()
            );
        }
    }
}

#[test]
fn test_adc_cmb() {
    let mut address = 0u16;

    for vector in TEST_MATRIX {
        while !(3..2047).contains(&address) {
            address = rand::random();
        }

        let addrl = (address & 0xFF) as u8;
        let addrh = ((address >> 8) & 0xFF) as u8;

        let mut mem = TestMem::new(2048);
        mem.send(0, OP_ADC | ADDR_CMB, true)
            .expect("Failed to write to memory");
        mem.send(address, vector.m, true)
            .expect("Failed to write to memory");

        let mut cpu = CPU::new(&mut mem);
        cpu.a = vector.a;
        cpu.set_carry(vector.c);
        cpu.l = addrl;
        cpu.h = addrh;

        cpu.run(Duration::from_micros(10), true);

        println!(
            "Test: A = {}, M = {}, addressing mode Combined",
            vector.a, vector.m
        );

        assert!(
            cpu.a == vector.result,
            "Wrong addition: expected {}, got {}",
            vector.result,
            cpu.a
        );
        assert!(
            cpu.get_carry() == vector.expected_cout,
            "Wrong carry: expected {}, got {}",
            vector.expected_cout,
            cpu.get_carry()
        );

        if let Some(expected_vout) = vector.expected_vout {
            assert!(
                cpu.get_overflow() == expected_vout,
                "Wrong overflow: expected {}, got {}",
                expected_vout,
                cpu.get_overflow()
            );
        }
    }
}
