use std::fs::File;
use std::io::BufWriter;
use std::io::Write;

use crate::lexer::{Lexer, LexerToken};

#[derive(Debug, PartialEq)]
pub enum ParserFSMState {
    Start,
    Adc,
    Sta,
    StaL,
    StaH,
    StaAbsZpL,
    StaAbsH,
    StaIndL,
    StaIndL2,
    StaIndL3,
    StaIndLEnd,
    StaIndH,
    StaIndHEnd,
    StaCmb,
    Lda,
    LdaL,
    LdaH,
    LdaAbsZpL,
    LdaAbsH,
    LdaIndL,
    LdaIndL2,
    LdaIndL3,
    LdaIndLEnd,
    LdaIndH,
    LdaIndHEnd,
    LdaCmb,
    End,
    Comment,
    Error { message: String }
}

pub struct Parser<'p> {
    state: ParserFSMState,
    output: BufWriter<File>,
    lexer: Lexer<'p>,
    print_status: bool
}

impl<'p> Parser<'p> {
    pub fn new(input: &'p String, output: File, print_status: bool) -> Self {
        Self {
            state: ParserFSMState::Start,
            output: BufWriter::new(output),
            lexer: Lexer::new(input),
            print_status: print_status
        }
    }

    fn step(&mut self) {
        let token = self.lexer.next_token();

        if self.print_status {
            println!("State: {:?}\t Token: {:?}", self.state, token);
        }

        self.state = match self.state {
            ParserFSMState::Start => match token {
                LexerToken::Text { content } => match content.to_lowercase().as_str() {
                    "adc" => ParserFSMState::Adc,
                    "sta" => ParserFSMState::Sta,
                    "lda" => ParserFSMState::Lda,
                    "tla" => {
                        let out = [cpu::OP_TLA];
                        self.output.write(&out).unwrap();
                        ParserFSMState::Start
                    }
                    "tha" => {
                        let out = [cpu::OP_THA];
                        self.output.write(&out).unwrap();
                        ParserFSMState::Start
                    }
                    "tal" => {
                        let out = [cpu::OP_TAL];
                        self.output.write(&out).unwrap();
                        ParserFSMState::Start
                    }
                    "tah" => {
                        let out = [cpu::OP_TAH];
                        self.output.write(&out).unwrap();
                        ParserFSMState::Start
                    }
                    "clc" => {
                        let out = [cpu::OP_CLC];
                        self.output.write(&out).unwrap();
                        ParserFSMState::Start
                    }
                    "clv" => {
                        let out = [cpu::OP_CLV];
                        self.output.write(&out).unwrap();
                        ParserFSMState::Start
                    }
                    "/*" => ParserFSMState::Comment,
                    _ => ParserFSMState::Error {
                        message: String::from("Unknown instruction"),
                    }
                }
                LexerToken::None => ParserFSMState::End,
                _ => ParserFSMState::Error {
                    message: String::from("Expected instruction"),
                }
            }
            ParserFSMState::Adc => match token {
                LexerToken::Num { value } => {
                    let out = [cpu::OP_ADC_IMM, value];
                    self.output.write(&out).unwrap();

                    ParserFSMState::Start
                }
                LexerToken::Address { value } => {
                    if value < 256 {
                        let zp = (value & 0xFF) as u8;

                        let out = [cpu::OP_ADC_ZP, zp];
                        self.output.write(&out).unwrap();
                    } else {
                        let hi = (value & 0xFF) as u8;
                        let lo = ((value >> 8) & 0xFF) as u8;
                        let out = [cpu::OP_ADC_ABS, hi, lo];

                        self.output.write(&out).unwrap();
                    }

                    ParserFSMState::Start
                }
                _ => ParserFSMState::Error {
                    message: String::from("Syntax error on ADC"),
                }
            }
            ParserFSMState::Sta => match token {
                LexerToken::Address { value } => {
                    if value < 256 {
                        let zp = (value & 0xFF) as u8;

                        let out = [cpu::OP_STA_ZP, zp];
                        self.output.write(&out).unwrap();
                    } else {
                        let addl = (value & 0xFF) as u8;
                        let addh = (value >> 8) as u8;

                        let out = [cpu::OP_STA_ABS, addl, addh];
                        self.output.write(&out).unwrap();
                    }

                    ParserFSMState::Start
                }
                LexerToken::Text { content } => match content.as_str() {
                    "L" => ParserFSMState::StaL,
                    "H" => ParserFSMState::StaH,
                    _ => ParserFSMState::Error {
                        message: String::from("Expected L register"),
                    }
                }
                LexerToken::Lparen => ParserFSMState::StaIndL,
                _ => ParserFSMState::Error {
                    message: String::from("Syntax error on STA"),
                }
            }
            ParserFSMState::StaL => {
                if let LexerToken::Comma = token {
                    ParserFSMState::StaAbsZpL
                } else {
                    ParserFSMState::Error {
                        message: String::from("Expected comma after L")
                    }
                }
            }
            ParserFSMState::StaH => {
                if let LexerToken::Comma = token {
                    ParserFSMState::StaAbsH
                } else {
                    ParserFSMState::Error {
                        message: String::from("Expected comma after H")
                    }
                }
            }
            ParserFSMState::StaAbsZpL => match token {
                LexerToken::Address { value } => {
                    if value < 256 {
                        let zp = (value & 0xFF) as u8;

                        let out = [cpu::OP_STA_ZPL, zp];
                        self.output.write(&out).unwrap();
                    } else {
                        let addh = ((value >> 8) & 0xFF) as u8;
                        let addl = (value & 0xFF) as u8;

                        let out = [cpu::OP_STA_ABS_L, addl, addh];
                        self.output.write(&out).unwrap();
                    }

                    ParserFSMState::Start
                }
                _ => ParserFSMState::Error {
                    message: String::from("Expected address")
                }
            }
            ParserFSMState::StaAbsH => match token {
                LexerToken::Address { value } => {
                    let addh = ((value >> 8) & 0xFF) as u8;
                    let addl = (value & 0xFF) as u8;

                    let out = [cpu::OP_STA_ABS_H, addl, addh];
                    self.output.write(&out).unwrap();

                    ParserFSMState::Start
                }
                LexerToken::Lparen => ParserFSMState::StaIndH,
                _ => ParserFSMState::Error {
                    message: String::from("Expected address")
                }
            }
            ParserFSMState::StaIndL => {
                if let LexerToken::Text { content } = token {
                    if content == String::from("L") {
                        ParserFSMState::StaIndL2
                    } else if content == String::from("HL") {
                        ParserFSMState::StaCmb
                    } else {
                        ParserFSMState::Error {
                            message: String::from("Expected L register or HL")
                        }
                    }
                } else {
                    ParserFSMState::Error {
                        message: String::from("Expected L register or HL")
                    }
                }
            }
            ParserFSMState::StaIndL2 => match token {
                LexerToken::Comma => ParserFSMState::StaIndL3,
                _ => ParserFSMState::Error {
                    message: String::from("Expected comma after L")
                }
            }
            ParserFSMState::StaIndL3 => match token {
                LexerToken::Address { value } => {
                    if value > 255 {
                        ParserFSMState::Error {
                            message: String::from("Indirect-L addressing only supports zeropage addresses")
                        }
                    } else {
                        let out = [cpu::OP_STA_IND_L, value as u8];
                        self.output.write(&out).unwrap();

                        ParserFSMState::StaIndLEnd
                    }
                }
                _ => ParserFSMState::Error {
                    message: String::from("Expected address")
                }
            }
            ParserFSMState::StaIndLEnd => match token {
                LexerToken::Rparen => ParserFSMState::Start,
                _ => ParserFSMState::Error {
                    message: String::from("Expected closing bracket")
                }
            }
            ParserFSMState::StaIndH => match token {
                LexerToken::Address { value } => {
                    if value > 255 {
                        ParserFSMState::Error {
                            message: String::from("Indirect-H addressing only supports zeropage addresses")
                        }
                    } else {
                        let out = [cpu::OP_STA_IND_H, value as u8];
                        self.output.write(&out).unwrap();

                        ParserFSMState::StaIndHEnd
                    }
                }
                _ => ParserFSMState::Error {
                    message: String::from("Expected address")
                }
            }
            ParserFSMState::StaIndHEnd => match token {
                LexerToken::Rparen => ParserFSMState::Start,
                _ => ParserFSMState::Error {
                    message: String::from("Expected closing bracket")
                }
            }
            ParserFSMState::StaCmb => match token {
                LexerToken::Rparen => {
                    let out = [cpu::OP_STA_CMB];
                    self.output.write(&out).unwrap();
                    ParserFSMState::Start
                }
                _ => ParserFSMState::Error {
                    message: String::from("Expected closing bracket")
                }
            }
            ParserFSMState::Lda => match token {
                LexerToken::Num { value } => {
                    let out = [cpu::OP_LDA_IMM, value];
                    self.output.write(&out).unwrap();

                    ParserFSMState::Start
                }
                LexerToken::Address { value } => {
                    if value < 256 {
                        let zp = (value & 0xFF) as u8;

                        let out = [cpu::OP_LDA_ZP, zp];
                        self.output.write(&out).unwrap();
                    } else {
                        let addl = (value & 0xFF) as u8;
                        let addh = (value >> 8) as u8;

                        let out = [cpu::OP_LDA_ABS, addl, addh];
                        self.output.write(&out).unwrap();
                    }

                    ParserFSMState::Start
                }
                LexerToken::Text { content } => match content.as_str() {
                    "L" => ParserFSMState::LdaL,
                    "H" => ParserFSMState::LdaH,
                    _ => ParserFSMState::Error {
                        message: String::from("Expected L register")
                    }
                }
                LexerToken::Lparen => ParserFSMState::LdaIndL,
                _ => ParserFSMState::Error {
                    message: String::from("Syntax error on LDA")
                }
            }
            ParserFSMState::LdaL => {
                if let LexerToken::Comma = token {
                    ParserFSMState::LdaAbsZpL
                } else {
                    ParserFSMState::Error {
                        message: String::from("Missing comma after L")
                    }
                }
            }
            ParserFSMState::LdaH => {
                if let LexerToken::Comma = token {
                    ParserFSMState::LdaAbsH
                } else {
                    ParserFSMState::Error {
                        message: String::from("Missing comma after H")
                    }
                }
            }
            ParserFSMState::LdaAbsZpL => match token {
                LexerToken::Address { value } => {
                    if value < 256 {
                        let zp = (value & 0xFF) as u8;

                        let out = [cpu::OP_LDA_ZPL, zp];
                        self.output.write(&out).unwrap();
                    } else {
                        let addh = ((value >> 8) & 0xFF) as u8;
                        let addl = (value & 0xFF) as u8;

                        let out = [cpu::OP_LDA_ABS_L, addl, addh];
                        self.output.write(&out).unwrap();
                    }

                    ParserFSMState::Start
                }
                _ => ParserFSMState::Error {
                    message: String::from("Expected address")
                }
            }
            ParserFSMState::LdaAbsH => match token {
                LexerToken::Address { value } => {
                    let addh = ((value >> 8) & 0xFF) as u8;
                    let addl = (value & 0xFF) as u8;

                    let out = [cpu::OP_LDA_ABS_H, addl, addh];
                    self.output.write(&out).unwrap();

                    ParserFSMState::Start
                }
                LexerToken::Lparen => ParserFSMState::LdaIndH,
                _ => ParserFSMState::Error {
                    message: String::from("Expected address")
                }
            }
            ParserFSMState::LdaIndL => {
                if let LexerToken::Text { content } = token {
                    if content == String::from("L") {
                        ParserFSMState::LdaIndL2
                    } else if content == String::from("HL") {
                        ParserFSMState::LdaCmb
                    } else {
                        ParserFSMState::Error {
                            message: String::from("Expected L register or HL")
                        }
                    }
                } else {
                    ParserFSMState::Error {
                        message: String::from("Expected L register or HL")
                    }
                }
            }
            ParserFSMState::LdaIndL2 => match token {
                LexerToken::Comma => ParserFSMState::LdaIndL3,
                _ => ParserFSMState::Error {
                    message: String::from("Expected comma after L")
                }
            }
            ParserFSMState::LdaIndL3 => match token {
                LexerToken::Address { value } => {
                    if value > 255 {
                        ParserFSMState::Error {
                            message: String::from("Indirect-L addressing only supports zeropage addresses")
                        }
                    } else {
                        let out = [cpu::OP_LDA_IND_L, value as u8];
                        self.output.write(&out).unwrap();

                        ParserFSMState::LdaIndLEnd
                    }
                }
                _ => ParserFSMState::Error {
                    message: String::from("Expected address")
                }
            }
            ParserFSMState::LdaIndLEnd => match token {
                LexerToken::Rparen => ParserFSMState::Start,
                _ => ParserFSMState::Error {
                    message: String::from("Expected closing bracket")
                }
            }
            ParserFSMState::LdaIndH => match token {
                LexerToken::Address { value } => {
                    if value > 255 {
                        ParserFSMState::Error {
                            message: String::from("Indirect-H addressing only supports zeropage addresses")
                        }
                    } else {
                        let out = [cpu::OP_LDA_IND_H, value as u8];
                        self.output.write(&out).unwrap();

                        ParserFSMState::LdaIndHEnd
                    }
                }
                _ => ParserFSMState::Error {
                    message: String::from("Expected address")
                }
            }
            ParserFSMState::LdaIndHEnd => match token {
                LexerToken::Rparen => ParserFSMState::Start,
                _ => ParserFSMState::Error {
                    message: String::from("Expected closing bracket")
                }
            }
            ParserFSMState::LdaCmb => match token {
                LexerToken::Rparen => {
                    let out = [cpu::OP_LDA_CMB];
                    self.output.write(&out).unwrap();
                    ParserFSMState::Start
                }
                _ => ParserFSMState::Error {
                    message: String::from("Expected closing bracket")
                }
            }
            ParserFSMState::Comment => match token {
                LexerToken::Text { content } =>
                    if content == "*/" {
                        ParserFSMState::Start
                    } else {
                        ParserFSMState::Comment
                    }
                _ => ParserFSMState::Comment
            }
            _ => ParserFSMState::Error {
                message: String::from("Misc error")
            }
        };
    }

    pub fn parse(&mut self) {
        loop {
            self.step();

            if self.state == ParserFSMState::End {
                if self.print_status {
                    println!("Compilation finished!");
                }

                break;
            }

            if let ParserFSMState::Error { message } = &self.state {
                println!(
                    "Error on line {}: {}",
                    self.lexer.get_current_line(),
                    message
                );
                break;
            }
        }
    }
}
