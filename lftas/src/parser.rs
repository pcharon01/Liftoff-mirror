use std::io::Write;

use crate::lexer::{Lexer, LexerToken};

#[derive(Debug, PartialEq)]
pub enum ParserFSMState {
    Start,
    Adc,
    Lda,
    LdaB,
    LdaBHL,
    LdaBL,
    LdaBLC,
    LdaBLCA,
    LdaH,
    LdaHC,
    LdaHCB,
    LdaHCBA,
    LdaL,
    LdaLC,
    Sta,
    StaB,
    StaBHL,
    StaBL,
    StaBLC,
    StaBLCA,
    StaH,
    StaHC,
    StaHCB,
    StaHCBA,
    StaL,
    StaLC,
    Comment,
    End,
    Error { message: String }
}

pub struct Parser<'p> {
    state: ParserFSMState,
    output: &'p mut dyn Write,
    lexer: Lexer<'p>,
    print_state: bool
}

impl<'p> Parser<'p> {
    pub fn new(
        input: &'p String,
        output: &'p mut dyn Write,
        print_state: bool
    ) -> Self {
        Self {
            state: ParserFSMState::Start,
            output: output,
            lexer: Lexer::new(input),
            print_state: print_state
        }
    }

    fn step(&mut self) {
        let token = self.lexer.next_token();

        if self.print_state {
            println!("State: {:?}\t Token: {:?}", self.state, token);
        }

        self.state = match self.state {
            ParserFSMState::Start => match token {
                LexerToken::Text { content } => match content.to_lowercase().as_str() {
                    "/*" => ParserFSMState::Comment,
                    "adc" => ParserFSMState::Adc,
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
                    "lda" => ParserFSMState::Lda,
                    "sta" => ParserFSMState::Sta,
                    "tah" => {
                        let out = [cpu::OP_TAH];
                        self.output.write(&out).unwrap();

                        ParserFSMState::Start
                    }
                    "tal" => {
                        let out = [cpu::OP_TAL];
                        self.output.write(&out).unwrap();

                        ParserFSMState::Start
                    }
                    "tha" => {
                        let out = [cpu::OP_THA];
                        self.output.write(&out).unwrap();

                        ParserFSMState::Start
                    }
                    "tla" => {
                        let out = [cpu::OP_TLA];
                        self.output.write(&out).unwrap();

                        ParserFSMState::Start
                    }
                    _ => ParserFSMState::Error {
                        message: format!("Unexpected token: {}", content)
                    }
                }
                LexerToken::None => ParserFSMState::End,
                _ => ParserFSMState::Error {
                    message: String::from("Expected instruction")
                }
            }
            ParserFSMState::Adc => match token {
                LexerToken::Num { value } => {
                    let out = [cpu::OP_ADC_IMM, value];
                    self.output.write(&out).unwrap();

                    ParserFSMState::Start
                }
                _ => ParserFSMState::Error {
                    message: String::from("Syntax error on ADC")
                }
            }
            ParserFSMState::Lda => match token {
                LexerToken::Num { value } => {
                    let out = [cpu::OP_LDA_IMM, value];
                    self.output.write(&out).unwrap();

                    ParserFSMState::Start
                }
                LexerToken::Text { content } => match content.as_str() {
                    "H" => ParserFSMState::LdaH,
                    "L" => ParserFSMState::LdaL,
                    _ => ParserFSMState::Error {
                        message: format!(
                            "Unexpected token after LDA: {}",
                            content
                        )
                    }
                }
                LexerToken::Address { value } => {
                    if value < 256 {
                        let out = [cpu::OP_LDA_ZP, value as u8];
                        self.output.write(&out).unwrap();
                    } else {
                        let addh = ((value >> 8) & 0xFF) as u8;
                        let addl = (value & 0xFF) as u8;

                        let out = [cpu::OP_LDA_ABS, addl, addh];
                        self.output.write(&out).unwrap();
                    }

                    ParserFSMState::Start
                }
                LexerToken::Lparen => ParserFSMState::LdaB,
                _ => ParserFSMState::Error {
                    message: String::from("Syntax error on LDA")
                }
            }
            ParserFSMState::LdaB => match token {
                LexerToken::Text { content } => {
                    if content == "L" {
                        ParserFSMState::LdaBL
                    } else if content == "HL" {
                        ParserFSMState::LdaBHL
                    } else {
                        ParserFSMState::Error {
                            message: String::from("Expected L after opening bracket")
                        }
                    }
                }
                _ => ParserFSMState::Error {
                    message: String::from("Expected L after opening bracket")
                }
            }
            ParserFSMState::LdaBHL => match token {
                LexerToken::Rparen => {
                    let out = [cpu::OP_LDA_CMB];
                    self.output.write(&out).unwrap();

                    ParserFSMState::Start
                }
                _ => ParserFSMState::Error {
                    message: String::from("Expected closing brace")
                }
            }
            ParserFSMState::LdaBL => match token {
                LexerToken::Comma => ParserFSMState::LdaBLC,
                _ => ParserFSMState::Error {
                    message: String::from("Expected comma after L")
                }
            }
            ParserFSMState::LdaBLC => match token {
                LexerToken::Address { value } => {
                    if value < 256 {
                        let out = [cpu::OP_LDA_IND_L, value as u8];
                        self.output.write(&out).unwrap();

                        ParserFSMState::LdaBLCA
                    } else {
                        ParserFSMState::Error {
                            message: String::from("Address too big: expected zero-page address")
                        }
                    }
                }
                _ => ParserFSMState::Error {
                    message: String::from("Expected zero-page address after comma")
                }
            }
            ParserFSMState::LdaBLCA => match token {
                LexerToken::Rparen => ParserFSMState::Start,
                _ => ParserFSMState::Error {
                    message: String::from("Expected closing bracket")
                }
            }
            ParserFSMState::LdaH => match token {
                LexerToken::Comma => ParserFSMState::LdaHC,
                _ => ParserFSMState::Error {
                    message: String::from("Expected comma after H")
                }
            }
            ParserFSMState::LdaHC => match token {
                LexerToken::Address { value } => {
                    let addh = ((value >> 8) & 0xFF) as u8;
                    let addl = (value & 0xFF) as u8;

                    let out = [cpu::OP_LDA_ABS_H, addl, addh];
                    self.output.write(&out).unwrap();

                    ParserFSMState::Start
                }
                LexerToken::Lparen => ParserFSMState::LdaHCB,
                _ => ParserFSMState::Error {
                    message: String::from("Expected address or indirect address")
                }
            }
            ParserFSMState::LdaHCB => match token {
                LexerToken::Address { value } => {
                    if value < 256 {
                        let out = [cpu::OP_LDA_IND_H, value as u8];
                        self.output.write(&out).unwrap();

                        ParserFSMState::LdaHCBA
                    } else {
                        ParserFSMState::Error {
                            message: String::from("Address too big: expected zero-page address")
                        }
                    }
                }
                _ => ParserFSMState::Error {
                    message: String::from("Expected zero-page address after comma")
                }
            }
            ParserFSMState::LdaHCBA => match token {
                LexerToken::Rparen => ParserFSMState::Start,
                _ => ParserFSMState::Error {
                    message: String::from("Expected closing bracket")
                }
            }
            ParserFSMState::LdaL => match token {
                LexerToken::Comma => ParserFSMState::LdaLC,
                _ => ParserFSMState::Error {
                    message: String::from("Expected comma after L")
                }
            }
            ParserFSMState::LdaLC => match token {
                LexerToken::Address { value } => {
                    if value < 256 {
                        let out = [cpu::OP_LDA_ZPL, value as u8];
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
            ParserFSMState::Sta => match token {
                LexerToken::Address { value } => {
                    if value < 256 {
                        let out = [cpu::OP_STA_ZP, value as u8];
                        self.output.write(&out).unwrap();
                    } else {
                        let addh = ((value >> 8) & 0xFF) as u8;
                        let addl = (value & 0xFF) as u8;

                        let out = [cpu::OP_STA_ABS, addl, addh];
                        self.output.write(&out).unwrap();
                    }

                    ParserFSMState::Start
                }
                LexerToken::Text { content } => match content.as_str() {
                    "H" => ParserFSMState::StaH,
                    "L" => ParserFSMState::StaL,
                    _ => ParserFSMState::Error {
                        message: format!(
                            "Unexpected token after STA: {}",
                            content
                        )
                    }
                }
                LexerToken::Lparen => ParserFSMState::StaB,
                _ => ParserFSMState::Error {
                    message: String::from("Syntax error on STA")
                }
            }
            ParserFSMState::StaB => match token {
                LexerToken::Text { content } => {
                    if content == "L" {
                        ParserFSMState::StaBL
                    } else if content == "HL" {
                        ParserFSMState::StaBHL
                    } else {
                        ParserFSMState::Error {
                            message: String::from("Expected L after opening bracket")
                        }
                    }
                }
                _ => ParserFSMState::Error {
                    message: String::from("Expected L after opening bracket")
                }
            }
            ParserFSMState::StaBHL => match token {
                LexerToken::Rparen => {
                    let out = [cpu::OP_STA_CMB];
                    self.output.write(&out).unwrap();

                    ParserFSMState::Start
                }
                _ => ParserFSMState::Error {
                    message: String::from("Expected closing brace")
                }
            }
            ParserFSMState::StaBL => match token {
                LexerToken::Comma => ParserFSMState::StaBLC,
                _ => ParserFSMState::Error {
                    message: String::from("Expected comma after L")
                }
            }
            ParserFSMState::StaBLC => match token {
                LexerToken::Address { value } => {
                    if value < 256 {
                        let out = [cpu::OP_STA_IND_L, value as u8];
                        self.output.write(&out).unwrap();

                        ParserFSMState::StaBLCA
                    } else {
                        ParserFSMState::Error {
                            message: String::from("Address too big: expected zero-page address")
                        }
                    }
                }
                _ => ParserFSMState::Error {
                    message: String::from("Expected zero-page address after comma")
                }
            }
            ParserFSMState::StaBLCA => match token {
                LexerToken::Rparen => ParserFSMState::Start,
                _ => ParserFSMState::Error {
                    message: String::from("Expected closing bracket")
                }
            }
            ParserFSMState::StaH => match token {
                LexerToken::Comma => ParserFSMState::StaHC,
                _ => ParserFSMState::Error {
                    message: String::from("Expected comma after H")
                }
            }
            ParserFSMState::StaHC => match token {
                LexerToken::Address { value } => {
                    let addh = ((value >> 8) & 0xFF) as u8;
                    let addl = (value & 0xFF) as u8;

                    let out = [cpu::OP_STA_ABS_H, addl, addh];
                    self.output.write(&out).unwrap();

                    ParserFSMState::Start
                }
                LexerToken::Lparen => ParserFSMState::StaHCB,
                _ => ParserFSMState::Error {
                    message: String::from("Expected address or indirect address")
                }
            }
            ParserFSMState::StaHCB => match token {
                LexerToken::Address { value } => {
                    if value < 256 {
                        let out = [cpu::OP_STA_IND_H, value as u8];
                        self.output.write(&out).unwrap();

                        ParserFSMState::StaHCBA
                    } else {
                        ParserFSMState::Error {
                            message: String::from("Address too big: expected zero-page address")
                        }
                    }
                }
                _ => ParserFSMState::Error {
                    message: String::from("Expected zero-page address after comma")
                }
            }
            ParserFSMState::StaL => match token {
                LexerToken::Comma => ParserFSMState::StaLC,
                _ => ParserFSMState::Error {
                    message: String::from("Expected comma after L")
                }
            }
            ParserFSMState::StaHCBA => match token {
                LexerToken::Rparen => ParserFSMState::Start,
                _ => ParserFSMState::Error {
                    message: String::from("Expected closing bracket")
                }
            }
            ParserFSMState::StaLC => match token {
                LexerToken::Address { value } => {
                    if value < 256 {
                        let out = [cpu::OP_STA_ZPL, value as u8];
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
            ParserFSMState::Comment => match token {
                LexerToken::Text { content } => {
                    if content == "*/" {
                        ParserFSMState::Start
                    } else {
                        ParserFSMState::Comment
                    }
                }
                _ => ParserFSMState::Comment
            }
            _ => ParserFSMState::Error {
                message: String::from("Parser entered illegal state")
            }
        }
    }

    pub fn parse(&mut self) -> Result<(), String> {
        loop {
            self.step();

            if self.state == ParserFSMState::End {
                return Ok(())
            }

            if let ParserFSMState::Error{ message } = &self.state {
                return Err(format!(
                    "Error on line {}: {}",
                    self.lexer.get_current_line(),
                    message
                ))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn compile(code: String, mut output: &mut Vec<u8>) -> Result<(), String> {
        let mut p = Parser::new(&code, &mut output, false);
        p.parse()
    }

    #[test]
    fn test_adc() {
        let mut output: Vec<u8> = Vec::new();

        assert_eq!(compile(String::from("adc #5\n"), &mut output), Ok(()));
        assert_eq!(output, vec![cpu::OP_ADC_IMM, 0x05]);
    }

    #[test]
    fn test_lda() {
        let mut output: Vec<u8> = Vec::new();

        assert_eq!(compile(String::from("lda #h7\n"), &mut output), Ok(()));
        assert_eq!(output, vec![cpu::OP_LDA_IMM, 0x07]);
        output.clear();

        assert_eq!(compile(String::from("lda $h25\n"), &mut output), Ok(()));
        assert_eq!(output, vec![cpu::OP_LDA_ZP, 0x25]);
        output.clear();

        assert_eq!(compile(String::from("lda $h795\n"), &mut output), Ok(()));
        assert_eq!(output, vec![cpu::OP_LDA_ABS, 0x95, 0x07]);
        output.clear();

        assert_eq!(compile(String::from("lda L, $hd0\n"), &mut output), Ok(()));
        assert_eq!(output, vec![cpu::OP_LDA_ZPL, 0xD0]);
        output.clear();

        assert_eq!(compile(String::from("lda L, $h0585\n"), &mut output), Ok(()));
        assert_eq!(output, vec![cpu::OP_LDA_ABS_L, 0x85, 0x05]);
        output.clear();

        assert_eq!(compile(String::from("lda H, $h0600\n"), &mut output), Ok(()));
        assert_eq!(output, vec![cpu::OP_LDA_ABS_H, 0x00, 0x06]);
        output.clear();

        assert_eq!(compile(String::from("lda (L, $h66)\n"), &mut output), Ok(()));
        assert_eq!(output, vec![cpu::OP_LDA_IND_L, 0x66]);
        output.clear();

        assert_eq!(compile(String::from("lda H, ($h15)\n"), &mut output), Ok(()));
        assert_eq!(output, vec![cpu::OP_LDA_IND_H, 0x15]);
        output.clear();

        assert_eq!(compile(String::from("lda (HL)\n"), &mut output), Ok(()));
        assert_eq!(output, vec![cpu::OP_LDA_CMB]);
    }

    #[test]
    fn test_sta() {
        let mut output: Vec<u8> = Vec::new();

        assert_eq!(compile(String::from("sta $h25\n"), &mut output), Ok(()));
        assert_eq!(output, vec![cpu::OP_STA_ZP, 0x25]);
        output.clear();

        assert_eq!(compile(String::from("sta $h795\n"), &mut output), Ok(()));
        assert_eq!(output, vec![cpu::OP_STA_ABS, 0x95, 0x07]);
        output.clear();

        assert_eq!(compile(String::from("sta L, $hd0\n"), &mut output), Ok(()));
        assert_eq!(output, vec![cpu::OP_STA_ZPL, 0xD0]);
        output.clear();

        assert_eq!(compile(String::from("sta L, $h0585\n"), &mut output), Ok(()));
        assert_eq!(output, vec![cpu::OP_STA_ABS_L, 0x85, 0x05]);
        output.clear();

        assert_eq!(compile(String::from("sta H, $h0600\n"), &mut output), Ok(()));
        assert_eq!(output, vec![cpu::OP_STA_ABS_H, 0x00, 0x06]);
        output.clear();

        assert_eq!(compile(String::from("sta (L, $h66)\n"), &mut output), Ok(()));
        assert_eq!(output, vec![cpu::OP_STA_IND_L, 0x66]);
        output.clear();

        assert_eq!(compile(String::from("sta H, ($h15)\n"), &mut output), Ok(()));
        assert_eq!(output, vec![cpu::OP_STA_IND_H, 0x15]);
        output.clear();

        assert_eq!(compile(String::from("sta (HL)\n"), &mut output), Ok(()));
        assert_eq!(output, vec![cpu::OP_STA_CMB]);
    }
}
