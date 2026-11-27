#![warn(clippy::all, clippy::pedantic)]
#![allow(clippy::redundant_field_names)]

use std::fmt;
use std::thread;
use std::time::Duration;

#[cfg(test)]
mod tests;

pub mod peripheral;
use crate::peripheral::Peripheral;

pub const ADDR_IMPL: u8 = 0x00;
pub const ADDR_IMM: u8 = 0x01;
pub const ADDR_ABS: u8 = 0x02;
pub const ADDR_ZP: u8 = 0x03;
pub const ADDR_ZPL: u8 = 0x04;
pub const ADDR_ABSL: u8 = 0x05;
pub const ADDR_ABSH: u8 = 0x06;
pub const ADDR_INDL: u8 = 0x07;
pub const ADDR_INDH: u8 = 0x08;
pub const ADDR_CMB: u8 = 0x09;
pub const ADDR_ZPH: u8 = 0x0A;

pub const OP_ADC: u8 = 0x00;
pub const OP_SBC: u8 = 0x10;
pub const OP_AND: u8 = 0x20;
pub const OP_ORA: u8 = 0x30;
pub const OP_EOR: u8 = 0x40;

pub const OP_STA: u8 = 0x80;
pub const OP_STH: u8 = 0x90;
pub const OP_STL: u8 = 0xA0;

pub const OP_CMP: u8 = 0xB0;

pub const OP_LDA: u8 = 0xC0;
pub const OP_LDH: u8 = 0xD0;
pub const OP_LDL: u8 = 0xE0;

pub const OP_TLA: u8 = 0x10;
pub const OP_THA: u8 = 0x20;
pub const OP_TAL: u8 = 0x30;
pub const OP_TAH: u8 = 0x40;

pub const OP_CLC: u8 = 0x50;
pub const OP_CLV: u8 = 0x60;

#[derive(Debug, PartialEq)]
enum CPUState {
    BootH,
    BootL,
    Fetch,
    Implied,
    Immediate,
    ZeroPage,
    ZeroPage2,
    ZeroPageL,
    ZeroPageL2,
    ZeroPageL3,
    ZeroPageH,
    ZeroPageH2,
    ZeroPageH3,
    Absolute,
    Absolute2,
    Absolute3,
    AbsoluteL,
    AbsoluteL2,
    AbsoluteL3,
    AbsoluteL4,
    AbsoluteH,
    AbsoluteH2,
    AbsoluteH3,
    AbsoluteH4,
    AbsoluteH5,
    IndirectL,
    IndirectL2,
    IndirectL3,
    IndirectL4,
    IndirectL5,
    IndirectH,
    IndirectH2,
    IndirectH3,
    IndirectH4,
    IndirectH5,
    Combined,
    End,
}

pub struct CPU<'c> {
    /// CPU address space
    memory: &'c mut dyn Peripheral,

    /// CPU internal FSM state
    state: CPUState,

    /// Instruction register
    ir: u8,

    /// Program counter, high byte
    pch: u8,

    /// Program counter, low byte
    pcl: u8,

    /// Internal address register, high byte
    addrh: u8,

    /// Internal address register, low byte
    addrl: u8,

    /// Internal data latch
    dl: u8,

    /// Status register
    sr: u8,

    /// Stack pointer
    sp: u8,

    /// Accumulator
    a: u8,

    /// High index
    h: u8,

    /// Low index
    l: u8,
}

impl fmt::Display for CPU<'_> {
    fn fmt(&self, fmt: &mut fmt::Formatter) -> fmt::Result {
        let pc = u16::from(self.pch) << 8 | u16::from(self.pcl);

        write!(fmt, "PC: {pc:02X} ({pc})\t ")?;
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
        write!(fmt, "L: {:02X} ({})\t ", self.l, self.l)?;
        write!(fmt, "State: {:?}", self.state)
    }
}

impl<'c> CPU<'c> {
    pub fn new(peripheral: &'c mut dyn Peripheral) -> Self {
        Self {
            memory: peripheral,
            state: CPUState::BootH,
            ir: 0,
            pch: 0,
            pcl: 0,
            addrh: 0,
            addrl: 0,
            dl: 0,
            sr: 0,
            sp: 0,
            a: 0,
            h: 0,
            l: 0,
        }
    }

    #[allow(dead_code)]
    fn get_neg(&self) -> bool {
        (self.sr & 0x80) != 0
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
        (self.sr & 0x40) != 0
    }

    fn set_zero(&mut self, z: bool) {
        if z {
            self.sr |= 0x40;
        } else {
            self.sr &= !(0x40);
        }
    }

    fn get_carry(&self) -> bool {
        (self.sr & 0x20) != 0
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
        (self.sr & 0x10) != 0
    }

    fn set_overflow(&mut self, of: bool) {
        if of {
            self.sr |= 0x10;
        } else {
            self.sr &= !(0x10);
        }
    }

    fn alu(&mut self, op_a: u8, op_b: u8, operation: u8, with_overflow: bool) -> u8 {
        match operation {
            0x00 => {
                let (mut result, cr) = op_a.overflowing_add(op_b);

                let mut cr2 = false;

                if self.get_carry() {
                    (result, cr2) = result.overflowing_add(1);
                }

                let of = (!(op_a ^ op_b) & (op_a ^ result)) >> 7;
                let neg = result & 0x80 != 0;
                let z = result == 0;

                self.set_carry(cr | cr2);

                if with_overflow {
                    self.set_overflow(of > 0);
                }

                self.set_neg(neg);
                self.set_zero(z);

                result
            }
            0x01 => {
                let (mut result, mut cr) = op_a.overflowing_sub(op_b);

                if self.get_carry() {
                    (result, cr) = result.overflowing_sub(1);
                }

                let of = ((!op_a & op_b & result) | (op_a & !op_b & !result)) >> 7;
                let neg = result & 0x80 != 0;
                let z = result == 0;

                self.set_carry(cr);

                if with_overflow {
                    self.set_overflow(of > 0);
                }

                self.set_neg(neg);
                self.set_zero(z);

                result
            }
            0x02 => {
                let result = op_a & op_b;

                self.set_neg(result & 0x80 > 0);
                self.set_zero(result == 0);

                result
            }
            0x03 => {
                let result = op_a | op_b;

                self.set_neg(result & 0x80 > 0);
                self.set_zero(result == 0);

                result
            },
            0x04 => {
                let result = op_a ^ op_b;

                self.set_neg(result & 0x80 > 0);
                self.set_zero(result == 0);

                result
            },
            _ => 0,
        }
    }

    fn pc_inc(&mut self) {
        let (pcl, carry) = self.pcl.overflowing_add(1);
        self.pcl = pcl;

        if carry {
            self.pch = self.pch.overflowing_add(1).0;
        }
    }

    fn step(&mut self) {
        self.state = match self.state {
            CPUState::BootH => {
                self.pch = self.memory.send(0xFFFE, 0, false).unwrap();
                CPUState::BootL
            }
            CPUState::BootL => {
                self.pcl = self.memory.send(0xFFFF, 0, false).unwrap();
                CPUState::Fetch
            }
            CPUState::Fetch => {
                self.ir = self
                    .memory
                    .send(u16::from(self.pch) << 8 | u16::from(self.pcl), 0, false)
                    .unwrap();
                self.pc_inc();

                match self.ir & 0x0F {
                    ADDR_IMPL => CPUState::Implied,
                    ADDR_IMM => CPUState::Immediate,
                    ADDR_ABS => CPUState::Absolute,
                    ADDR_ZP => CPUState::ZeroPage,
                    ADDR_ZPL => CPUState::ZeroPageL,
                    ADDR_ABSL => CPUState::AbsoluteL,
                    ADDR_ABSH => CPUState::AbsoluteH,
                    ADDR_INDL => CPUState::IndirectL,
                    ADDR_INDH => CPUState::IndirectH,
                    ADDR_CMB => CPUState::Combined,
                    ADDR_ZPH => CPUState::ZeroPageH,
                    _ => CPUState::End,
                }
            }
            CPUState::Implied => match self.ir {
                OP_CLC => {
                    self.set_carry(false);
                    CPUState::Fetch
                }
                OP_CLV => {
                    self.set_overflow(false);
                    CPUState::Fetch
                }
                OP_TAH => {
                    self.h = self.a;
                    CPUState::Fetch
                }
                OP_TAL => {
                    self.l = self.a;
                    CPUState::Fetch
                }
                OP_THA => {
                    self.a = self.h;
                    CPUState::Fetch
                }
                OP_TLA => {
                    self.a = self.l;
                    CPUState::Fetch
                }
                _ => CPUState::End,
            },
            CPUState::Immediate => {
                let data = self
                    .memory
                    .send(u16::from(self.pch) << 8 | u16::from(self.pcl), 0, false)
                    .unwrap();
                self.pc_inc();

                match self.ir & 0xF0 {
                    0..=OP_EOR => {
                        self.a = self.alu(self.a, data, self.ir >> 4, true);
                    }
                    OP_LDA => {
                        self.a = data;

                        self.set_neg(self.a & 0x80 > 0);
                        self.set_zero(self.a == 0);
                    }
                    OP_LDH => {
                        self.h = data;

                        self.set_neg(self.h & 0x80 > 0);
                        self.set_zero(self.h == 0);
                    }
                    OP_LDL => {
                        self.l = data;

                        self.set_neg(self.l & 0x80 > 0);
                        self.set_zero(self.l == 0);
                    }
                    OP_CMP => {
                        let _ = self.alu(self.a, data, 0x01, false);
                    }
                    _ => {}
                }

                CPUState::Fetch
            }
            CPUState::ZeroPage => {
                self.addrh = 0;
                self.addrl = self
                    .memory
                    .send(u16::from(self.pch) << 8 | u16::from(self.pcl), 0, false)
                    .unwrap();
                self.pc_inc();

                CPUState::ZeroPage2
            }
            CPUState::ZeroPage2 => {
                match self.ir & 0xF0 {
                    OP_LDA => {
                        self.a = self
                            .memory
                            .send(u16::from(self.addrh) << 8 | u16::from(self.addrl), 0, false)
                            .unwrap();

                        self.set_neg(self.a & 0x80 > 0);
                        self.set_zero(self.a == 0);
                    }
                    OP_LDH => {
                        self.h = self
                            .memory
                            .send(u16::from(self.addrh) << 8 | u16::from(self.addrl), 0, false)
                            .unwrap();

                        self.set_neg(self.h & 0x80 > 0);
                        self.set_zero(self.h == 0);
                    }
                    OP_LDL => {
                        self.l = self
                            .memory
                            .send(u16::from(self.addrh) << 8 | u16::from(self.addrl), 0, false)
                            .unwrap();

                        self.set_neg(self.l & 0x80 > 0);
                        self.set_zero(self.l == 0);
                    }
                    OP_STA => {
                        self.memory
                            .send(
                                u16::from(self.addrh) << 8 | u16::from(self.addrl),
                                self.a,
                                true,
                            )
                            .unwrap();
                    }
                    OP_STH => {
                        self.memory
                            .send(
                                u16::from(self.addrh) << 8 | u16::from(self.addrl),
                                self.h,
                                true,
                            )
                            .unwrap();
                    }
                    OP_STL => {
                        self.memory
                            .send(
                                u16::from(self.addrh) << 8 | u16::from(self.addrl),
                                self.l,
                                true,
                            )
                            .unwrap();
                    }
                    OP_CMP => {
                        self.dl = self
                            .memory
                            .send(u16::from(self.addrh) << 8 | u16::from(self.addrl), 0, false)
                            .unwrap();

                        self.alu(self.a, self.dl, 0x01, false);
                    }
                    0..=OP_EOR => {
                        self.dl = self
                            .memory
                            .send(u16::from(self.addrh) << 8 | u16::from(self.addrl), 0, false)
                            .unwrap();

                        self.a = self.alu(self.a, self.dl, self.ir >> 4, true);
                    }
                    _ => {}
                }

                CPUState::Fetch
            }
            CPUState::ZeroPageL => {
                self.addrl = self
                    .memory
                    .send(u16::from(self.pch) << 8 | u16::from(self.pcl), 0, false)
                    .unwrap();
                self.pc_inc();

                CPUState::ZeroPageL2
            }
            CPUState::ZeroPageL2 => {
                self.addrl = self.addrl.overflowing_add(self.l).0;

                CPUState::ZeroPageL3
            }
            CPUState::ZeroPageL3 => {
                match self.ir & 0xF0 {
                    OP_LDA => {
                        self.a = self.memory.send(u16::from(self.addrl), 0, false).unwrap();

                        self.set_neg(self.a & 0x80 > 0);
                        self.set_zero(self.a == 0);
                    }
                    OP_LDH => {
                        self.h = self.memory.send(u16::from(self.addrl), 0, false).unwrap();

                        self.set_neg(self.h & 0x80 > 0);
                        self.set_zero(self.h == 0);
                    }
                    OP_STA => {
                        self.memory
                            .send(u16::from(self.addrl), self.a, true)
                            .unwrap();
                    }
                    OP_STH => {
                        self.memory
                            .send(u16::from(self.addrh) << 8 | u16::from(self.addrl),
                                self.h,
                                true
                            )
                            .unwrap();
                    }
                    OP_CMP => {
                        self.dl = self.memory.send(u16::from(self.addrl), 0, false).unwrap();

                        self.alu(self.a, self.dl, 0x01, false);
                    }
                    0..=OP_EOR => {
                        self.dl = self.memory.send(u16::from(self.addrl), 0, false).unwrap();

                        self.a = self.alu(self.a, self.dl, self.ir >> 4, true);
                    }
                    _ => {}
                }

                CPUState::Fetch
            }
            CPUState::ZeroPageH => {
                self.addrl = self
                    .memory
                    .send(u16::from(self.pch) << 8 | u16::from(self.pcl), 0, false)
                    .unwrap();
                self.pc_inc();

                CPUState::ZeroPageH2
            }
            CPUState::ZeroPageH2 => {
                self.addrl = self.addrl.overflowing_add(self.h).0;

                CPUState::ZeroPageH3
            }
            CPUState::ZeroPageH3 => {
                match self.ir & 0xF0 {
                    OP_LDL => {
                        self.l = self.memory.send(u16::from(self.addrl), 0, false).unwrap();

                        self.set_neg(self.l & 0x80 > 0);
                        self.set_zero(self.l == 0);
                    }
                    OP_STL => {
                        self.memory
                            .send(u16::from(self.addrl), self.l, true)
                            .unwrap();
                    }
                    _ => {}
                }

                CPUState::Fetch
            }
            CPUState::Absolute => {
                self.addrl = self
                    .memory
                    .send(u16::from(self.pch) << 8 | u16::from(self.pcl), 0, false)
                    .unwrap();
                self.pc_inc();

                CPUState::Absolute2
            }
            CPUState::Absolute2 => {
                self.addrh = self
                    .memory
                    .send(u16::from(self.pch) << 8 | u16::from(self.pcl), 0, false)
                    .unwrap();
                self.pc_inc();

                CPUState::Absolute3
            }
            CPUState::Absolute3 => {
                match self.ir & 0xF0 {
                    OP_LDA => {
                        self.a = self
                            .memory
                            .send(u16::from(self.addrh) << 8 | u16::from(self.addrl), 0, false)
                            .unwrap();

                        self.set_neg(self.a & 0x80 > 0);
                        self.set_zero(self.a == 0);
                    }
                    OP_LDH => {
                        self.h = self
                            .memory
                            .send(u16::from(self.addrh) << 8 | u16::from(self.addrl), 0, false)
                            .unwrap();

                        self.set_neg(self.h & 0x80 > 0);
                        self.set_zero(self.h == 0);
                    }
                    OP_LDL => {
                        self.l = self
                            .memory
                            .send(u16::from(self.addrh) << 8 | u16::from(self.addrl), 0, false)
                            .unwrap();

                        self.set_neg(self.l & 0x80 > 0);
                        self.set_zero(self.l == 0);
                    }
                    OP_STA => {
                        self.memory
                            .send(
                                u16::from(self.addrh) << 8 | u16::from(self.addrl),
                                self.a,
                                true,
                            )
                            .unwrap();
                    }
                    OP_STH => {
                        self.memory
                            .send(
                                u16::from(self.addrh) << 8 | u16::from(self.addrl),
                                self.h,
                                true,
                            )
                            .unwrap();
                    }
                    OP_STL => {
                        self.memory
                            .send(
                                u16::from(self.addrh) << 8 | u16::from(self.addrl),
                                self.l,
                                true,
                            )
                            .unwrap();
                    }
                    OP_CMP => {
                        self.dl = self
                            .memory
                            .send(u16::from(self.addrh) << 8 | u16::from(self.addrl), 0, false)
                            .unwrap();

                        self.alu(self.a, self.dl, 0x01, true);
                    }
                    0..=OP_EOR => {
                        self.dl = self
                            .memory
                            .send(u16::from(self.addrh) << 8 | u16::from(self.addrl), 0, false)
                            .unwrap();

                        self.a = self.alu(self.a, self.dl, self.ir >> 4, true);
                    }
                    _ => {}
                }

                CPUState::Fetch
            }
            CPUState::AbsoluteL => {
                self.addrl = self
                    .memory
                    .send(u16::from(self.pch) << 8 | u16::from(self.pcl), 0, false)
                    .unwrap();
                self.pc_inc();

                CPUState::AbsoluteL2
            }
            CPUState::AbsoluteL2 => {
                self.addrh = self
                    .memory
                    .send(u16::from(self.pch) << 8 | u16::from(self.pcl), 0, false)
                    .unwrap();
                self.pc_inc();

                let (result, carry) = self.addrl.overflowing_add(self.l);
                self.addrl = result;

                if carry {
                    CPUState::AbsoluteL3
                } else {
                    CPUState::AbsoluteL4
                }
            }
            CPUState::AbsoluteL3 => {
                self.addrh = self.addrh.overflowing_add(1).0;

                CPUState::AbsoluteL4
            }
            CPUState::AbsoluteL4 => {
                match self.ir & 0xF0 {
                    0..=OP_EOR => {
                        self.dl = self
                            .memory
                            .send(u16::from(self.addrh) << 8 | u16::from(self.addrl), 0, false)
                            .unwrap();

                        self.a = self.alu(self.a, self.dl, self.ir >> 4, true);
                    }
                    OP_CMP => {
                        self.dl = self
                            .memory
                            .send(u16::from(self.addrh) << 8 | u16::from(self.addrl), 0, false)
                            .unwrap();

                        self.alu(self.a, self.dl, 0x01, false);
                    }
                    OP_LDA => {
                        self.a = self
                            .memory
                            .send(u16::from(self.addrh) << 8 | u16::from(self.addrl), 0, false)
                            .unwrap();

                        self.set_neg(self.a & 0x80 > 0);
                        self.set_zero(self.a == 0);
                    }
                    OP_LDH => {
                        self.h = self
                            .memory
                            .send(u16::from(self.addrh) << 8 | u16::from(self.addrl), 0, false)
                            .unwrap();

                        self.set_neg(self.h & 0x80 > 0);
                        self.set_zero(self.h == 0);
                    }
                    OP_STA => {
                        self.memory
                            .send(
                                u16::from(self.addrh) << 8 | u16::from(self.addrl),
                                self.a,
                                true,
                            )
                            .unwrap();
                    }
                    _ => {}
                }

                CPUState::Fetch
            }
            CPUState::AbsoluteH => {
                self.addrl = self
                    .memory
                    .send(u16::from(self.pch) << 8 | u16::from(self.pcl), 0, false)
                    .unwrap();
                self.pc_inc();

                CPUState::AbsoluteH2
            }
            CPUState::AbsoluteH2 => {
                self.addrh = self
                    .memory
                    .send(u16::from(self.pch) << 8 | u16::from(self.pcl), 0, false)
                    .unwrap();
                self.pc_inc();

                CPUState::AbsoluteH3
            }
            CPUState::AbsoluteH3 => {
                let (result, carry) = self.addrl.overflowing_add(self.h);
                self.addrl = result;

                if carry {
                    CPUState::AbsoluteH4
                } else {
                    CPUState::AbsoluteH5
                }
            }
            CPUState::AbsoluteH4 => {
                self.addrh = self.addrh.overflowing_add(1).0;

                CPUState::AbsoluteH5
            }
            CPUState::AbsoluteH5 => {
                match self.ir & 0xF0 {
                    0..=OP_EOR => {
                        self.dl = self
                            .memory
                            .send(u16::from(self.addrh) << 8 | u16::from(self.addrl), 0, false)
                            .unwrap();

                        self.a = self.alu(self.a, self.dl, self.ir >> 4, true);
                    }
                    OP_CMP => {
                        self.dl = self
                            .memory
                            .send(u16::from(self.addrh) << 8 | u16::from(self.addrl), 0, false)
                            .unwrap();

                        self.alu(self.a, self.dl, 0x01, false);
                    }
                    OP_LDA => {
                        self.a = self
                            .memory
                            .send(u16::from(self.addrh) << 8 | u16::from(self.addrl), 0, false)
                            .unwrap();

                        self.set_neg(self.a & 0x80 > 0);
                        self.set_zero(self.a == 0);
                    }
                    OP_LDL => {
                        self.l = self
                            .memory
                            .send(u16::from(self.addrh) << 8 | u16::from(self.addrl), 0, false)
                            .unwrap();

                        self.set_neg(self.l & 0x80 > 0);
                        self.set_zero(self.l == 0);
                    }
                    OP_STA => {
                        self.memory
                            .send(
                                u16::from(self.addrh) << 8 | u16::from(self.addrl),
                                self.a,
                                true,
                            )
                            .unwrap();
                    }
                    _ => {}
                }

                CPUState::Fetch
            }
            CPUState::IndirectL => {
                self.dl = self
                    .memory
                    .send(u16::from(self.pch) << 8 | u16::from(self.pcl), 0, false)
                    .unwrap();
                self.pc_inc();

                CPUState::IndirectL2
            }
            CPUState::IndirectL2 => {
                self.dl = self.dl.overflowing_add(self.l).0;

                CPUState::IndirectL3
            }
            CPUState::IndirectL3 => {
                self.addrl = self.memory.send(u16::from(self.dl), 0, false).unwrap();
                self.dl = self.dl.overflowing_add(1).0;

                CPUState::IndirectL4
            }
            CPUState::IndirectL4 => {
                self.addrh = self.memory.send(u16::from(self.dl), 0, false).unwrap();

                CPUState::IndirectL5
            }
            CPUState::IndirectL5 => {
                match self.ir & 0xF0 {
                    0..=OP_EOR => {
                        self.dl = self
                            .memory
                            .send(u16::from(self.addrh) << 8 | u16::from(self.addrl), 0, false)
                            .unwrap();

                        self.a = self.alu(self.a, self.dl, self.ir >> 4, true);
                    }
                    OP_CMP => {
                        self.dl = self
                            .memory
                            .send(u16::from(self.addrh) << 8 | u16::from(self.addrl), 0, false)
                            .unwrap();

                        self.alu(self.a, self.dl, 0x01, false);
                    }
                    OP_LDA => {
                        self.a = self
                            .memory
                            .send(u16::from(self.addrh) << 8 | u16::from(self.addrl), 0, false)
                            .unwrap();

                        self.set_neg(self.a & 0x80 > 0);
                        self.set_zero(self.a == 0);
                    }
                    OP_STA => {
                        self.memory
                            .send(
                                u16::from(self.addrh) << 8 | u16::from(self.addrl),
                                self.a,
                                true,
                            )
                            .unwrap();
                    }
                    _ => {}
                }
                CPUState::Fetch
            }
            CPUState::IndirectH => {
                self.dl = self
                    .memory
                    .send(u16::from(self.pch) << 8 | u16::from(self.pcl), 0, false)
                    .unwrap();
                self.pc_inc();

                CPUState::IndirectH2
            }
            CPUState::IndirectH2 => {
                self.addrl = self.memory.send(u16::from(self.dl), 0, false).unwrap();
                self.dl = self.dl.overflowing_add(1).0;

                CPUState::IndirectH3
            }
            CPUState::IndirectH3 => {
                self.addrh = self.memory.send(u16::from(self.dl), 0, false).unwrap();

                let (result, carry) = self.addrl.overflowing_add(self.h);
                self.addrl = result;

                if carry {
                    CPUState::IndirectH4
                } else {
                    CPUState::IndirectH5
                }
            }
            CPUState::IndirectH4 => {
                self.addrh = self.addrh.overflowing_add(1).0;

                CPUState::IndirectH5
            }
            CPUState::IndirectH5 => {
                match self.ir & 0xF0 {
                    0..=OP_EOR => {
                        self.dl = self
                            .memory
                            .send(u16::from(self.addrh) << 8 | u16::from(self.addrl), 0, false)
                            .unwrap();

                        self.a = self.alu(self.a, self.dl, self.ir >> 4, true);
                    }
                    OP_CMP => {
                        self.dl = self
                            .memory
                            .send(u16::from(self.addrh) << 8 | u16::from(self.addrl), 0, false)
                            .unwrap();

                        self.alu(self.a, self.dl, 0x01, false);
                    }
                    OP_LDA => {
                        self.a = self
                            .memory
                            .send(u16::from(self.addrh) << 8 | u16::from(self.addrl), 0, false)
                            .unwrap();

                        self.set_neg(self.a & 0x80 > 0);
                        self.set_zero(self.a == 0);
                    }
                    OP_STA => {
                        self.memory
                            .send(
                                u16::from(self.addrh) << 8 | u16::from(self.addrl),
                                self.a,
                                true,
                            )
                            .unwrap();
                    }
                    _ => {}
                }
                CPUState::Fetch
            }
            CPUState::Combined => {
                match self.ir & 0xF0 {
                    0..=OP_EOR => {
                        self.dl = self
                            .memory
                            .send(u16::from(self.h) << 8 | u16::from(self.l), 0, false)
                            .unwrap();

                        self.a = self.alu(self.a, self.dl, self.ir >> 4, true);
                    }
                    OP_CMP => {
                        self.dl = self
                            .memory
                            .send(u16::from(self.h) << 8 | u16::from(self.l), 0, false)
                            .unwrap();

                        self.alu(self.a, self.dl, 0x01, false);
                    }
                    OP_LDA => {
                        self.a = self
                            .memory
                            .send(u16::from(self.h) << 8 | u16::from(self.l), 0, false)
                            .unwrap();

                        self.set_neg(self.a & 0x80 > 0);
                        self.set_zero(self.a == 0);
                    }
                    OP_LDH => {
                        self.h = self
                            .memory
                            .send(u16::from(self.h) << 8 | u16::from(self.l), 0, false)
                            .unwrap();

                        self.set_neg(self.h & 0x80 > 0);
                        self.set_zero(self.h == 0);
                    }
                    OP_LDL => {
                        self.l = self
                            .memory
                            .send(u16::from(self.h) << 8 | u16::from(self.l), 0, false)
                            .unwrap();

                        self.set_neg(self.l & 0x80 > 0);
                        self.set_zero(self.l == 0);
                    }
                    OP_STA => {
                        self.memory
                            .send(u16::from(self.h) << 8 | u16::from(self.l), self.a, true)
                            .unwrap();
                    }
                    _ => {}
                }

                CPUState::Fetch
            }
            _ => CPUState::End,
        }
    }

    pub fn run(&mut self, period: Duration, print_state: bool) {
        while self.state != CPUState::End {
            self.step();

            if print_state {
                println!("{self}");
            }

            thread::sleep(period);
        }
    }
}
