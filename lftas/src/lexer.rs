use std::fs::File;
use std::io::{BufRead, Read};

use peekread::{BufPeekReader, PeekRead};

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
    Error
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
    End
}

pub struct Lexer {
    token: LexerToken,
    state: LexerFSMState,
    peekreader: BufPeekReader<File>,
    current_line: usize
}

impl Lexer {
    pub fn new(peekreader: BufPeekReader<File>) -> Self {
        Self {
            token: LexerToken::None,
            state: LexerFSMState::Start,
            peekreader: peekreader,
            current_line: 1
        }
    }

    fn text_add_char(&mut self, symbol: char) {
        self.token = match &self.token {
            LexerToken::Text { content } => {
                let mut s = content.clone();
                s.push(symbol);
                LexerToken::Text { content: s }
            },
            _ => {
                let mut s = String::new();
                s.push(symbol);
                LexerToken::Text { content: s }
            }
        }
    }

    fn address_add_digit(&mut self, symbol: char, radix: u16) {
        self.token = match self.token {
            LexerToken::Address { value } => {
                let digit = symbol.to_digit(radix as u32).unwrap();

                LexerToken::Address {
                    value: value * radix + digit as u16
                }
            },
            _ => {
                LexerToken::Address {
                    value: symbol.to_digit(radix as u32).unwrap() as u16
                }
            }
        }
    }

    fn num_add_digit(&mut self, symbol: char, radix: u8) {
        self.token = match self.token {
            LexerToken::Num { value } => {
                let digit = symbol.to_digit(radix as u32).unwrap();

                LexerToken::Num {
                    value: value * radix + digit as u8
                }
            },
            _ => {
                LexerToken::Num {
                    value: symbol.to_digit(radix as u32).unwrap() as u8
                }
            }
        }
    }

    fn next_symbol(&mut self) -> Option<char> {
        let mut s: [u8; 1] = [0];

        if let Ok(size) = self.peekreader.peek().read(&mut s) {
            if size > 0 {
                Some(s[0] as char)
            } else {
                None
            }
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
                        self.peekreader.consume(1);
                        LexerFSMState::End
                    } else if symbol == ',' {
                        self.token = LexerToken::Comma;
                        self.peekreader.consume(1);
                        LexerFSMState::End
                    } else if symbol == '(' {
                        self.token = LexerToken::Lparen;
                        self.peekreader.consume(1);
                        LexerFSMState::End
                    } else if symbol == ')' {
                        self.token = LexerToken::Rparen;
                        self.peekreader.consume(1);
                        LexerFSMState::End
                    } else if symbol == '$' {
                        LexerFSMState::Address
                    } else if symbol == '#' {
                        LexerFSMState::Num
                    } else if symbol == '\n' {
                        self.current_line += 1;
                        self.peekreader.consume(1);
                        LexerFSMState::Start
                    } else if symbol.is_whitespace() {
                        self.peekreader.consume(1);
                        LexerFSMState::Start
                    } else {
                        LexerFSMState::Text
                    }
                },
                LexerFSMState::Address => {
                    self.peekreader.consume(1);

                    if let Some(symbol) = self.next_symbol() {
                        if symbol == 'b' {
                            LexerFSMState::AddressBinValue
                        } else if symbol == 'o' {
                            LexerFSMState::AddressOctValue
                        } else if symbol == 'h' {
                            LexerFSMState::AddressHexValue
                        } else if symbol.is_ascii_digit() {
                            self.token = LexerToken::Address {
                                value: symbol.to_digit(10).unwrap() as u16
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
                },
                LexerFSMState::AddressBinValue => {
                    self.peekreader.consume(1);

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
                },
                LexerFSMState::AddressOctValue => {
                    self.peekreader.consume(1);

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
                },
                LexerFSMState::AddressDecValue => {
                    self.peekreader.consume(1);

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
                },
                LexerFSMState::AddressHexValue => {
                    self.peekreader.consume(1);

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
                },
                LexerFSMState::Num => {
                    self.peekreader.consume(1);

                    if let Some(symbol) = self.next_symbol() {
                        if symbol == 'b' {
                            LexerFSMState::NumBinValue
                        } else if symbol == 'o' {
                            LexerFSMState::NumOctValue
                        } else if symbol == 'h' {
                            LexerFSMState::NumHexValue
                        } else if symbol.is_ascii_digit() {
                            self.token = LexerToken::Num {
                                value: symbol.to_digit(10).unwrap() as u8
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
                },
                LexerFSMState::NumBinValue => {
                    self.peekreader.consume(1);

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
                },
                LexerFSMState::NumOctValue => {
                    self.peekreader.consume(1);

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
                },
                LexerFSMState::NumDecValue => {
                    self.peekreader.consume(1);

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
                },
                LexerFSMState::NumHexValue => {
                    self.peekreader.consume(1);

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
                },
                LexerFSMState::Text => {
                    self.text_add_char(symbol);
                    self.peekreader.consume(1);

                    if let Some(symbol) = self.next_symbol() {
                        if symbol == ':' || symbol == '(' || symbol == ')' || symbol == ',' {
                            LexerFSMState::End
                        } else if symbol.is_whitespace() {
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
