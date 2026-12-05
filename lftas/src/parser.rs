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
                        // BUG: Investugate potential panic on invalid decimal literal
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
