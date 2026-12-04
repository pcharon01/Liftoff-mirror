#![warn(clippy::all, clippy::pedantic)]
#![allow(
    clippy::redundant_field_names,
    clippy::too_many_lines,
    clippy::match_wildcard_for_single_variants
)]

use std::iter::Peekable;
use std::str::Chars;

#[derive(Debug, PartialEq, Clone)]
pub enum LexerToken {
    None,
    Address { value: u16 },
    Num { value: u8 },
    Text { content: String },
    Comma,
    Colon,
    Lparen,
    Rparen,
    Error,
}

#[derive(Debug, PartialEq)]
enum LexerFSMState {
    Start,
    Address,
    AddressBinValue,
    AddressOctValue,
    AddressDecValue,
    AddressHexValue,
    Num,
    NumBinValue,
    NumOctValue,
    NumDecValue,
    NumHexValue,
    Text,
    End,
}

pub struct Lexer<'l> {
    token: LexerToken,
    state: LexerFSMState,
    buffer: Peekable<Chars<'l>>,
    current_line: usize,
}

impl<'l> Lexer<'l> {
    pub fn new(buffer: &'l str) -> Self {
        Self {
            token: LexerToken::None,
            state: LexerFSMState::Start,
            buffer: buffer.chars().peekable(),
            current_line: 1,
        }
    }

    fn text_add_char(&mut self, symbol: char) {
        self.token = if let LexerToken::Text { content } = &self.token {
            let mut s = content.clone();
            s.push(symbol);
            LexerToken::Text { content: s }
        } else {
            LexerToken::Text {
                content: String::from(symbol),
            }
        };
    }

    fn address_add_digit(&mut self, symbol: char, radix: u32) {
        self.token = match self.token {
            LexerToken::Address { value } => {
                let digit = symbol.to_digit(radix).unwrap();

                LexerToken::Address {
                    value: value * u16::try_from(radix).unwrap() + u16::try_from(digit).unwrap(),
                }
            }
            _ => LexerToken::Address {
                value: u16::try_from(symbol.to_digit(radix).unwrap()).unwrap(),
            },
        }
    }

    // BUG: When working in base 10, encounter of a hex character triggers add with overflow
    fn num_add_digit(&mut self, symbol: char, radix: u32) {
        self.token = match self.token {
            LexerToken::Num { value } => {
                let digit = symbol.to_digit(radix).unwrap();

                LexerToken::Num {
                    value: value * u8::try_from(radix).unwrap() + u8::try_from(digit).unwrap(),
                }
            }
            _ => LexerToken::Num {
                value: u8::try_from(symbol.to_digit(radix).unwrap()).unwrap(),
            },
        }
    }

    fn next_symbol(&mut self) -> Option<char> {
        if let Some(s) = self.buffer.peek() {
            Some(*s)
        } else {
            None
        }
    }

    fn step(&mut self) {
        if let Some(symbol) = self.next_symbol() {
            self.state = match self.state {
                LexerFSMState::Start => {
                    if symbol == ':' {
                        self.token = LexerToken::Colon;
                        self.buffer.next();
                        LexerFSMState::End
                    } else if symbol == ',' {
                        self.token = LexerToken::Comma;
                        self.buffer.next();
                        LexerFSMState::End
                    } else if symbol == '(' {
                        self.token = LexerToken::Lparen;
                        self.buffer.next();
                        LexerFSMState::End
                    } else if symbol == ')' {
                        self.token = LexerToken::Rparen;
                        self.buffer.next();
                        LexerFSMState::End
                    } else if symbol == '$' {
                        LexerFSMState::Address
                    } else if symbol == '#' {
                        LexerFSMState::Num
                    } else if symbol == '\n' {
                        self.current_line += 1;
                        self.buffer.next();
                        LexerFSMState::Start
                    } else if symbol.is_whitespace() {
                        self.buffer.next();
                        LexerFSMState::Start
                    } else {
                        LexerFSMState::Text
                    }
                }
                LexerFSMState::Address => {
                    self.buffer.next();

                    if let Some(symbol) = self.next_symbol() {
                        if symbol == 'b' {
                            LexerFSMState::AddressBinValue
                        } else if symbol == 'o' {
                            LexerFSMState::AddressOctValue
                        } else if symbol == 'h' {
                            LexerFSMState::AddressHexValue
                        } else if symbol.is_ascii_digit() {
                            self.token = LexerToken::Address {
                                value: u16::try_from(symbol.to_digit(10).unwrap()).unwrap(),
                            };
                            LexerFSMState::AddressDecValue
                        } else {
                            self.token = LexerToken::Error;
                            LexerFSMState::End
                        }
                    } else {
                        self.token = LexerToken::Error;
                        LexerFSMState::End
                    }
                }
                LexerFSMState::AddressBinValue => {
                    self.buffer.next();

                    if let Some(symbol) = self.next_symbol() {
                        if symbol == '0' || symbol == '1' {
                            self.address_add_digit(symbol, 2);
                            LexerFSMState::AddressBinValue
                        } else {
                            LexerFSMState::End
                        }
                    } else {
                        self.token = LexerToken::Error;
                        LexerFSMState::End
                    }
                }
                LexerFSMState::AddressOctValue => {
                    self.buffer.next();

                    if let Some(symbol) = self.next_symbol() {
                        if symbol.is_ascii_digit() && symbol.to_digit(10).unwrap() < 8 {
                            self.address_add_digit(symbol, 8);
                            LexerFSMState::AddressOctValue
                        } else {
                            LexerFSMState::End
                        }
                    } else {
                        self.token = LexerToken::Error;
                        LexerFSMState::End
                    }
                }
                LexerFSMState::AddressDecValue => {
                    self.buffer.next();

                    if let Some(symbol) = self.next_symbol() {
                        if symbol.is_ascii_digit() {
                            self.address_add_digit(symbol, 10);
                            LexerFSMState::AddressDecValue
                        } else {
                            LexerFSMState::End
                        }
                    } else {
                        self.token = LexerToken::Error;
                        LexerFSMState::End
                    }
                }
                LexerFSMState::AddressHexValue => {
                    self.buffer.next();

                    if let Some(symbol) = self.next_symbol() {
                        if symbol.is_ascii_hexdigit() {
                            self.address_add_digit(symbol, 16);
                            LexerFSMState::AddressHexValue
                        } else {
                            LexerFSMState::End
                        }
                    } else {
                        self.token = LexerToken::Error;
                        LexerFSMState::End
                    }
                }
                LexerFSMState::Num => {
                    self.buffer.next();

                    if let Some(symbol) = self.next_symbol() {
                        if symbol == 'b' {
                            LexerFSMState::NumBinValue
                        } else if symbol == 'o' {
                            LexerFSMState::NumOctValue
                        } else if symbol == 'h' {
                            LexerFSMState::NumHexValue
                        } else if symbol.is_ascii_digit() {
                            self.token = LexerToken::Num {
                                value: u8::try_from(symbol.to_digit(10).unwrap()).unwrap(),
                            };
                            LexerFSMState::NumDecValue
                        } else {
                            self.token = LexerToken::Error;
                            LexerFSMState::End
                        }
                    } else {
                        self.token = LexerToken::Error;
                        LexerFSMState::End
                    }
                }
                LexerFSMState::NumBinValue => {
                    self.buffer.next();

                    if let Some(symbol) = self.next_symbol() {
                        if symbol == '0' || symbol == '1' {
                            self.num_add_digit(symbol, 2);
                            LexerFSMState::NumBinValue
                        } else {
                            LexerFSMState::End
                        }
                    } else {
                        self.token = LexerToken::Error;
                        LexerFSMState::End
                    }
                }
                LexerFSMState::NumOctValue => {
                    self.buffer.next();

                    if let Some(symbol) = self.next_symbol() {
                        if symbol.is_ascii_digit() && symbol.to_digit(10).unwrap() < 8 {
                            self.num_add_digit(symbol, 8);
                            LexerFSMState::NumOctValue
                        } else {
                            LexerFSMState::End
                        }
                    } else {
                        self.token = LexerToken::Error;
                        LexerFSMState::End
                    }
                }
                LexerFSMState::NumDecValue => {
                    self.buffer.next();

                    if let Some(symbol) = self.next_symbol() {
                        if symbol.is_ascii_digit() {
                            self.num_add_digit(symbol, 10);
                            LexerFSMState::NumDecValue
                        } else {
                            LexerFSMState::End
                        }
                    } else {
                        self.token = LexerToken::Error;
                        LexerFSMState::End
                    }
                }
                LexerFSMState::NumHexValue => {
                    self.buffer.next();

                    if let Some(symbol) = self.next_symbol() {
                        if symbol.is_ascii_hexdigit() {
                            self.num_add_digit(symbol, 16);
                            LexerFSMState::NumHexValue
                        } else {
                            LexerFSMState::End
                        }
                    } else {
                        self.token = LexerToken::Error;
                        LexerFSMState::End
                    }
                }
                LexerFSMState::Text => {
                    self.text_add_char(symbol);
                    self.buffer.next();

                    if let Some(symbol) = self.next_symbol() {
                        if symbol == ':'
                            || symbol == '('
                            || symbol == ')'
                            || symbol == ','
                            || symbol.is_whitespace()
                        {
                            LexerFSMState::End
                        } else {
                            LexerFSMState::Text
                        }
                    } else {
                        LexerFSMState::End
                    }
                }
                _ => {
                    self.token = LexerToken::Error;
                    LexerFSMState::End
                }
            }
        } else {
            self.token = LexerToken::None;
            self.state = LexerFSMState::End;
        }
    }

    pub fn get_current_line(&self) -> usize {
        self.current_line
    }

    pub fn next_token(&mut self) -> LexerToken {
        self.token = LexerToken::None;
        self.state = LexerFSMState::Start;

        while self.state != LexerFSMState::End {
            self.step();
        }

        self.token.clone()
    }
}
