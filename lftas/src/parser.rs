#![warn(clippy::all, clippy::pedantic)]
#![allow(clippy::redundant_field_names, clippy::similar_names)]

use std::collections::HashMap;
use std::io::Write;

use crate::lexer::{Lexer, LexerToken};
use crate::opcodes::{self, AddressingMode};

type Instruction = HashMap<AddressingMode, u8>;

#[derive(Debug, PartialEq)]
pub enum ParserFSMState {
    Start,
    NotImplied {
        instruction: Instruction,
    },
    HasB {
        instruction: Instruction,
    },
    Combined {
        instruction: Instruction,
    },
    HasBL {
        instruction: HashMap<AddressingMode, u8>,
    },
    IndirectL {
        instruction: Instruction,
    },
    IndirectL2,
    HasH {
        instruction: Instruction,
    },
    HasHC {
        instruction: Instruction,
    },
    IndirectH {
        instruction: Instruction,
    },
    IndirectH2,
    HasL {
        instruction: Instruction,
    },
    HasLC {
        instruction: Instruction,
    },
    Comment,
    End,
    Error {
        message: String,
    },
}

pub struct Parser<'p> {
    state: ParserFSMState,
    output: &'p mut dyn Write,
    lexer: Lexer<'p>,
    print_state: bool,
    opcodes: HashMap<String, Instruction>,
}

impl<'p> Parser<'p> {
    pub fn new(input: &'p str, output: &'p mut dyn Write, print_state: bool) -> Self {
        Self {
            state: ParserFSMState::Start,
            output: output,
            lexer: Lexer::new(input),
            print_state: print_state,
            opcodes: opcodes::generate_opcodes_table(),
        }
    }

    fn step(&mut self) {
        let token = self.lexer.next_token();

        if self.print_state {
            println!("State: {:?}\t Token: {:?}", self.state, token);
        }

        self.state = match &self.state {
            ParserFSMState::Start => match token {
                LexerToken::Text { content } => match content.to_lowercase().as_str() {
                    "/*" => ParserFSMState::Comment,
                    _ => {
                        if let Some(instruction) = self.opcodes.get(&content.to_lowercase()) {
                            if let Some(&opcode) = instruction.get(&AddressingMode::Implied) {
                                let out = [opcode];
                                self.output.write_all(&out).unwrap();

                                ParserFSMState::Start
                            } else {
                                ParserFSMState::NotImplied {
                                    instruction: instruction.clone(),
                                }
                            }
                        } else {
                            ParserFSMState::Error {
                                message: format!("Unexpected token: {content}"),
                            }
                        }
                    }
                },
                LexerToken::None => ParserFSMState::End,
                _ => ParserFSMState::Error {
                    message: String::from("Expected instruction"),
                },
            },
            ParserFSMState::NotImplied { instruction } => match token {
                LexerToken::Text { content } => match content.as_str() {
                    "H" => ParserFSMState::HasH {
                        instruction: instruction.clone(),
                    },
                    "L" => ParserFSMState::HasL {
                        instruction: instruction.clone(),
                    },
                    _ => ParserFSMState::Error {
                        message: format!("Unexpected token: {content}"),
                    },
                },
                LexerToken::Num { value } => {
                    if let Some(&opcode) = instruction.get(&AddressingMode::Immediate) {
                        let out = [opcode, value];
                        self.output.write_all(&out).unwrap();

                        ParserFSMState::Start
                    } else {
                        ParserFSMState::Error {
                            message: String::from(
                                "Instruction does not support immediate addressing",
                            ),
                        }
                    }
                }
                LexerToken::Address { value } => {
                    if value < 256
                        && let Some(&opcode) = instruction.get(&AddressingMode::ZeroPage)
                    {
                        let out = [opcode, value.try_into().unwrap()];
                        self.output.write_all(&out).unwrap();

                        ParserFSMState::Start
                    } else if let Some(&opcode) = instruction.get(&AddressingMode::Absolute) {
                        let addh = (value >> 8) & 0xFF;
                        let addl = value & 0xFF;

                        let out = [opcode, addl.try_into().unwrap(), addh.try_into().unwrap()];
                        self.output.write_all(&out).unwrap();

                        ParserFSMState::Start
                    } else {
                        ParserFSMState::Error {
                            message: String::from(
                                "Instruction does not support absolute addressing",
                            ),
                        }
                    }
                }
                LexerToken::Lparen => ParserFSMState::HasB {
                    instruction: instruction.clone(),
                },
                _ => ParserFSMState::Error {
                    message: String::from("Invalid syntax"),
                },
            },
            ParserFSMState::HasB { instruction } => match token {
                LexerToken::Text { content } => match content.as_str() {
                    "L" => ParserFSMState::HasBL {
                        instruction: instruction.clone(),
                    },
                    "HL" => ParserFSMState::Combined {
                        instruction: instruction.clone(),
                    },
                    _ => ParserFSMState::Error {
                        message: String::from("Expected L or HL"),
                    },
                },
                _ => ParserFSMState::Error {
                    message: String::from("Expected L or HL"),
                },
            },
            ParserFSMState::Combined { instruction } => match token {
                LexerToken::Rparen => {
                    if let Some(&opcode) = instruction.get(&AddressingMode::Combined) {
                        let out = [opcode];
                        self.output.write_all(&out).unwrap();

                        ParserFSMState::Start
                    } else {
                        ParserFSMState::Error {
                            message: String::from(
                                "Instruction does not support combined addressing",
                            ),
                        }
                    }
                }
                _ => ParserFSMState::Error {
                    message: String::from("Expected closing bracket"),
                },
            },
            ParserFSMState::HasBL { instruction } => match token {
                LexerToken::Comma => ParserFSMState::IndirectL {
                    instruction: instruction.clone(),
                },
                _ => ParserFSMState::Error {
                    message: String::from("Expected comma after L"),
                },
            },
            ParserFSMState::IndirectL { instruction } => match token {
                LexerToken::Address { value } => {
                    if let Some(&opcode) = instruction.get(&AddressingMode::IndirectL) {
                        let out = [opcode, value.try_into().unwrap()];
                        self.output.write_all(&out).unwrap();

                        ParserFSMState::IndirectL2
                    } else {
                        ParserFSMState::Error {
                            message: String::from(
                                "Instruction does not support L-indexed indirect addressing",
                            ),
                        }
                    }
                }
                _ => ParserFSMState::Error {
                    message: String::from("Expected address after comma"),
                },
            },
            ParserFSMState::IndirectL2 => match token {
                LexerToken::Rparen => ParserFSMState::Start,
                _ => ParserFSMState::Error {
                    message: String::from("Expected closing bracket"),
                },
            },
            ParserFSMState::HasH { instruction } => match token {
                LexerToken::Comma => ParserFSMState::HasHC {
                    instruction: instruction.clone(),
                },
                _ => ParserFSMState::Error {
                    message: String::from("Expected comma after H"),
                },
            },
            ParserFSMState::HasHC { instruction } => match token {
                LexerToken::Address { value } => {
                    if let Some(&opcode) = instruction.get(&AddressingMode::AbsoluteH) {
                        let addh = (value >> 8) & 0xFF;
                        let addl = value & 0xFF;

                        let out = [opcode, addl.try_into().unwrap(), addh.try_into().unwrap()];
                        self.output.write_all(&out).unwrap();

                        ParserFSMState::Start
                    } else {
                        ParserFSMState::Error {
                            message: String::from("Invalid syntax"),
                        }
                    }
                }
                LexerToken::Lparen => ParserFSMState::IndirectH {
                    instruction: instruction.clone(),
                },
                _ => ParserFSMState::Error {
                    message: String::from("Invalid syntax"),
                },
            },
            ParserFSMState::IndirectH { instruction } => match token {
                LexerToken::Address { value } => {
                    if let Some(&opcode) = instruction.get(&AddressingMode::IndirectH) {
                        let out = [opcode, value.try_into().unwrap()];
                        self.output.write_all(&out).unwrap();

                        ParserFSMState::IndirectH2
                    } else {
                        ParserFSMState::Error {
                            message: String::from(
                                "Instruction does not support H-indexed insirect addressing",
                            ),
                        }
                    }
                }
                _ => ParserFSMState::Error {
                    message: String::from("Invalid syntax"),
                },
            },
            ParserFSMState::IndirectH2 => match token {
                LexerToken::Rparen => ParserFSMState::Start,
                _ => ParserFSMState::Error {
                    message: String::from("Expected closing brace"),
                },
            },
            ParserFSMState::HasL { instruction } => match token {
                LexerToken::Comma => ParserFSMState::HasLC {
                    instruction: instruction.clone(),
                },
                _ => ParserFSMState::Error {
                    message: String::from("Expected comma after L"),
                },
            },
            ParserFSMState::HasLC { instruction } => match token {
                LexerToken::Address { value } => {
                    if value < 256
                        && let Some(&opcode) = instruction.get(&AddressingMode::ZeroPageL)
                    {
                        let out = [opcode, value.try_into().unwrap()];
                        self.output.write_all(&out).unwrap();

                        ParserFSMState::Start
                    } else if let Some(&opcode) = instruction.get(&AddressingMode::AbsoluteL) {
                        let addh = (value >> 8) & 0xFF;
                        let addl = value & 0xFF;

                        let out = [opcode, addl.try_into().unwrap(), addh.try_into().unwrap()];
                        self.output.write_all(&out).unwrap();

                        ParserFSMState::Start
                    } else {
                        ParserFSMState::Error {
                            message: String::from("Invalid syntax"),
                        }
                    }
                }
                _ => ParserFSMState::Error {
                    message: String::from("Invalid syntax"),
                },
            },
            ParserFSMState::Comment => match token {
                LexerToken::Text { content } => {
                    if content == "*/" {
                        ParserFSMState::Start
                    } else {
                        ParserFSMState::Comment
                    }
                }
                _ => ParserFSMState::Comment,
            },
            _ => ParserFSMState::Error {
                message: String::from("Parser entered illegal state"),
            },
        }
    }

    pub fn parse(&mut self) -> Result<(), String> {
        loop {
            self.step();

            if self.state == ParserFSMState::End {
                return Ok(());
            }

            if let ParserFSMState::Error { message } = &self.state {
                return Err(format!(
                    "Error on line {}: {}",
                    self.lexer.get_current_line(),
                    message
                ));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn compile(code: &str, mut output: &mut Vec<u8>) -> Result<(), String> {
        let mut p = Parser::new(code, &mut output, false);
        p.parse()
    }

    #[test]
    fn test_adc() {
        let mut output: Vec<u8> = Vec::new();

        assert_eq!(compile("adc #5\n", &mut output), Ok(()));
        assert_eq!(output, vec![cpu::OP_ADC | cpu::ADDR_IMM, 0x05]);
    }

    #[test]
    fn test_lda() {
        let mut output: Vec<u8> = Vec::new();

        assert_eq!(compile("lda #h7\n", &mut output), Ok(()));
        assert_eq!(output, vec![cpu::OP_LDA | cpu::ADDR_IMM, 0x07]);
        output.clear();

        assert_eq!(compile("lda $h25\n", &mut output), Ok(()));
        assert_eq!(output, vec![cpu::OP_LDA | cpu::ADDR_ZP, 0x25]);
        output.clear();

        assert_eq!(compile("lda $h795\n", &mut output), Ok(()));
        assert_eq!(output, vec![cpu::OP_LDA | cpu::ADDR_ABS, 0x95, 0x07]);
        output.clear();

        assert_eq!(compile("lda L, $hd0\n", &mut output), Ok(()));
        assert_eq!(output, vec![cpu::OP_LDA | cpu::ADDR_ZPL, 0xD0]);
        output.clear();

        assert_eq!(compile("lda L, $h0585\n", &mut output), Ok(()));
        assert_eq!(output, vec![cpu::OP_LDA | cpu::ADDR_ABSL, 0x85, 0x05]);
        output.clear();

        assert_eq!(compile("lda H, $h0600\n", &mut output), Ok(()));
        assert_eq!(output, vec![cpu::OP_LDA | cpu::ADDR_ABSH, 0x00, 0x06]);
        output.clear();

        assert_eq!(compile("lda (L, $h66)\n", &mut output), Ok(()));
        assert_eq!(output, vec![cpu::OP_LDA | cpu::ADDR_INDL, 0x66]);
        output.clear();

        assert_eq!(compile("lda H, ($h15)\n", &mut output), Ok(()));
        assert_eq!(output, vec![cpu::OP_LDA | cpu::ADDR_INDH, 0x15]);
        output.clear();

        assert_eq!(compile("lda (HL)\n", &mut output), Ok(()));
        assert_eq!(output, vec![cpu::OP_LDA | cpu::ADDR_CMB]);
    }

    #[test]
    fn test_sta() {
        let mut output: Vec<u8> = Vec::new();

        assert_eq!(compile("sta $h25\n", &mut output), Ok(()));
        assert_eq!(output, vec![cpu::OP_STA | cpu::ADDR_ZP, 0x25]);
        output.clear();

        assert_eq!(compile("sta $h795\n", &mut output), Ok(()));
        assert_eq!(output, vec![cpu::OP_STA | cpu::ADDR_ABS, 0x95, 0x07]);
        output.clear();

        assert_eq!(compile("sta L, $hd0\n", &mut output), Ok(()));
        assert_eq!(output, vec![cpu::OP_STA | cpu::ADDR_ZPL, 0xD0]);
        output.clear();

        assert_eq!(compile("sta L, $h0585\n", &mut output), Ok(()));
        assert_eq!(output, vec![cpu::OP_STA | cpu::ADDR_ABSL, 0x85, 0x05]);
        output.clear();

        assert_eq!(compile("sta H, $h0600\n", &mut output), Ok(()));
        assert_eq!(output, vec![cpu::OP_STA | cpu::ADDR_ABSH, 0x00, 0x06]);
        output.clear();

        assert_eq!(compile("sta (L, $h66)\n", &mut output), Ok(()));
        assert_eq!(output, vec![cpu::OP_STA | cpu::ADDR_INDL, 0x66]);
        output.clear();

        assert_eq!(compile("sta H, ($h15)\n", &mut output), Ok(()));
        assert_eq!(output, vec![cpu::OP_STA | cpu::ADDR_INDH, 0x15]);
        output.clear();

        assert_eq!(compile("sta (HL)\n", &mut output), Ok(()));
        assert_eq!(output, vec![cpu::OP_STA | cpu::ADDR_CMB]);
    }

    #[test]
    fn test_cmp() {
        let mut output: Vec<u8> = Vec::new();

        assert_eq!(compile("cmp #h35\n", &mut output), Ok(()));
        assert_eq!(output, vec![cpu::OP_CMP | cpu::ADDR_IMM, 0x35]);
        output.clear();

        assert_eq!(compile("cmp $h25\n", &mut output), Ok(()));
        assert_eq!(output, vec![cpu::OP_CMP | cpu::ADDR_ZP, 0x25]);
        output.clear();

        assert_eq!(compile("cmp $h133\n", &mut output), Ok(()));
        assert_eq!(output, vec![cpu::OP_CMP | cpu::ADDR_ABS, 0x33, 0x01]);
        output.clear();

        assert_eq!(compile("cmp L, $h25\n", &mut output), Ok(()));
        assert_eq!(output, vec![cpu::OP_CMP | cpu::ADDR_ZPL, 0x25]);
        output.clear();

        assert_eq!(compile("cmp L, $h555\n", &mut output), Ok(()));
        assert_eq!(output, vec![cpu::OP_CMP | cpu::ADDR_ABSL, 0x55, 0x05]);
        output.clear();

        assert_eq!(compile("cmp H, $h256\n", &mut output), Ok(()));
        assert_eq!(output, vec![cpu::OP_CMP | cpu::ADDR_ABSH, 0x56, 0x02]);
        output.clear();

        assert_eq!(compile("cmp (L, $h33)\n", &mut output), Ok(()));
        assert_eq!(output, vec![cpu::OP_CMP | cpu::ADDR_INDL, 0x33]);
        output.clear();

        assert_eq!(compile("cmp H, ($h55)\n", &mut output), Ok(()));
        assert_eq!(output, vec![cpu::OP_CMP | cpu::ADDR_INDH, 0x55]);
        output.clear();

        assert_eq!(compile("cmp (HL)\n", &mut output), Ok(()));
        assert_eq!(output, vec![cpu::OP_CMP | cpu::ADDR_CMB]);
    }
}
