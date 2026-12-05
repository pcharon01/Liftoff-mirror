use super::*;

#[test]
fn test_sbc_imm() {
    let mut output: Vec<u8> = Vec::new();

    assert_eq!(compile("SBC #b11010011\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_SBC | cpu::ADDR_IMM, 0xD3]);
    output.clear();

    assert_eq!(compile("SBC #47\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_SBC | cpu::ADDR_IMM, 47]);
    output.clear();

    assert_eq!(compile("SBC #o351\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_SBC | cpu::ADDR_IMM, 0o351]);
    output.clear();

    assert_eq!(compile("SBC #h51\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_SBC | cpu::ADDR_IMM, 0x51]);
    output.clear();

    // Missing final newline
    assert_ne!(compile("SBC #25", &mut output), Ok(()));

    // Unterminated value
    assert_ne!(compile("SBC #\n", &mut output), Ok(()));

    // Invalid base specifier
    assert_ne!(compile("SBC #w0\n", &mut output), Ok(()));

    // Invalid binary number
    assert_ne!(compile("SBC #b012\n", &mut output), Ok(()));

    // Invalid octal number
    assert_ne!(compile("SBC #o678\n", &mut output), Ok(()));

    // Invalid decimal number
    // BUG: Attempt to add with overflow
    // assert_ne!(compile("SBC #789A\n", &mut output), Ok(()));

    // Invalid hexadecimal number
    assert_ne!(compile("SBC #hEFG\n", &mut output), Ok(()));
}

#[test]
fn test_sbc_zp() {
    let mut output: Vec<u8> = Vec::new();

    assert_eq!(compile("SBC $25\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_SBC | cpu::ADDR_ZP, 25]);
    output.clear();

    assert_eq!(compile("SBC $b11011011\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_SBC | cpu::ADDR_ZP, 0xDB]);
    output.clear();

    assert_eq!(compile("SBC $o221\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_SBC | cpu::ADDR_ZP, 0o221]);
    output.clear();

    assert_eq!(compile("SBC $h57\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_SBC | cpu::ADDR_ZP, 0x57]);
    output.clear();

    // Unterminated address
    assert_ne!(compile("SBC $\n", &mut output), Ok(()));

    // Invalid base specifier
    assert_ne!(compile("SBC $w335\n", &mut output), Ok(()));

    // Invalid binary number
    assert_ne!(compile("SBC $b012\n", &mut output), Ok(()));

    // Invalid octal number
    assert_ne!(compile("SBC $o678\n", &mut output), Ok(()));

    // Invalid decimal number
    assert_ne!(compile("SBC $789A\n", &mut output), Ok(()));

    // Invalid hexadecimal number
    assert_ne!(compile("SBC $hEFG\n", &mut output), Ok(()));
}

#[test]
fn test_sbc_zpl() {
    let mut output: Vec<u8> = Vec::new();

    assert_eq!(compile("SBC L, $25\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_SBC | cpu::ADDR_ZPL, 25]);
    output.clear();

    assert_eq!(compile("SBC L, $b01101001\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_SBC | cpu::ADDR_ZPL, 0b0110_1001]);
    output.clear();

    assert_eq!(compile("SBC L, $o5\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_SBC | cpu::ADDR_ZPL, 0o5]);
    output.clear();

    assert_eq!(compile("SBC L, $h55\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_SBC | cpu::ADDR_ZPL, 0x55]);
    output.clear();

    // No address
    assert_ne!(compile("SBC L\n", &mut output), Ok(()));
    assert_ne!(compile("SBC L,\n", &mut output), Ok(()));
    assert_ne!(compile("SBC L, \n", &mut output), Ok(()));

    // Missing register
    assert_ne!(compile("SBC , $25", &mut output), Ok(()));

    // Unterminated address
    assert_ne!(compile("SBC L, $\n", &mut output), Ok(()));

    // Invalid base specifier
    assert_ne!(compile("SBC L, $w335\n", &mut output), Ok(()));

    // Invalid binary number
    assert_ne!(compile("SBC L, $b012\n", &mut output), Ok(()));

    // Invalid octal number
    assert_ne!(compile("SBC L, $o678\n", &mut output), Ok(()));

    // Invalid decimal number
    assert_ne!(compile("SBC L, $789A\n", &mut output), Ok(()));

    // Invalid hexadecimal number
    assert_ne!(compile("SBC L, $hEFG\n", &mut output), Ok(()));
}

#[test]
fn test_sbc_absl() {
    let mut output: Vec<u8> = Vec::new();

    assert_eq!(compile("SBC L, $256\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_SBC | cpu::ADDR_ABSL, 0x00, 0x01]);
    output.clear();

    assert_eq!(compile("SBC L, $b0000000100010001\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_SBC | cpu::ADDR_ABSL, 0x11, 0x01]);
    output.clear();

    assert_eq!(compile("SBC L, $o125314\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_SBC | cpu::ADDR_ABSL, 0xCC, 0xAA]);
    output.clear();

    assert_eq!(compile("SBC L, $h7F25\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_SBC | cpu::ADDR_ABSL, 0x25, 0x7F]);
    output.clear();

    // No address
    assert_ne!(compile("SBC L\n", &mut output), Ok(()));
    assert_ne!(compile("SBC L,\n", &mut output), Ok(()));
    assert_ne!(compile("SBC L, \n", &mut output), Ok(()));

    // Missing register
    assert_ne!(compile("SBC , $25", &mut output), Ok(()));

    // Unterminated address
    assert_ne!(compile("SBC L, $\n", &mut output), Ok(()));

    // Invalid base specifier
    assert_ne!(compile("SBC L, $w335\n", &mut output), Ok(()));

    // Invalid binary number
    assert_ne!(compile("SBC L, $b012\n", &mut output), Ok(()));

    // Invalid octal number
    assert_ne!(compile("SBC L, $o678659\n", &mut output), Ok(()));

    // Invalid decimal number
    assert_ne!(compile("SBC L, $789A51\n", &mut output), Ok(()));

    // Invalid hexadecimal number
    assert_ne!(compile("SBC L, $hEFG\n", &mut output), Ok(()));
}

#[test]
fn test_sbc_absh() {
    let mut output: Vec<u8> = Vec::new();

    assert_eq!(compile("SBC H, $256\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_SBC | cpu::ADDR_ABSH, 0x00, 0x01]);
    output.clear();

    assert_eq!(compile("SBC H, $b0000000100010001\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_SBC | cpu::ADDR_ABSH, 0x11, 0x01]);
    output.clear();

    assert_eq!(compile("SBC H, $o125314\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_SBC | cpu::ADDR_ABSH, 0xCC, 0xAA]);
    output.clear();

    assert_eq!(compile("SBC H, $h7F25\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_SBC | cpu::ADDR_ABSH, 0x25, 0x7F]);
    output.clear();

    // No address
    assert_ne!(compile("SBC H\n", &mut output), Ok(()));
    assert_ne!(compile("SBC H,\n", &mut output), Ok(()));
    assert_ne!(compile("SBC H, \n", &mut output), Ok(()));

    // Missing register
    assert_ne!(compile("SBC , $25", &mut output), Ok(()));

    // Unterminated address
    assert_ne!(compile("SBC H, $\n", &mut output), Ok(()));

    // Invalid base specifier
    assert_ne!(compile("SBC H, $w335\n", &mut output), Ok(()));

    // Invalid binary number
    assert_ne!(compile("SBC H, $b012\n", &mut output), Ok(()));

    // Invalid octal number
    assert_ne!(compile("SBC H, $o678659\n", &mut output), Ok(()));

    // Invalid decimal number
    assert_ne!(compile("SBC H, $789A51\n", &mut output), Ok(()));

    // Invalid hexadecimal number
    assert_ne!(compile("SBC H, $hEFG\n", &mut output), Ok(()));
}

#[test]
fn test_sbc_indl() {
    let mut output: Vec<u8> = Vec::new();

    assert_eq!(compile("SBC (L, $25)\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_SBC | cpu::ADDR_INDL, 25]);
    output.clear();

    assert_eq!(compile("SBC (L, $b1001)\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_SBC | cpu::ADDR_INDL, 9]);
    output.clear();

    assert_eq!(compile("SBC (L, $o55)\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_SBC | cpu::ADDR_INDL, 0o55]);
    output.clear();

    assert_eq!(compile("SBC (L, $h56)\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_SBC | cpu::ADDR_INDL, 0x56]);
    output.clear();

    // No address
    assert_ne!(compile("SBC (L\n", &mut output), Ok(()));
    assert_ne!(compile("SBC (L,\n", &mut output), Ok(()));
    assert_ne!(compile("SBC (L, \n", &mut output), Ok(()));
    assert_ne!(compile("SBC (L)\n", &mut output), Ok(()));
    assert_ne!(compile("SBC (L,)\n", &mut output), Ok(()));
    assert_ne!(compile("SBC (L, )\n", &mut output), Ok(()));

    // Missing register
    assert_ne!(compile("SBC ($25)\n", &mut output), Ok(()));
    assert_ne!(compile("SBC (,$25)\n", &mut output), Ok(()));
    assert_ne!(compile("SBC (, $25)\n", &mut output), Ok(()));

    // Unterminated address
    assert_ne!(compile("SBC (L, $\n)", &mut output), Ok(()));

    // Invalid base specifier
    assert_ne!(compile("SBC (L, $w335)\n", &mut output), Ok(()));

    // Invalid binary number
    assert_ne!(compile("SBC (L, $b012)\n", &mut output), Ok(()));

    // Invalid octal number
    assert_ne!(compile("SBC (L, $o678659)\n", &mut output), Ok(()));

    // BUG: Panics on invalid decimal literal
    // Invalid decimal number
    // assert_ne!(compile("SBC (L, $789A51)\n", &mut output), Ok(()));

    // Invalid hexadecimal number
    assert_ne!(compile("SBC (L, $hEFG)\n", &mut output), Ok(()));
}

#[test]
fn test_sbc_indh() {
    let mut output: Vec<u8> = Vec::new();

    assert_eq!(compile("SBC H, ($25)\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_SBC | cpu::ADDR_INDH, 25]);
    output.clear();

    assert_eq!(compile("SBC H, ($b1001)\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_SBC | cpu::ADDR_INDH, 9]);
    output.clear();

    assert_eq!(compile("SBC H, ($o55)\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_SBC | cpu::ADDR_INDH, 0o55]);
    output.clear();

    assert_eq!(compile("SBC H, ($h56)\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_SBC | cpu::ADDR_INDH, 0x56]);
    output.clear();

    // No address
    assert_ne!(compile("SBC H\n", &mut output), Ok(()));
    assert_ne!(compile("SBC H,\n", &mut output), Ok(()));
    assert_ne!(compile("SBC H, \n", &mut output), Ok(()));
    assert_ne!(compile("SBC H()\n", &mut output), Ok(()));
    assert_ne!(compile("SBC H,()\n", &mut output), Ok(()));
    assert_ne!(compile("SBC H, ()\n", &mut output), Ok(()));

    // Missing register
    assert_ne!(compile("SBC ($25)\n", &mut output), Ok(()));
    assert_ne!(compile("SBC ,($25)\n", &mut output), Ok(()));
    assert_ne!(compile("SBC , ($25)\n", &mut output), Ok(()));

    // Unterminated address
    assert_ne!(compile("SBC H, ($\n)", &mut output), Ok(()));

    // Invalid base specifier
    assert_ne!(compile("SBC H, ($w335)\n", &mut output), Ok(()));

    // Invalid binary number
    assert_ne!(compile("SBC H, ($b012)\n", &mut output), Ok(()));

    // Invalid octal number
    assert_ne!(compile("SBC H, ($o678659)\n", &mut output), Ok(()));

    // BUG: Panics on invalid decimal literal
    // Invalid decimal number
    // assert_ne!(compile("SBC H, ($789A51)\n", &mut output), Ok(()));

    // Invalid hexadecimal number
    assert_ne!(compile("SBC H, ($hEFG)\n", &mut output), Ok(()));
}

#[test]
fn test_sbc_cmb() {
    let mut output: Vec<u8> = Vec::new();

    assert_eq!(compile("SBC (HL)\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_SBC | cpu::ADDR_CMB]);
    output.clear();

    // Empty parentheses
    assert_ne!(compile("SBC ()\n", &mut output), Ok(()));

    // Missing one register
    assert_ne!(compile("SBC (H)\n", &mut output), Ok(()));
    assert_ne!(compile("SBC (L)\n", &mut output), Ok(()));
}
