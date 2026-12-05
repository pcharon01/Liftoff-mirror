#![warn(clippy::all, clippy::pedantic)]
#![allow(clippy::redundant_field_names, clippy::too_many_lines)]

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
                (AddressingMode::Immediate, cpu::OP_ADC | cpu::ADDR_IMM),
                (AddressingMode::Absolute, cpu::OP_ADC | cpu::ADDR_ABS),
                (AddressingMode::ZeroPage, cpu::OP_ADC | cpu::ADDR_ZP),
                (AddressingMode::ZeroPageL, cpu::OP_ADC | cpu::ADDR_ZPL),
                (AddressingMode::AbsoluteL, cpu::OP_ADC | cpu::ADDR_ABSL),
                (AddressingMode::AbsoluteH, cpu::OP_ADC | cpu::ADDR_ABSH),
                (AddressingMode::IndirectL, cpu::OP_ADC | cpu::ADDR_INDL),
                (AddressingMode::IndirectH, cpu::OP_ADC | cpu::ADDR_INDH),
                (AddressingMode::Combined, cpu::OP_ADC | cpu::ADDR_CMB),
            ]),
        ),
        (
            String::from("sbc"),
            HashMap::from([
                (AddressingMode::Immediate, cpu::OP_SBC | cpu::ADDR_IMM),
                (AddressingMode::Absolute, cpu::OP_SBC | cpu::ADDR_ABS),
                (AddressingMode::ZeroPage, cpu::OP_SBC | cpu::ADDR_ZP),
                (AddressingMode::ZeroPageL, cpu::OP_SBC | cpu::ADDR_ZPL),
                (AddressingMode::AbsoluteL, cpu::OP_SBC | cpu::ADDR_ABSL),
                (AddressingMode::AbsoluteH, cpu::OP_SBC | cpu::ADDR_ABSH),
                (AddressingMode::IndirectL, cpu::OP_SBC | cpu::ADDR_INDL),
                (AddressingMode::IndirectH, cpu::OP_SBC | cpu::ADDR_INDH),
                (AddressingMode::Combined, cpu::OP_SBC | cpu::ADDR_CMB),
            ]),
        ),
        (
            String::from("and"),
            HashMap::from([
                (AddressingMode::Immediate, cpu::OP_AND | cpu::ADDR_IMM),
                (AddressingMode::Absolute, cpu::OP_AND | cpu::ADDR_ABS),
                (AddressingMode::ZeroPage, cpu::OP_AND | cpu::ADDR_ZP),
                (AddressingMode::ZeroPageL, cpu::OP_AND | cpu::ADDR_ZPL),
                (AddressingMode::AbsoluteL, cpu::OP_AND | cpu::ADDR_ABSL),
                (AddressingMode::AbsoluteH, cpu::OP_AND | cpu::ADDR_ABSH),
                (AddressingMode::IndirectL, cpu::OP_AND | cpu::ADDR_INDL),
                (AddressingMode::IndirectH, cpu::OP_AND | cpu::ADDR_INDH),
                (AddressingMode::Combined, cpu::OP_AND | cpu::ADDR_CMB),
            ]),
        ),
        (
            String::from("ora"),
            HashMap::from([
                (AddressingMode::Immediate, cpu::OP_ORA | cpu::ADDR_IMM),
                (AddressingMode::Absolute, cpu::OP_ORA | cpu::ADDR_ABS),
                (AddressingMode::ZeroPage, cpu::OP_ORA | cpu::ADDR_ZP),
                (AddressingMode::ZeroPageL, cpu::OP_ORA | cpu::ADDR_ZPL),
                (AddressingMode::AbsoluteL, cpu::OP_ORA | cpu::ADDR_ABSL),
                (AddressingMode::AbsoluteH, cpu::OP_ORA | cpu::ADDR_ABSH),
                (AddressingMode::IndirectL, cpu::OP_ORA | cpu::ADDR_INDL),
                (AddressingMode::IndirectH, cpu::OP_ORA | cpu::ADDR_INDH),
                (AddressingMode::Combined, cpu::OP_ORA | cpu::ADDR_CMB),
            ]),
        ),
        (
            String::from("eor"),
            HashMap::from([
                (AddressingMode::Immediate, cpu::OP_EOR | cpu::ADDR_IMM),
                (AddressingMode::Absolute, cpu::OP_EOR | cpu::ADDR_ABS),
                (AddressingMode::ZeroPage, cpu::OP_EOR | cpu::ADDR_ZP),
                (AddressingMode::ZeroPageL, cpu::OP_EOR | cpu::ADDR_ZPL),
                (AddressingMode::AbsoluteL, cpu::OP_EOR | cpu::ADDR_ABSL),
                (AddressingMode::AbsoluteH, cpu::OP_EOR | cpu::ADDR_ABSH),
                (AddressingMode::IndirectL, cpu::OP_EOR | cpu::ADDR_INDL),
                (AddressingMode::IndirectH, cpu::OP_EOR | cpu::ADDR_INDH),
                (AddressingMode::Combined, cpu::OP_EOR | cpu::ADDR_CMB),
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
                (AddressingMode::Immediate, cpu::OP_LDA | cpu::ADDR_IMM),
                (AddressingMode::Absolute, cpu::OP_LDA | cpu::ADDR_ABS),
                (AddressingMode::ZeroPage, cpu::OP_LDA | cpu::ADDR_ZP),
                (AddressingMode::AbsoluteH, cpu::OP_LDA | cpu::ADDR_ABSH),
                (AddressingMode::AbsoluteL, cpu::OP_LDA | cpu::ADDR_ABSL),
                (AddressingMode::ZeroPageL, cpu::OP_LDA | cpu::ADDR_ZPL),
                (AddressingMode::IndirectH, cpu::OP_LDA | cpu::ADDR_INDH),
                (AddressingMode::IndirectL, cpu::OP_LDA | cpu::ADDR_INDL),
                (AddressingMode::Combined, cpu::OP_LDA | cpu::ADDR_CMB),
            ]),
        ),
        (
            String::from("sta"),
            HashMap::from([
                (AddressingMode::Absolute, cpu::OP_STA | cpu::ADDR_ABS),
                (AddressingMode::ZeroPage, cpu::OP_STA | cpu::ADDR_ZP),
                (AddressingMode::AbsoluteH, cpu::OP_STA | cpu::ADDR_ABSH),
                (AddressingMode::AbsoluteL, cpu::OP_STA | cpu::ADDR_ABSL),
                (AddressingMode::ZeroPageL, cpu::OP_STA | cpu::ADDR_ZPL),
                (AddressingMode::IndirectH, cpu::OP_STA | cpu::ADDR_INDH),
                (AddressingMode::IndirectL, cpu::OP_STA | cpu::ADDR_INDL),
                (AddressingMode::Combined, cpu::OP_STA | cpu::ADDR_CMB),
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
        (
            String::from("cmp"),
            HashMap::from([
                (AddressingMode::Immediate, cpu::OP_CMP | cpu::ADDR_IMM),
                (AddressingMode::Absolute, cpu::OP_CMP | cpu::ADDR_ABS),
                (AddressingMode::ZeroPage, cpu::OP_CMP | cpu::ADDR_ZP),
                (AddressingMode::AbsoluteH, cpu::OP_CMP | cpu::ADDR_ABSH),
                (AddressingMode::AbsoluteL, cpu::OP_CMP | cpu::ADDR_ABSL),
                (AddressingMode::ZeroPageL, cpu::OP_CMP | cpu::ADDR_ZPL),
                (AddressingMode::IndirectH, cpu::OP_CMP | cpu::ADDR_INDH),
                (AddressingMode::IndirectL, cpu::OP_CMP | cpu::ADDR_INDL),
                (AddressingMode::Combined, cpu::OP_CMP | cpu::ADDR_CMB),
            ]),
        ),
    ])
}
