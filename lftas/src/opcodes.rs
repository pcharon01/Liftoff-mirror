#![warn(clippy::all, clippy::pedantic)]
#![allow(clippy::redundant_field_names)]

use std::collections::HashMap;

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum AddressingMode {
    Implied,
    Immediate,
    Absolute,
    ZeroPage,
    AbsoluteL,
    AbsoluteH,
    ZeroPageL,
    IndirectL,
    IndirectH,
    Combined,
}

pub fn generate_opcodes_table() -> HashMap<String, HashMap<AddressingMode, u8>> {
    HashMap::from([
        (
            String::from("adc"),
            HashMap::from([
                (AddressingMode::Immediate, cpu::OP_ADC_IMM),
                (AddressingMode::Absolute, cpu::OP_ADC_ABS),
                (AddressingMode::ZeroPage, cpu::OP_ADC_ZP),
            ]),
        ),
        (
            String::from("clc"),
            HashMap::from([(AddressingMode::Implied, cpu::OP_CLC)]),
        ),
        (
            String::from("clv"),
            HashMap::from([(AddressingMode::Implied, cpu::OP_CLV)]),
        ),
        (
            String::from("lda"),
            HashMap::from([
                (AddressingMode::Immediate, cpu::OP_LDA_IMM),
                (AddressingMode::Absolute, cpu::OP_LDA_ABS),
                (AddressingMode::ZeroPage, cpu::OP_LDA_ZP),
                (AddressingMode::AbsoluteH, cpu::OP_LDA_ABS_H),
                (AddressingMode::AbsoluteL, cpu::OP_LDA_ABS_L),
                (AddressingMode::ZeroPageL, cpu::OP_LDA_ZPL),
                (AddressingMode::IndirectH, cpu::OP_LDA_IND_H),
                (AddressingMode::IndirectL, cpu::OP_LDA_IND_L),
                (AddressingMode::Combined, cpu::OP_LDA_CMB),
            ]),
        ),
        (
            String::from("sta"),
            HashMap::from([
                (AddressingMode::Absolute, cpu::OP_STA_ABS),
                (AddressingMode::ZeroPage, cpu::OP_STA_ZP),
                (AddressingMode::AbsoluteH, cpu::OP_STA_ABS_H),
                (AddressingMode::AbsoluteL, cpu::OP_STA_ABS_L),
                (AddressingMode::ZeroPageL, cpu::OP_STA_ZPL),
                (AddressingMode::IndirectH, cpu::OP_STA_IND_H),
                (AddressingMode::IndirectL, cpu::OP_STA_IND_L),
                (AddressingMode::Combined, cpu::OP_STA_CMB),
            ]),
        ),
        (
            String::from("tah"),
            HashMap::from([(AddressingMode::Implied, cpu::OP_TAH)]),
        ),
        (
            String::from("tal"),
            HashMap::from([(AddressingMode::Implied, cpu::OP_TAL)]),
        ),
        (
            String::from("tha"),
            HashMap::from([(AddressingMode::Implied, cpu::OP_THA)]),
        ),
        (
            String::from("tla"),
            HashMap::from([(AddressingMode::Implied, cpu::OP_TLA)]),
        ),
    ])
}
