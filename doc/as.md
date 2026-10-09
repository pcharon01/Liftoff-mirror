# Liftoff assembler (`lftas`) manual

![CC BY-SA 4.0](https://creativecommons.org/wp-content/themes/vocabulary-theme/vocabulary/svg/cc/license_badges/big/by_sa.svg)

This document is placed under the Creative Commons Attribution-ShareAlike 4.0
licence. For more information, check https://creativecommons.org/licenses/by-sa/4.0/.

## Overview

`lftas` can be invoked with a couple command-line options:

```
lftas [-d] [-o OUTPUT_FILENAME] INPUT_FILENAME
```

The command-line options are:

 * `-d`: Debug. Displays status information, and the current state and character
of the parser's internal state machine.
 * `-o OUTPUT_FILE`: Output the compilation results to `OUTPUT_FILE`. If absent,
the outputfile will be the same name as the input file, with its extension
replaced by the `.bin` extension.

 ## Syntax
 
 ### Comments
 
 `lftas` only supports C-style comments. Everything included between `/*` and
 the first `*/` is considered a comment, and gets ignored at compile time.
 Nested comments are not supported.
 
 ### Constants
 
 Constants are the 8-bit values the processor manipulates. Constants are always
 prefixed with the symbol `#`, followed by a `h` for hexadecimal constants, an
 `o` for octal constants, a `b` for binary constants, and nothing for decimal
 constants. For instance, the number 124 can be written as `#124`, `#b1111100`,
 `#o174` or `#h7C`.
 
 ### Addresses
 
 Addresses are 16-bit values which designates memory locations. They are similar
 to constants, except they are prefixed with the symbol `$` instead of `#`. For
 instance, the address 39101 can be written as `$39101`, `$b1001100010111101`,
 `$o114275`, or `$h98BD`.

## Adressing modes syntax

The Liftoff ISA defines several addressing modes (implied, immediate, absolute, 
zero-page, L-indexed absolute, L-indexed zero page, H-indexed absolute,
L-indexed indirect, H-indexed indirect, and combined). Each addressing
mode has its own syntax, identical across all instructions supporting them.

### Implied addressing

As its name suggests, implied (or implicit) addressing does not need any
additional information; its mention is for exhaustivity purposes only.

`clc`, `tah`, etc. are standalone instructions; they are example of implied
addressing.

### Immediate

Immediate addressing allows the programmer to specify an 8-bit constant for the
operation. An instruction using immediate addressing is thus immediately 
followed by a constant.

```
INSTRUCTION    #CONSTANT
```

`adc #h2A` is an example of immediate adressing.

### Absolute addressing

Absolute adressing allows the programmer to directly specify the address of the
value used for the operation. An instruction using absolute addressing is thus
immediately followed by an address.

```
INSTRUCTION    $ADDRESS
```

Take note, if the address is inferior to 256, `lftas` will automatically switch 
to *zero-page addressing*.

`sta $525` is an example of absolute addressing.

###  Zero-page addressing

Zero-page adressing is when the programmer specifies an address which fits on
the first memory page (i.e. is inferior to 256). The syntax is the same as 
*absolute addressing*.

```
/* Note ADDRESS is inferior to 256 */
INSTRUCTION    $ADDRESS
```

`lda $h7B` is an example of zero-page addressing.

### L-indexed absolute addressing and H-indexed absolute addressing

L-indexed and H-indexed absolute addressing needs the programmer to specify one
register and one base address. The syntax is the following:

```
/* L-indexed */
INSTRUCTION    L, $ADDRESS

/* H-indexed */
INSTRUCTION    H, $ADDRESS
```

Take note, if the specified register is L and the specified address is inferior
to 256, `lftas` will automatically switch to *L-indexed zero-page addressing*.

`lda L, $h0585` is an example of L-indexed absolute addressing, and 
`sta H, $h0600` is an example of H-indexed absolute addressing.

### L-indexed zero-page addressing

L-indexed zero-page addressing is similar to L-indexed absolute addressing,
except the specified address fits on the first memory page (i.e. is inferior to
256).

```
/* Note register is L, and ADDRESS inferior to 256 */
INSTRUCTION    L, $ADDRESS
```

`sta L, $hd0` is an example of L-indexed zero-page addressing.

### L-indexed indirect addressing

As an indirect addressing mode, L-indexed indirect addressing uses parentheses.
The address is a zero-page address (inferior to 256).

```
INSTRUCTION   (L, $ADDRESS)
```

`sta (L, $h66)` is an example of L-indexed indirect addressing.

### H-indexed indirect addressing

Just like L-indexed addressing mode, H-indexed addressing mode uses parentheses,
and expects a zero-page address. However, the parentheses does not include the
H register.

```
INSTRUCTION    H, ($ADDRESS)
```

`lda H, ($h15)` is an example of H-indexed indirect addressing.

### Combined addressing

In combined addressing, the H and L register are concatenated to form the
address of the operand. Its syntax uses parentheses and the two registers H and
L.

```
INSTRUCTION    (HL)
```

`lda (HL)` is an example of combined addressing.
