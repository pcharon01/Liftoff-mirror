use std::fs::File;
use std::io::Write;
use std::io::BufWriter;
use peekread::BufPeekReader;

use crate::lexer::{Lexer, LexerToken};

const OP_ADC_IMM: u8 = 0x01;
const OP_ADC_ABS: u8 = 0x02;
const OP_ADC_ZP: u8 = 0x03;

const OP_STA_ZP: u8 = 0x0A;
const OP_STA_ZPL: u8 = 0x0B;
const OP_STA_ABS: u8 = 0x0C;

const OP_LDA_ZP: u8 = 0x12;
const OP_LDA_ZPL: u8 = 0x13;
const OP_LDA_ABS: u8 = 0x14;

const OP_TLA: u8 = 0x20;
const OP_THA: u8 = 0x21;
const OP_TAL: u8 = 0x22;
const OP_TAH: u8 = 0x23;

const OP_CLC: u8 = 0x24;
const OP_CLV: u8 = 0x25;

#[derive(Debug, PartialEq)]
pub enum ParserFSMState {
    Start,
    Adc,
    Sta,
    StaL,
    StaAbsZpL,
    Lda,
    LdaL,
    LdaAbsZpL,
    End,
    Error { message: String }
}

pub struct Parser {
    state: ParserFSMState,
    output: BufWriter<File>,
    lexer: Lexer,
    print_status: bool
}

impl Parser {
    pub fn new(input: File, output: File, print_status: bool) -> Self {
        Self {
            state: ParserFSMState::Start,
            output: BufWriter::new(output),
            lexer: Lexer::new(BufPeekReader::new(input)),
            print_status: print_status
        }
    }

    fn step(&mut self) {
        let token = self.lexer.next_token();

        if self.print_status {
            println!("State: {:?}\t Token: {:?}", self.state, token);
        }

        self.state = match self.state {
            ParserFSMState::Start => {
                match token {
                    LexerToken::Text { content } => {
                        match content.to_lowercase().as_str() {
                            "adc" => ParserFSMState::Adc,
                            "sta" => ParserFSMState::Sta,
                            "lda" => ParserFSMState::Lda,
                            "tla" => {
                                let out = [OP_TLA];
                                self.output.write(&out).unwrap();
                                ParserFSMState::Start
                            },
                            "tha" => {
                                let out = [OP_THA];
                                self.output.write(&out).unwrap();
                                ParserFSMState::Start
                            },
                            "tal" => {
                                let out = [OP_TAL];
                                self.output.write(&out).unwrap();
                                ParserFSMState::Start
                            },
                            "tah" => {
                                let out = [OP_TAH];
                                self.output.write(&out).unwrap();
                                ParserFSMState::Start
                            },
                            "clc" => {
                                let out = [OP_CLC];
                                self.output.write(&out).unwrap();
                                ParserFSMState::Start
                            },
                            "clv" => {
                                let out = [OP_CLV];
                                self.output.write(&out).unwrap();
                                ParserFSMState::Start
                            },
                            _ => ParserFSMState::Error {
                                message: String::from("Unknown instruction")
                            }
                        }
                    },
                    LexerToken::None => ParserFSMState::End,
                    _ => ParserFSMState::Error {
                        message: String::from("Expected instruction")
                    }
                }
            },
            ParserFSMState::Adc => {
                match token {
                    LexerToken::Num { value } => {
                        let out = [OP_ADC_IMM, value];
                        self.output.write(&out).unwrap();

                        ParserFSMState::Start
                    },
                    LexerToken::Address { value } => {
                        if value < 256 {
                            let zp = (value & 0xFF) as u8;

                            let out = [OP_ADC_ZP, zp];
                            self.output.write(&out).unwrap();
                        } else {
                            let hi = (value & 0xFF) as u8;
                            let lo = ((value >> 8) & 0xFF) as u8;
                            let out = [OP_ADC_ABS, hi, lo];

                            self.output.write(&out).unwrap();
                        }

                        ParserFSMState::Start
                    },
                    _ => ParserFSMState::Error {
                        message: String::from("Syntax error on ADC")
                    }
                }
            },
            ParserFSMState::Sta => {
                match token {
                    LexerToken::Address { value } => {
                        if value < 256 {
                            let zp = (value & 0xFF) as u8;

                            let out = [OP_STA_ZP, zp];
                            self.output.write(&out).unwrap();
                        } else {
                            let addl = (value & 0xFF) as u8;
                            let addh = (value >> 8) as u8;

                            let out = [OP_STA_ABS, addl, addh];
                            self.output.write(&out).unwrap();
                        }

                        ParserFSMState::Start
                    },
                    LexerToken::Text { content } => {
                        match content.as_str() {
                            "L" => ParserFSMState::StaL,
                            _ => ParserFSMState::Error {
                                message: String::from("Expected L register")
                            }
                        }
                    },
                    _ => ParserFSMState::Error {
                        message: String::from("Syntax error on STA")
                    }
                }
            },
            ParserFSMState::StaL => {
                if let LexerToken::Comma = token {
                    ParserFSMState::StaAbsZpL
                } else {
                    ParserFSMState::Error {
                        message: String::from("Expected comma after L")
                    }
                }
            },
            ParserFSMState::StaAbsZpL => {
                match token {
                    LexerToken::Address { value } => {
                        if value < 256 {
                            let zp = (value & 0xFF) as u8;

                            let out = [OP_STA_ZPL, zp];
                            self.output.write(&out).unwrap();
                        }

                        ParserFSMState::Start
                    },
                    _ => ParserFSMState::Error {
                        message: String::from("Expected address")
                    }
                }
            },
            ParserFSMState::Lda => {
                match token {
                    LexerToken::Address { value } => {
                        if value < 256 {
                            let zp = (value & 0xFF) as u8;

                            let out = [OP_LDA_ZP, zp];
                            self.output.write(&out).unwrap();
                        } else {
                            let addl = (value & 0xFF) as u8;
                            let addh = (value >> 8) as u8;

                            let out = [OP_LDA_ABS, addl, addh];
                            self.output.write(&out).unwrap();
                        }

                        ParserFSMState::Start
                    },
                    LexerToken::Text { content } => {
                        match content.as_str() {
                            "L" => ParserFSMState::LdaL,
                            _ => ParserFSMState::Error {
                                message: String::from("Expected L register")
                            }
                        }
                    },
                    _ => ParserFSMState::Error {
                        message: String::from("Syntax error on LDA")
                    }
                }
            },
            ParserFSMState::LdaL => {
                if let LexerToken::Comma = token {
                    ParserFSMState::LdaAbsZpL
                } else {
                    ParserFSMState::Error {
                        message: String::from("Missing comma after L")
                    }
                }
            },
            ParserFSMState::LdaAbsZpL => {
                match token {
                    LexerToken::Address { value } => {
                        if value < 256 {
                            let zp = (value & 0xFF) as u8;

                            let out = [OP_LDA_ZPL, zp];
                            self.output.write(&out).unwrap();
                        }

                        ParserFSMState::Start
                    },
                    _ => ParserFSMState::Error {
                        message: String::from("Expected address")
                    }
                }
            },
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

            if let ParserFSMState::Error{message} = &self.state {
                println!("Error on line {}: {}", self.lexer.get_current_line(),
                    message);
                break;
            }
        }
    }
}
