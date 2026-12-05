use super::*;

#[test]
fn test_ora_imm() {
    let mut output: Vec<u8> = Vec::new();

    assert_eq!(compile("ORA #b11010011\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_ORA | cpu::ADDR_IMM, 0xD3]);
    output.clear();

    assert_eq!(compile("ORA #47\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_ORA | cpu::ADDR_IMM, 47]);
    output.clear();

    assert_eq!(compile("ORA #o351\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_ORA | cpu::ADDR_IMM, 0o351]);
    output.clear();

    assert_eq!(compile("ORA #h51\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_ORA | cpu::ADDR_IMM, 0x51]);
    output.clear();

    // Missing final newline
    assert_ne!(compile("ORA #25", &mut output), Ok(()));

    // Unterminated value
    assert_ne!(compile("ORA #\n", &mut output), Ok(()));

    // Invalid base specifier
    assert_ne!(compile("ORA #w0\n", &mut output), Ok(()));

    // Invalid binary number
    assert_ne!(compile("ORA #b012\n", &mut output), Ok(()));

    // Invalid octal number
    assert_ne!(compile("ORA #o678\n", &mut output), Ok(()));

    // Invalid decimal number
    // BUG: Attempt to add with overflow
    // assert_ne!(compile("ORA #789A\n", &mut output), Ok(()));

    // Invalid hexadecimal number
    assert_ne!(compile("ORA #hEFG\n", &mut output), Ok(()));
}

#[test]
fn test_ora_zp() {
    let mut output: Vec<u8> = Vec::new();

    assert_eq!(compile("ORA $25\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_ORA | cpu::ADDR_ZP, 25]);
    output.clear();

    assert_eq!(compile("ORA $b11011011\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_ORA | cpu::ADDR_ZP, 0xDB]);
    output.clear();

    assert_eq!(compile("ORA $o221\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_ORA | cpu::ADDR_ZP, 0o221]);
    output.clear();

    assert_eq!(compile("ORA $h57\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_ORA | cpu::ADDR_ZP, 0x57]);
    output.clear();

    // Unterminated address
    assert_ne!(compile("ORA $\n", &mut output), Ok(()));

    // Invalid base specifier
    assert_ne!(compile("ORA $w335\n", &mut output), Ok(()));

    // Invalid binary number
    assert_ne!(compile("ORA $b012\n", &mut output), Ok(()));

    // Invalid octal number
    assert_ne!(compile("ORA $o678\n", &mut output), Ok(()));

    // Invalid decimal number
    assert_ne!(compile("ORA $789A\n", &mut output), Ok(()));

    // Invalid hexadecimal number
    assert_ne!(compile("ORA $hEFG\n", &mut output), Ok(()));
}

#[test]
fn test_ora_zpl() {
    let mut output: Vec<u8> = Vec::new();

    assert_eq!(compile("ORA L, $25\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_ORA | cpu::ADDR_ZPL, 25]);
    output.clear();

    assert_eq!(compile("ORA L, $b01101001\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_ORA | cpu::ADDR_ZPL, 0b0110_1001]);
    output.clear();

    assert_eq!(compile("ORA L, $o5\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_ORA | cpu::ADDR_ZPL, 0o5]);
    output.clear();

    assert_eq!(compile("ORA L, $h55\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_ORA | cpu::ADDR_ZPL, 0x55]);
    output.clear();

    // No address
    assert_ne!(compile("ORA L\n", &mut output), Ok(()));
    assert_ne!(compile("ORA L,\n", &mut output), Ok(()));
    assert_ne!(compile("ORA L, \n", &mut output), Ok(()));

    // Missing register
    assert_ne!(compile("ORA , $25", &mut output), Ok(()));

    // Unterminated address
    assert_ne!(compile("ORA L, $\n", &mut output), Ok(()));

    // Invalid base specifier
    assert_ne!(compile("ORA L, $w335\n", &mut output), Ok(()));

    // Invalid binary number
    assert_ne!(compile("ORA L, $b012\n", &mut output), Ok(()));

    // Invalid octal number
    assert_ne!(compile("ORA L, $o678\n", &mut output), Ok(()));

    // Invalid decimal number
    assert_ne!(compile("ORA L, $789A\n", &mut output), Ok(()));

    // Invalid hexadecimal number
    assert_ne!(compile("ORA L, $hEFG\n", &mut output), Ok(()));
}

#[test]
fn test_ora_absl() {
    let mut output: Vec<u8> = Vec::new();

    assert_eq!(compile("ORA L, $256\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_ORA | cpu::ADDR_ABSL, 0x00, 0x01]);
    output.clear();

    assert_eq!(compile("ORA L, $b0000000100010001\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_ORA | cpu::ADDR_ABSL, 0x11, 0x01]);
    output.clear();

    assert_eq!(compile("ORA L, $o125314\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_ORA | cpu::ADDR_ABSL, 0xCC, 0xAA]);
    output.clear();

    assert_eq!(compile("ORA L, $h7F25\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_ORA | cpu::ADDR_ABSL, 0x25, 0x7F]);
    output.clear();

    // No address
    assert_ne!(compile("ORA L\n", &mut output), Ok(()));
    assert_ne!(compile("ORA L,\n", &mut output), Ok(()));
    assert_ne!(compile("ORA L, \n", &mut output), Ok(()));

    // Missing register
    assert_ne!(compile("ORA , $25", &mut output), Ok(()));

    // Unterminated address
    assert_ne!(compile("ORA L, $\n", &mut output), Ok(()));

    // Invalid base specifier
    assert_ne!(compile("ORA L, $w335\n", &mut output), Ok(()));

    // Invalid binary number
    assert_ne!(compile("ORA L, $b012\n", &mut output), Ok(()));

    // Invalid octal number
    assert_ne!(compile("ORA L, $o678659\n", &mut output), Ok(()));

    // Invalid decimal number
    assert_ne!(compile("ORA L, $789A51\n", &mut output), Ok(()));

    // Invalid hexadecimal number
    assert_ne!(compile("ORA L, $hEFG\n", &mut output), Ok(()));
}

#[test]
fn test_ora_absh() {
    let mut output: Vec<u8> = Vec::new();

    assert_eq!(compile("ORA H, $256\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_ORA | cpu::ADDR_ABSH, 0x00, 0x01]);
    output.clear();

    assert_eq!(compile("ORA H, $b0000000100010001\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_ORA | cpu::ADDR_ABSH, 0x11, 0x01]);
    output.clear();

    assert_eq!(compile("ORA H, $o125314\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_ORA | cpu::ADDR_ABSH, 0xCC, 0xAA]);
    output.clear();

    assert_eq!(compile("ORA H, $h7F25\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_ORA | cpu::ADDR_ABSH, 0x25, 0x7F]);
    output.clear();

    // No address
    assert_ne!(compile("ORA H\n", &mut output), Ok(()));
    assert_ne!(compile("ORA H,\n", &mut output), Ok(()));
    assert_ne!(compile("ORA H, \n", &mut output), Ok(()));

    // Missing register
    assert_ne!(compile("ORA , $25", &mut output), Ok(()));

    // Unterminated address
    assert_ne!(compile("ORA H, $\n", &mut output), Ok(()));

    // Invalid base specifier
    assert_ne!(compile("ORA H, $w335\n", &mut output), Ok(()));

    // Invalid binary number
    assert_ne!(compile("ORA H, $b012\n", &mut output), Ok(()));

    // Invalid octal number
    assert_ne!(compile("ORA H, $o678659\n", &mut output), Ok(()));

    // Invalid decimal number
    assert_ne!(compile("ORA H, $789A51\n", &mut output), Ok(()));

    // Invalid hexadecimal number
    assert_ne!(compile("ORA H, $hEFG\n", &mut output), Ok(()));
}

#[test]
fn test_ora_indl() {
    let mut output: Vec<u8> = Vec::new();

    assert_eq!(compile("ORA (L, $25)\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_ORA | cpu::ADDR_INDL, 25]);
    output.clear();

    assert_eq!(compile("ORA (L, $b1001)\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_ORA | cpu::ADDR_INDL, 9]);
    output.clear();

    assert_eq!(compile("ORA (L, $o55)\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_ORA | cpu::ADDR_INDL, 0o55]);
    output.clear();

    assert_eq!(compile("ORA (L, $h56)\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_ORA | cpu::ADDR_INDL, 0x56]);
    output.clear();

    // No address
    assert_ne!(compile("ORA (L\n", &mut output), Ok(()));
    assert_ne!(compile("ORA (L,\n", &mut output), Ok(()));
    assert_ne!(compile("ORA (L, \n", &mut output), Ok(()));
    assert_ne!(compile("ORA (L)\n", &mut output), Ok(()));
    assert_ne!(compile("ORA (L,)\n", &mut output), Ok(()));
    assert_ne!(compile("ORA (L, )\n", &mut output), Ok(()));

    // Missing register
    assert_ne!(compile("ORA ($25)\n", &mut output), Ok(()));
    assert_ne!(compile("ORA (,$25)\n", &mut output), Ok(()));
    assert_ne!(compile("ORA (, $25)\n", &mut output), Ok(()));

    // Unterminated address
    assert_ne!(compile("ORA (L, $\n)", &mut output), Ok(()));

    // Invalid base specifier
    assert_ne!(compile("ORA (L, $w335)\n", &mut output), Ok(()));

    // Invalid binary number
    assert_ne!(compile("ORA (L, $b012)\n", &mut output), Ok(()));

    // Invalid octal number
    assert_ne!(compile("ORA (L, $o678659)\n", &mut output), Ok(()));

    // BUG: Panics on invalid decimal literal
    // Invalid decimal number
    // assert_ne!(compile("ORA (L, $789A51)\n", &mut output), Ok(()));

    // Invalid hexadecimal number
    assert_ne!(compile("ORA (L, $hEFG)\n", &mut output), Ok(()));
}

#[test]
fn test_ora_indh() {
    let mut output: Vec<u8> = Vec::new();

    assert_eq!(compile("ORA H, ($25)\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_ORA | cpu::ADDR_INDH, 25]);
    output.clear();

    assert_eq!(compile("ORA H, ($b1001)\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_ORA | cpu::ADDR_INDH, 9]);
    output.clear();

    assert_eq!(compile("ORA H, ($o55)\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_ORA | cpu::ADDR_INDH, 0o55]);
    output.clear();

    assert_eq!(compile("ORA H, ($h56)\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_ORA | cpu::ADDR_INDH, 0x56]);
    output.clear();

    // No address
    assert_ne!(compile("ORA H\n", &mut output), Ok(()));
    assert_ne!(compile("ORA H,\n", &mut output), Ok(()));
    assert_ne!(compile("ORA H, \n", &mut output), Ok(()));
    assert_ne!(compile("ORA H()\n", &mut output), Ok(()));
    assert_ne!(compile("ORA H,()\n", &mut output), Ok(()));
    assert_ne!(compile("ORA H, ()\n", &mut output), Ok(()));

    // Missing register
    assert_ne!(compile("ORA ($25)\n", &mut output), Ok(()));
    assert_ne!(compile("ORA ,($25)\n", &mut output), Ok(()));
    assert_ne!(compile("ORA , ($25)\n", &mut output), Ok(()));

    // Unterminated address
    assert_ne!(compile("ORA H, ($\n)", &mut output), Ok(()));

    // Invalid base specifier
    assert_ne!(compile("ORA H, ($w335)\n", &mut output), Ok(()));

    // Invalid binary number
    assert_ne!(compile("ORA H, ($b012)\n", &mut output), Ok(()));

    // Invalid octal number
    assert_ne!(compile("ORA H, ($o678659)\n", &mut output), Ok(()));

    // BUG: Panics on invalid decimal literal
    // Invalid decimal number
    // assert_ne!(compile("ORA H, ($789A51)\n", &mut output), Ok(()));

    // Invalid hexadecimal number
    assert_ne!(compile("ORA H, ($hEFG)\n", &mut output), Ok(()));
}

#[test]
fn test_ora_cmb() {
    let mut output: Vec<u8> = Vec::new();

    assert_eq!(compile("ORA (HL)\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_ORA | cpu::ADDR_CMB]);
    output.clear();

    // Empty parentheses
    assert_ne!(compile("ORA ()\n", &mut output), Ok(()));

    // Missing one register
    assert_ne!(compile("ORA (H)\n", &mut output), Ok(()));
    assert_ne!(compile("ORA (L)\n", &mut output), Ok(()));
}
