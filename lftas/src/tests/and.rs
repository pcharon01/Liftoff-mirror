use super::*;

#[test]
fn test_and_imm() {
    let mut output: Vec<u8> = Vec::new();

    assert_eq!(compile("AND #b11010011\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_AND | cpu::ADDR_IMM, 0xD3]);
    output.clear();

    assert_eq!(compile("AND #47\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_AND | cpu::ADDR_IMM, 47]);
    output.clear();

    assert_eq!(compile("AND #o351\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_AND | cpu::ADDR_IMM, 0o351]);
    output.clear();

    assert_eq!(compile("AND #h51\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_AND | cpu::ADDR_IMM, 0x51]);
    output.clear();

    // Missing final newline
    assert_ne!(compile("AND #25", &mut output), Ok(()));

    // Unterminated value
    assert_ne!(compile("AND #\n", &mut output), Ok(()));

    // Invalid base specifier
    assert_ne!(compile("AND #w0\n", &mut output), Ok(()));

    // Invalid binary number
    assert_ne!(compile("AND #b012\n", &mut output), Ok(()));

    // Invalid octal number
    assert_ne!(compile("AND #o678\n", &mut output), Ok(()));

    // Invalid decimal number
    // BUG: Attempt to add with overflow
    // assert_ne!(compile("AND #789A\n", &mut output), Ok(()));

    // Invalid hexadecimal number
    assert_ne!(compile("AND #hEFG\n", &mut output), Ok(()));
}

#[test]
fn test_and_zp() {
    let mut output: Vec<u8> = Vec::new();

    assert_eq!(compile("AND $25\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_AND | cpu::ADDR_ZP, 25]);
    output.clear();

    assert_eq!(compile("AND $b11011011\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_AND | cpu::ADDR_ZP, 0xDB]);
    output.clear();

    assert_eq!(compile("AND $o221\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_AND | cpu::ADDR_ZP, 0o221]);
    output.clear();

    assert_eq!(compile("AND $h57\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_AND | cpu::ADDR_ZP, 0x57]);
    output.clear();

    // Unterminated address
    assert_ne!(compile("AND $\n", &mut output), Ok(()));

    // Invalid base specifier
    assert_ne!(compile("AND $w335\n", &mut output), Ok(()));

    // Invalid binary number
    assert_ne!(compile("AND $b012\n", &mut output), Ok(()));

    // Invalid octal number
    assert_ne!(compile("AND $o678\n", &mut output), Ok(()));

    // Invalid decimal number
    assert_ne!(compile("AND $789A\n", &mut output), Ok(()));

    // Invalid hexadecimal number
    assert_ne!(compile("AND $hEFG\n", &mut output), Ok(()));
}

#[test]
fn test_and_zpl() {
    let mut output: Vec<u8> = Vec::new();

    assert_eq!(compile("AND L, $25\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_AND | cpu::ADDR_ZPL, 25]);
    output.clear();

    assert_eq!(compile("AND L, $b01101001\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_AND | cpu::ADDR_ZPL, 0b0110_1001]);
    output.clear();

    assert_eq!(compile("AND L, $o5\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_AND | cpu::ADDR_ZPL, 0o5]);
    output.clear();

    assert_eq!(compile("AND L, $h55\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_AND | cpu::ADDR_ZPL, 0x55]);
    output.clear();

    // No address
    assert_ne!(compile("AND L\n", &mut output), Ok(()));
    assert_ne!(compile("AND L,\n", &mut output), Ok(()));
    assert_ne!(compile("AND L, \n", &mut output), Ok(()));

    // Missing register
    assert_ne!(compile("AND , $25", &mut output), Ok(()));

    // Unterminated address
    assert_ne!(compile("AND L, $\n", &mut output), Ok(()));

    // Invalid base specifier
    assert_ne!(compile("AND L, $w335\n", &mut output), Ok(()));

    // Invalid binary number
    assert_ne!(compile("AND L, $b012\n", &mut output), Ok(()));

    // Invalid octal number
    assert_ne!(compile("AND L, $o678\n", &mut output), Ok(()));

    // Invalid decimal number
    assert_ne!(compile("AND L, $789A\n", &mut output), Ok(()));

    // Invalid hexadecimal number
    assert_ne!(compile("AND L, $hEFG\n", &mut output), Ok(()));
}

#[test]
fn test_and_absl() {
    let mut output: Vec<u8> = Vec::new();

    assert_eq!(compile("AND L, $256\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_AND | cpu::ADDR_ABSL, 0x00, 0x01]);
    output.clear();

    assert_eq!(compile("AND L, $b0000000100010001\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_AND | cpu::ADDR_ABSL, 0x11, 0x01]);
    output.clear();

    assert_eq!(compile("AND L, $o125314\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_AND | cpu::ADDR_ABSL, 0xCC, 0xAA]);
    output.clear();

    assert_eq!(compile("AND L, $h7F25\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_AND | cpu::ADDR_ABSL, 0x25, 0x7F]);
    output.clear();

    // No address
    assert_ne!(compile("AND L\n", &mut output), Ok(()));
    assert_ne!(compile("AND L,\n", &mut output), Ok(()));
    assert_ne!(compile("AND L, \n", &mut output), Ok(()));

    // Missing register
    assert_ne!(compile("AND , $25", &mut output), Ok(()));

    // Unterminated address
    assert_ne!(compile("AND L, $\n", &mut output), Ok(()));

    // Invalid base specifier
    assert_ne!(compile("AND L, $w335\n", &mut output), Ok(()));

    // Invalid binary number
    assert_ne!(compile("AND L, $b012\n", &mut output), Ok(()));

    // Invalid octal number
    assert_ne!(compile("AND L, $o678659\n", &mut output), Ok(()));

    // Invalid decimal number
    assert_ne!(compile("AND L, $789A51\n", &mut output), Ok(()));

    // Invalid hexadecimal number
    assert_ne!(compile("AND L, $hEFG\n", &mut output), Ok(()));
}

#[test]
fn test_and_absh() {
    let mut output: Vec<u8> = Vec::new();

    assert_eq!(compile("AND H, $256\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_AND | cpu::ADDR_ABSH, 0x00, 0x01]);
    output.clear();

    assert_eq!(compile("AND H, $b0000000100010001\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_AND | cpu::ADDR_ABSH, 0x11, 0x01]);
    output.clear();

    assert_eq!(compile("AND H, $o125314\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_AND | cpu::ADDR_ABSH, 0xCC, 0xAA]);
    output.clear();

    assert_eq!(compile("AND H, $h7F25\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_AND | cpu::ADDR_ABSH, 0x25, 0x7F]);
    output.clear();

    // No address
    assert_ne!(compile("AND H\n", &mut output), Ok(()));
    assert_ne!(compile("AND H,\n", &mut output), Ok(()));
    assert_ne!(compile("AND H, \n", &mut output), Ok(()));

    // Missing register
    assert_ne!(compile("AND , $25", &mut output), Ok(()));

    // Unterminated address
    assert_ne!(compile("AND H, $\n", &mut output), Ok(()));

    // Invalid base specifier
    assert_ne!(compile("AND H, $w335\n", &mut output), Ok(()));

    // Invalid binary number
    assert_ne!(compile("AND H, $b012\n", &mut output), Ok(()));

    // Invalid octal number
    assert_ne!(compile("AND H, $o678659\n", &mut output), Ok(()));

    // Invalid decimal number
    assert_ne!(compile("AND H, $789A51\n", &mut output), Ok(()));

    // Invalid hexadecimal number
    assert_ne!(compile("AND H, $hEFG\n", &mut output), Ok(()));
}

#[test]
fn test_and_indl() {
    let mut output: Vec<u8> = Vec::new();

    assert_eq!(compile("AND (L, $25)\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_AND | cpu::ADDR_INDL, 25]);
    output.clear();

    assert_eq!(compile("AND (L, $b1001)\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_AND | cpu::ADDR_INDL, 9]);
    output.clear();

    assert_eq!(compile("AND (L, $o55)\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_AND | cpu::ADDR_INDL, 0o55]);
    output.clear();

    assert_eq!(compile("AND (L, $h56)\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_AND | cpu::ADDR_INDL, 0x56]);
    output.clear();

    // No address
    assert_ne!(compile("AND (L\n", &mut output), Ok(()));
    assert_ne!(compile("AND (L,\n", &mut output), Ok(()));
    assert_ne!(compile("AND (L, \n", &mut output), Ok(()));
    assert_ne!(compile("AND (L)\n", &mut output), Ok(()));
    assert_ne!(compile("AND (L,)\n", &mut output), Ok(()));
    assert_ne!(compile("AND (L, )\n", &mut output), Ok(()));

    // Missing register
    assert_ne!(compile("AND ($25)\n", &mut output), Ok(()));
    assert_ne!(compile("AND (,$25)\n", &mut output), Ok(()));
    assert_ne!(compile("AND (, $25)\n", &mut output), Ok(()));

    // Unterminated address
    assert_ne!(compile("AND (L, $\n)", &mut output), Ok(()));

    // Invalid base specifier
    assert_ne!(compile("AND (L, $w335)\n", &mut output), Ok(()));

    // Invalid binary number
    assert_ne!(compile("AND (L, $b012)\n", &mut output), Ok(()));

    // Invalid octal number
    assert_ne!(compile("AND (L, $o678659)\n", &mut output), Ok(()));

    // BUG: Panics on invalid decimal literal
    // Invalid decimal number
    // assert_ne!(compile("AND (L, $789A51)\n", &mut output), Ok(()));

    // Invalid hexadecimal number
    assert_ne!(compile("AND (L, $hEFG)\n", &mut output), Ok(()));
}

#[test]
fn test_and_indh() {
    let mut output: Vec<u8> = Vec::new();

    assert_eq!(compile("AND H, ($25)\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_AND | cpu::ADDR_INDH, 25]);
    output.clear();

    assert_eq!(compile("AND H, ($b1001)\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_AND | cpu::ADDR_INDH, 9]);
    output.clear();

    assert_eq!(compile("AND H, ($o55)\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_AND | cpu::ADDR_INDH, 0o55]);
    output.clear();

    assert_eq!(compile("AND H, ($h56)\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_AND | cpu::ADDR_INDH, 0x56]);
    output.clear();

    // No address
    assert_ne!(compile("AND H\n", &mut output), Ok(()));
    assert_ne!(compile("AND H,\n", &mut output), Ok(()));
    assert_ne!(compile("AND H, \n", &mut output), Ok(()));
    assert_ne!(compile("AND H()\n", &mut output), Ok(()));
    assert_ne!(compile("AND H,()\n", &mut output), Ok(()));
    assert_ne!(compile("AND H, ()\n", &mut output), Ok(()));

    // Missing register
    assert_ne!(compile("AND ($25)\n", &mut output), Ok(()));
    assert_ne!(compile("AND ,($25)\n", &mut output), Ok(()));
    assert_ne!(compile("AND , ($25)\n", &mut output), Ok(()));

    // Unterminated address
    assert_ne!(compile("AND H, ($\n)", &mut output), Ok(()));

    // Invalid base specifier
    assert_ne!(compile("AND H, ($w335)\n", &mut output), Ok(()));

    // Invalid binary number
    assert_ne!(compile("AND H, ($b012)\n", &mut output), Ok(()));

    // Invalid octal number
    assert_ne!(compile("AND H, ($o678659)\n", &mut output), Ok(()));

    // BUG: Panics on invalid decimal literal
    // Invalid decimal number
    // assert_ne!(compile("AND H, ($789A51)\n", &mut output), Ok(()));

    // Invalid hexadecimal number
    assert_ne!(compile("AND H, ($hEFG)\n", &mut output), Ok(()));
}

#[test]
fn test_and_cmb() {
    let mut output: Vec<u8> = Vec::new();

    assert_eq!(compile("AND (HL)\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_AND | cpu::ADDR_CMB]);
    output.clear();

    // Empty parentheses
    assert_ne!(compile("AND ()\n", &mut output), Ok(()));

    // Missing one register
    assert_ne!(compile("AND (H)\n", &mut output), Ok(()));
    assert_ne!(compile("AND (L)\n", &mut output), Ok(()));
}
