use super::*;

#[test]
fn test_adc_imm() {
    let mut output: Vec<u8> = Vec::new();

    assert_eq!(compile("ADC #b11010011\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_ADC | cpu::ADDR_IMM, 0xD3]);
    output.clear();

    assert_eq!(compile("ADC #47\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_ADC | cpu::ADDR_IMM, 47]);
    output.clear();

    assert_eq!(compile("ADC #o351\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_ADC | cpu::ADDR_IMM, 0o351]);
    output.clear();

    assert_eq!(compile("ADC #h51\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_ADC | cpu::ADDR_IMM, 0x51]);
    output.clear();

    // Missing final newline
    assert_ne!(compile("ADC #25", &mut output), Ok(()));

    // Unterminated value
    assert_ne!(compile("ADC #\n", &mut output), Ok(()));

    // Invalid base specifier
    assert_ne!(compile("ADC #w0\n", &mut output), Ok(()));

    // Invalid binary number
    assert_ne!(compile("ADC #b012\n", &mut output), Ok(()));

    // Invalid octal number
    assert_ne!(compile("ADC #o678\n", &mut output), Ok(()));

    // Invalid decimal number
    // BUG: Attempt to add with overflow
    // assert_ne!(compile("ADC #789A\n", &mut output), Ok(()));

    // Invalid hexadecimal number
    assert_ne!(compile("ADC #hEFG\n", &mut output), Ok(()));
}

#[test]
fn test_adc_zp() {
    let mut output: Vec<u8> = Vec::new();

    assert_eq!(compile("ADC $25\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_ADC | cpu::ADDR_ZP, 25]);
    output.clear();

    assert_eq!(compile("ADC $b11011011\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_ADC | cpu::ADDR_ZP, 0xDB]);
    output.clear();

    assert_eq!(compile("ADC $o221\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_ADC | cpu::ADDR_ZP, 0o221]);
    output.clear();

    assert_eq!(compile("ADC $h57\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_ADC | cpu::ADDR_ZP, 0x57]);
    output.clear();

    // Unterminated address
    assert_ne!(compile("ADC $\n", &mut output), Ok(()));

    // Invalid base specifier
    assert_ne!(compile("ADC $w335\n", &mut output), Ok(()));

    // Invalid binary number
    assert_ne!(compile("ADC $b012\n", &mut output), Ok(()));

    // Invalid octal number
    assert_ne!(compile("ADC $o678\n", &mut output), Ok(()));

    // Invalid decimal number
    assert_ne!(compile("ADC $789A\n", &mut output), Ok(()));

    // Invalid hexadecimal number
    assert_ne!(compile("ADC $hEFG\n", &mut output), Ok(()));
}

#[test]
fn test_adc_zpl() {
    let mut output: Vec<u8> = Vec::new();

    assert_eq!(compile("ADC L, $25\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_ADC | cpu::ADDR_ZPL, 25]);
    output.clear();

    assert_eq!(compile("ADC L, $b01101001\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_ADC | cpu::ADDR_ZPL, 0b0110_1001]);
    output.clear();

    assert_eq!(compile("ADC L, $o5\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_ADC | cpu::ADDR_ZPL, 0o5]);
    output.clear();

    assert_eq!(compile("ADC L, $h55\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_ADC | cpu::ADDR_ZPL, 0x55]);
    output.clear();

    // No address
    assert_ne!(compile("ADC L\n", &mut output), Ok(()));
    assert_ne!(compile("ADC L,\n", &mut output), Ok(()));
    assert_ne!(compile("ADC L, \n", &mut output), Ok(()));

    // Missing register
    assert_ne!(compile("ADC , $25", &mut output), Ok(()));

    // Unterminated address
    assert_ne!(compile("ADC L, $\n", &mut output), Ok(()));

    // Invalid base specifier
    assert_ne!(compile("ADC L, $w335\n", &mut output), Ok(()));

    // Invalid binary number
    assert_ne!(compile("ADC L, $b012\n", &mut output), Ok(()));

    // Invalid octal number
    assert_ne!(compile("ADC L, $o678\n", &mut output), Ok(()));

    // Invalid decimal number
    assert_ne!(compile("ADC L, $789A\n", &mut output), Ok(()));

    // Invalid hexadecimal number
    assert_ne!(compile("ADC L, $hEFG\n", &mut output), Ok(()));
}

#[test]
fn test_adc_absl() {
    let mut output: Vec<u8> = Vec::new();

    assert_eq!(compile("ADC L, $256\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_ADC | cpu::ADDR_ABSL, 0x00, 0x01]);
    output.clear();

    assert_eq!(compile("ADC L, $b0000000100010001\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_ADC | cpu::ADDR_ABSL, 0x11, 0x01]);
    output.clear();

    assert_eq!(compile("ADC L, $o125314\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_ADC | cpu::ADDR_ABSL, 0xCC, 0xAA]);
    output.clear();

    assert_eq!(compile("ADC L, $h7F25\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_ADC | cpu::ADDR_ABSL, 0x25, 0x7F]);
    output.clear();

    // No address
    assert_ne!(compile("ADC L\n", &mut output), Ok(()));
    assert_ne!(compile("ADC L,\n", &mut output), Ok(()));
    assert_ne!(compile("ADC L, \n", &mut output), Ok(()));

    // Missing register
    assert_ne!(compile("ADC , $25", &mut output), Ok(()));

    // Unterminated address
    assert_ne!(compile("ADC L, $\n", &mut output), Ok(()));

    // Invalid base specifier
    assert_ne!(compile("ADC L, $w335\n", &mut output), Ok(()));

    // Invalid binary number
    assert_ne!(compile("ADC L, $b012\n", &mut output), Ok(()));

    // Invalid octal number
    assert_ne!(compile("ADC L, $o678659\n", &mut output), Ok(()));

    // Invalid decimal number
    assert_ne!(compile("ADC L, $789A51\n", &mut output), Ok(()));

    // Invalid hexadecimal number
    assert_ne!(compile("ADC L, $hEFG\n", &mut output), Ok(()));
}

#[test]
fn test_adc_absh() {
    let mut output: Vec<u8> = Vec::new();

    assert_eq!(compile("ADC H, $256\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_ADC | cpu::ADDR_ABSH, 0x00, 0x01]);
    output.clear();

    assert_eq!(compile("ADC H, $b0000000100010001\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_ADC | cpu::ADDR_ABSH, 0x11, 0x01]);
    output.clear();

    assert_eq!(compile("ADC H, $o125314\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_ADC | cpu::ADDR_ABSH, 0xCC, 0xAA]);
    output.clear();

    assert_eq!(compile("ADC H, $h7F25\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_ADC | cpu::ADDR_ABSH, 0x25, 0x7F]);
    output.clear();

    // No address
    assert_ne!(compile("ADC H\n", &mut output), Ok(()));
    assert_ne!(compile("ADC H,\n", &mut output), Ok(()));
    assert_ne!(compile("ADC H, \n", &mut output), Ok(()));

    // Missing register
    assert_ne!(compile("ADC , $25", &mut output), Ok(()));

    // Unterminated address
    assert_ne!(compile("ADC H, $\n", &mut output), Ok(()));

    // Invalid base specifier
    assert_ne!(compile("ADC H, $w335\n", &mut output), Ok(()));

    // Invalid binary number
    assert_ne!(compile("ADC H, $b012\n", &mut output), Ok(()));

    // Invalid octal number
    assert_ne!(compile("ADC H, $o678659\n", &mut output), Ok(()));

    // Invalid decimal number
    assert_ne!(compile("ADC H, $789A51\n", &mut output), Ok(()));

    // Invalid hexadecimal number
    assert_ne!(compile("ADC H, $hEFG\n", &mut output), Ok(()));
}

#[test]
fn test_adc_indl() {
    let mut output: Vec<u8> = Vec::new();

    assert_eq!(compile("ADC (L, $25)\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_ADC | cpu::ADDR_INDL, 25]);
    output.clear();

    assert_eq!(compile("ADC (L, $b1001)\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_ADC | cpu::ADDR_INDL, 9]);
    output.clear();

    assert_eq!(compile("ADC (L, $o55)\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_ADC | cpu::ADDR_INDL, 0o55]);
    output.clear();

    assert_eq!(compile("ADC (L, $h56)\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_ADC | cpu::ADDR_INDL, 0x56]);
    output.clear();

    // No address
    assert_ne!(compile("ADC (L\n", &mut output), Ok(()));
    assert_ne!(compile("ADC (L,\n", &mut output), Ok(()));
    assert_ne!(compile("ADC (L, \n", &mut output), Ok(()));
    assert_ne!(compile("ADC (L)\n", &mut output), Ok(()));
    assert_ne!(compile("ADC (L,)\n", &mut output), Ok(()));
    assert_ne!(compile("ADC (L, )\n", &mut output), Ok(()));

    // Missing register
    assert_ne!(compile("ADC ($25)\n", &mut output), Ok(()));
    assert_ne!(compile("ADC (,$25)\n", &mut output), Ok(()));
    assert_ne!(compile("ADC (, $25)\n", &mut output), Ok(()));

    // Unterminated address
    assert_ne!(compile("ADC (L, $\n)", &mut output), Ok(()));

    // Invalid base specifier
    assert_ne!(compile("ADC (L, $w335)\n", &mut output), Ok(()));

    // Invalid binary number
    assert_ne!(compile("ADC (L, $b012)\n", &mut output), Ok(()));

    // Invalid octal number
    assert_ne!(compile("ADC (L, $o678659)\n", &mut output), Ok(()));

    // BUG: Panics on invalid decimal literal
    // Invalid decimal number
    // assert_ne!(compile("ADC (L, $789A51)\n", &mut output), Ok(()));

    // Invalid hexadecimal number
    assert_ne!(compile("ADC (L, $hEFG)\n", &mut output), Ok(()));
}

#[test]
fn test_adc_indh() {
    let mut output: Vec<u8> = Vec::new();

    assert_eq!(compile("ADC H, ($25)\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_ADC | cpu::ADDR_INDH, 25]);
    output.clear();

    assert_eq!(compile("ADC H, ($b1001)\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_ADC | cpu::ADDR_INDH, 9]);
    output.clear();

    assert_eq!(compile("ADC H, ($o55)\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_ADC | cpu::ADDR_INDH, 0o55]);
    output.clear();

    assert_eq!(compile("ADC H, ($h56)\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_ADC | cpu::ADDR_INDH, 0x56]);
    output.clear();

    // No address
    assert_ne!(compile("ADC H\n", &mut output), Ok(()));
    assert_ne!(compile("ADC H,\n", &mut output), Ok(()));
    assert_ne!(compile("ADC H, \n", &mut output), Ok(()));
    assert_ne!(compile("ADC H()\n", &mut output), Ok(()));
    assert_ne!(compile("ADC H,()\n", &mut output), Ok(()));
    assert_ne!(compile("ADC H, ()\n", &mut output), Ok(()));

    // Missing register
    assert_ne!(compile("ADC ($25)\n", &mut output), Ok(()));
    assert_ne!(compile("ADC ,($25)\n", &mut output), Ok(()));
    assert_ne!(compile("ADC , ($25)\n", &mut output), Ok(()));

    // Unterminated address
    assert_ne!(compile("ADC H, ($\n)", &mut output), Ok(()));

    // Invalid base specifier
    assert_ne!(compile("ADC H, ($w335)\n", &mut output), Ok(()));

    // Invalid binary number
    assert_ne!(compile("ADC H, ($b012)\n", &mut output), Ok(()));

    // Invalid octal number
    assert_ne!(compile("ADC H, ($o678659)\n", &mut output), Ok(()));

    // BUG: Panics on invalid decimal literal
    // Invalid decimal number
    // assert_ne!(compile("ADC H, ($789A51)\n", &mut output), Ok(()));

    // Invalid hexadecimal number
    assert_ne!(compile("ADC H, ($hEFG)\n", &mut output), Ok(()));
}

#[test]
fn test_adc_cmb() {
    let mut output: Vec<u8> = Vec::new();

    assert_eq!(compile("ADC (HL)\n", &mut output), Ok(()));
    assert_eq!(output, [cpu::OP_ADC | cpu::ADDR_CMB]);
    output.clear();

    // Empty parentheses
    assert_ne!(compile("ADC ()\n", &mut output), Ok(()));

    // Missing one register
    assert_ne!(compile("ADC (H)\n", &mut output), Ok(()));
    assert_ne!(compile("ADC (L)\n", &mut output), Ok(()));
}
