use super::*;

mod adc;
mod and;
mod eor;
mod ora;
mod sbc;

fn compile(code: &str, mut output: &mut Vec<u8>) -> Result<(), String> {
    let mut p = parser::Parser::new(code, &mut output, false);
    p.parse()
}

#[test]
fn test_empty() {
    let mut output: Vec<u8> = Vec::new();

    assert_eq!(compile("", &mut output), Ok(()));
    assert_eq!(output, []);
    output.clear();

    assert_eq!(compile("\n", &mut output), Ok(()));
    assert_eq!(output, []);
    output.clear();

    assert_eq!(compile("\n\n\n\n\n", &mut output), Ok(()));
    assert_eq!(output, []);
}

#[test]
fn test_comment() {
    let mut output: Vec<u8> = Vec::new();

    assert_eq!(compile("/* Test comment */\n", &mut output), Ok(()));
    assert_eq!(output, []);
    output.clear();

    assert_eq!(compile("/* */\n", &mut output), Ok(()));
    assert_eq!(output, []);
}
