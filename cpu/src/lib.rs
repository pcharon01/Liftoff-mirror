use std::fmt;
use std::thread;
use std::time::Duration;

pub mod peripheral;
use crate::peripheral::Peripheral;

pub const OP_ADC_IMM: u8 = 0x01;
pub const OP_ADC_ABS: u8 = 0x02;
pub const OP_ADC_ZP: u8 = 0x03;

pub const OP_STA_ZP: u8 = 0x0A;
pub const OP_STA_ZPL: u8 = 0x0B;
pub const OP_STA_ABS: u8 = 0x0C;
pub const OP_STA_ABS_L: u8 = 0x0D;
pub const OP_STA_ABS_H: u8 = 0x0E;
pub const OP_STA_IND_L: u8 = 0x0F;
pub const OP_STA_IND_H: u8 = 0x10;
pub const OP_STA_CMB: u8 = 0x11;

pub const OP_LDA_IMM: u8 = 0x12;
pub const OP_LDA_ZP: u8 = 0x13;
pub const OP_LDA_ZPL: u8 = 0x14;
pub const OP_LDA_ABS: u8 = 0x15;
pub const OP_LDA_ABS_L: u8 = 0x16;
pub const OP_LDA_ABS_H: u8 = 0x17;
pub const OP_LDA_IND_L: u8 = 0x18;
pub const OP_LDA_IND_H: u8 = 0x19;
pub const OP_LDA_CMB: u8 = 0x20;

pub const OP_TLA: u8 = 0x21;
pub const OP_THA: u8 = 0x22;
pub const OP_TAL: u8 = 0x23;
pub const OP_TAH: u8 = 0x24;

pub const OP_CLC: u8 = 0x25;
pub const OP_CLV: u8 = 0x26;

pub struct CPU<'c> {
    peripheral: &'c mut dyn Peripheral,
    en: bool,
    ir: u8,
    pc: u16,
    sr: u8,
    sp: u8,
    a: u8,
    h: u8,
    l: u8
}

impl fmt::Display for CPU<'_> {
    fn fmt(&self, fmt: &mut fmt::Formatter) -> fmt::Result {
        write!(fmt, "PC: {:02X} ({})\t ", self.pc, self.pc)?;
        write!(fmt, "IR: {:02X} ({})\t ", self.ir, self.ir)?;

        if self.sr & 0x80 != 0 {
            write!(fmt, "N")?;
        } else {
            write!(fmt, "-")?;
        }

        if self.sr & 0x40 != 0 {
            write!(fmt, "Z")?;
        } else {
            write!(fmt, "-")?;
        }

        if self.sr & 0x20 != 0 {
            write!(fmt, "C")?;
        } else {
            write!(fmt, "-")?;
        }

        if self.sr & 0x10 != 0 {
            write!(fmt, "V")?;
        } else {
            write!(fmt, "-")?;
        }

        write!(fmt, " SR: {:02X} ({})\t ", self.sr, self.sr)?;
        write!(fmt, "SP: {:02X} ({})\t ", self.sp, self.sp)?;
        write!(fmt, "A: {:02X} ({})\t ", self.a, self.a)?;
        write!(fmt, "H: {:02X} ({})\t ", self.h, self.h)?;
        write!(fmt, "L: {:02X} ({})\t ", self.l, self.l)
    }
}

impl<'c> CPU<'c> {
    pub fn new(peripheral: &'c mut dyn Peripheral) -> Self {
        Self {
            peripheral: peripheral,
            en: true,
            ir: 0,
            pc: 0,
            sr: 0,
            sp: 0,
            a: 0,
            h: 0,
            l: 0
        }
    }

    #[allow(dead_code)]
    fn get_neg(&self) -> bool {
        return (self.sr & 0x80) != 0;
    }

    #[allow(dead_code)]
    fn set_neg(&mut self, neg: bool) {
        if neg {
            self.sr |= 0x80;
        } else {
            self.sr &= !(0x80);
        }
    }

    #[allow(dead_code)]
    fn get_zero(&self) -> bool {
        return (self.sr & 0x40) != 0;
    }

    fn set_zero(&mut self, z: bool) {
        if z {
            self.sr |= 0x40;
        } else {
            self.sr &= !(0x40);
        }
    }

    fn get_carry(&self) -> bool {
        return (self.sr & 0x20) != 0;
    }

    fn set_carry(&mut self, cr: bool) {
        if cr {
            self.sr |= 0x20;
        } else {
            self.sr &= !(0x20);
        }
    }

    #[allow(dead_code)]
    fn get_overflow(&self) -> bool {
        return (self.sr & 0x10) != 0;
    }

    fn set_overflow(&mut self, of: bool) {
        if of {
            self.sr |= 0x10;
        } else {
            self.sr &= !(0x10);
        }
    }

    fn fetch(&mut self) {
        match self.peripheral.send(self.pc, 0, false) {
            Ok(value) => self.ir = value,
            Err(message) => eprintln!("Fetch error: {message}")
        }

        self.pc += 1;
    }

    fn alu_adc(&mut self, op_a: u8, op_b: u8) -> u8 {
        let (mut result, cr) = op_a.overflowing_add(op_b);

        if self.get_carry() {
            result += 1;
        }

        let of = (!(op_a ^ op_b) & (op_a ^ result)) >> 7;
        let neg = result & 0x80 != 0;
        let z = result == 0;

        self.set_carry(cr);
        self.set_overflow(of > 0);
        self.set_neg(neg);
        self.set_zero(z);

        result
    }

    fn execute_adc_imm(&mut self) {
        self.fetch();
        self.a = self.alu_adc(self.a, self.ir);
    }

    fn execute_adc_abs(&mut self) {
        let mut addr: u16 = 0;

        self.fetch();
        addr |= (self.ir as u16) << 8;

        self.fetch();
        addr |= self.ir as u16;

        match self.peripheral.send(addr, 0, false) {
            Ok(value) => self.a = self.alu_adc(self.a, value),
            Err(message) => eprintln!("[ADC ABS] Error: {message}")
        }
    }

    fn execute_adc_zp(&mut self) {
        self.fetch();

        match self.peripheral.send(self.ir as u16, 0, false) {
            Ok(value) => self.a = self.alu_adc(self.a, value),
            Err(message) => eprintln!("[ADC ZP] Error: {message}")
        }
    }

    fn execute_sta_zp(&mut self) {
        self.fetch();

        if let Err(message) = self.peripheral.send(self.ir as u16, self.a, true) {
            eprintln!("Failed to store A register at {}: {}", self.ir, message);
        }
    }

    fn execute_sta_zpl(&mut self) {
        self.fetch();

        if let Err(message) = self.peripheral.send(
            (self.ir.overflowing_add(self.l).0 & 0xFF) as u16,
            self.a,
            true
        ) {
            eprintln!(
                "Failed to store A register at {}: {}",
                self.ir.overflowing_add(self.l).0 & 0xFF,
                message
            );
        }
    }

    fn execute_sta_abs(&mut self) {
        self.fetch();
        let addl = self.ir as u16;

        self.fetch();
        let addh = self.ir as u16;

        if let Err(message) = self.peripheral.send(addh << 8 | addl, self.a, true) {
            eprintln!(
                "Failed to store A register at {}: {}",
                addh << 8 | addl,
                message
            );
        }
    }

    fn execute_sta_abs_l(&mut self) {
        self.fetch();
        let addl = self.ir as u16;

        self.fetch();
        let addh = self.ir as u16;

        let addr = (addh << 8 | addl).overflowing_add(self.l as u16).0;

        if let Err(message) = self.peripheral.send(addr, self.a, true) {
            eprintln!(
                "Failed to store A register at {}: {}",
                addr,
                message
            );
        }
    }

    fn execute_sta_abs_h(&mut self) {
        self.fetch();
        let addl = self.ir as u16;

        self.fetch();
        let addh = self.ir as u16;

        let addr = (addh << 8 | addl).overflowing_add(self.h as u16).0;

        if let Err(message) = self.peripheral.send(addr, self.a, true) {
            eprintln!(
                "Failed to store A register at {}: {}",
                addr,
                message
            );
        }
    }

    fn execute_sta_ind_l(&mut self) {
        self.fetch();
        let addr = self.ir as u16 + self.l as u16;

        let addl = self.peripheral.send(addr, 0, false).unwrap() as u16;
        let addh = self.peripheral.send(addr + 1, 0, false).unwrap() as u16;

        if let Err(message) = self.peripheral.send(addh << 8 | addl, self.a, true) {
            eprintln!(
                "Failed to store A register at {}: {}",
                addh << 8 | addl,
                message
            )
        }
    }

    fn execute_sta_ind_h(&mut self) {
        self.fetch();
        let addr = self.ir as u16;

        let addl = self.peripheral.send(addr, 0, false).unwrap() as u16;
        let addh = self.peripheral.send(addr + 1, 0, false).unwrap() as u16;

        let addr = (addh << 8) + addl + self.h as u16 + self.get_carry() as u16;

        if let Err(message) = self.peripheral.send(addr, self.a, true) {
            eprintln!(
                "Failed to store A register at {}: {}",
                addh << 8 | addl,
                message
            )
        }
    }

    fn execute_sta_cmb(&mut self) {
        if let Err(message) = self.peripheral.send(
            (self.h as u16) << 8 | self.l as u16,
            self.a,
            true)
        {
            eprintln!(
                "Failed to store A register at {}: {}",
                (self.h as u16) << 8 | self.l as u16,
                message
            )
        }
    }

    fn execute_lda_imm(&mut self) {
        self.fetch();
        self.a = self.ir;
    }

    fn execute_lda_zp(&mut self) {
        self.fetch();

        match self.peripheral.send(self.ir as u16, 0, false) {
            Ok(value) => self.a = value,
            Err(message) => eprintln!(
                "[LDA ZP] Failed to retrieve memory at {}: {}",
                self.ir, message
            )
        }
    }

    fn execute_lda_zpl(&mut self) {
        self.fetch();

        match self
            .peripheral
            .send((self.ir.overflowing_add(self.l).0 & 0xFF) as u16, 0, false)
        {
            Ok(value) => self.a = value,
            Err(message) => eprintln!(
                "[LDA ZPL] Failed to retrieve memory at {}: {}",
                self.ir + self.l,
                message
            )
        }
    }

    fn execute_lda_abs(&mut self) {
        self.fetch();
        let addl = self.ir as u16;

        self.fetch();
        let addh = self.ir as u16;

        match self.peripheral.send(addh << 8 | addl, self.a, false) {
            Ok(value) => self.a = value,
            Err(message) => println!(
                "[LDA ZPL] Failed to retrieve memory at {}: {}",
                addh << 8 | addl,
                message
            )
        }
    }

    fn execute_lda_abs_l(&mut self) {
        self.fetch();
        let addl = self.ir as u16;

        self.fetch();
        let addh = self.ir as u16;

        let addr = (addl | addh << 8).overflowing_add(self.l as u16).0;

        match self.peripheral.send(addr, self.a, false) {
            Ok(value) => self.a = value,
            Err(message) => println!(
                "[LDA ABS L] Failed to retrieve memory at {}: {}",
                addr,
                message
            )
        }
    }

    fn execute_lda_abs_h(&mut self) {
        self.fetch();
        let addl = self.ir as u16;

        self.fetch();
        let addh = self.ir as u16;

        let addr = (addl | addh << 8).overflowing_add(self.h as u16).0;

        match self.peripheral.send(addr, self.a, false) {
            Ok(value) => self.a = value,
            Err(message) => println!(
                "[LDA ABS L] Failed to retrieve memory at {}: {}",
                addr,
                message
            )
        }
    }

    fn execute_lda_ind_l(&mut self) {
        self.fetch();
        let addr = self.ir as u16 + self.l as u16;

        let addl = self.peripheral.send(addr, 0, false).unwrap() as u16;
        let addh = self.peripheral.send(addr + 1, 0, false).unwrap() as u16;

        match self
            .peripheral
            .send(addh << 8 | addl, 0, false)
        {
            Ok(value) => self.a = value,
            Err(message) => eprintln!(
                "Failed to store retrieve memory at {}: {}",
                addh << 8 | addl,
                message
            )
        }
    }

    fn execute_lda_ind_h(&mut self) {
        self.fetch();
        let addr = self.ir as u16;

        let addl = self.peripheral.send(addr, 0, false).unwrap() as u16;
        let addh = self.peripheral.send(addr + 1, 0, false).unwrap() as u16;

        let addr = (addh << 8) + addl + self.h as u16 + self.get_carry() as u16;

        match self.peripheral.send(addr, self.a, false) {
            Ok(value) => self.a = value,
            Err(message) => eprintln!(
                "Failed to store A register at {}: {}",
                addr,
                message
            )
        }
    }

    fn execute_lda_cmb(&mut self) {
        match self.peripheral.send(
            (self.h as u16) << 8 | self.l as u16,
            self.a,
            false)
        {
            Ok(value) => self.a = value,
            Err(message) => eprintln!(
                "Failed to store A register at {}: {}",
                (self.h as u16) << 8 | self.l as u16,
                message
            )
        }
    }

    fn execute_tah(&mut self) {
        self.h = self.a;
    }

    fn execute_tal(&mut self) {
        self.l = self.a;
    }

    fn execute_tha(&mut self) {
        self.a = self.h;
    }

    fn execute_tla(&mut self) {
        self.a = self.l;
    }

    fn execute_clc(&mut self) {
        self.set_carry(false);
    }

    fn execute_clv(&mut self) {
        self.set_overflow(false);
    }

    fn execute(&mut self) {
        match self.ir {
            OP_ADC_IMM => self.execute_adc_imm(),
            OP_ADC_ABS => self.execute_adc_abs(),
            OP_ADC_ZP => self.execute_adc_zp(),
            OP_STA_ZP => self.execute_sta_zp(),
            OP_STA_ZPL => self.execute_sta_zpl(),
            OP_STA_ABS => self.execute_sta_abs(),
            OP_STA_ABS_L => self.execute_sta_abs_l(),
            OP_STA_ABS_H => self.execute_sta_abs_h(),
            OP_STA_IND_L => self.execute_sta_ind_l(),
            OP_STA_IND_H => self.execute_sta_ind_h(),
            OP_STA_CMB => self.execute_sta_cmb(),
            OP_LDA_IMM => self.execute_lda_imm(),
            OP_LDA_ZP => self.execute_lda_zp(),
            OP_LDA_ZPL => self.execute_lda_zpl(),
            OP_LDA_ABS => self.execute_lda_abs(),
            OP_LDA_ABS_L => self.execute_lda_abs_l(),
            OP_LDA_ABS_H => self.execute_lda_abs_h(),
            OP_LDA_IND_L => self.execute_lda_ind_l(),
            OP_LDA_IND_H => self.execute_lda_ind_h(),
            OP_LDA_CMB => self.execute_lda_cmb(),
            OP_TAH => self.execute_tah(),
            OP_TAL => self.execute_tal(),
            OP_THA => self.execute_tha(),
            OP_TLA => self.execute_tla(),
            OP_CLC => self.execute_clc(),
            OP_CLV => self.execute_clv(),
            _ => self.en = false
        }
    }

    pub fn run(&mut self, period: Duration, print_state: bool) {
        self.pc = (self.peripheral.send(0xFFFE, 0, false).unwrap() as u16) << 8
            | (self.peripheral.send(0xFFFF, 0, false).unwrap() as u16);

        while self.en {
            self.fetch();

            if print_state {
                println!("{self}");
            }

            self.execute();
            thread::sleep(period);
        }
    }
}
