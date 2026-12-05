# The Liftoff instruction set

The Liftoff virtual machine implements an 8-bit instruction set, drawing its 
primary inspiration from the MOS 6502. This document summarises some aspects of
the CPU internals the programmer will have to deal with, and the instructions
available to the programmer and how they access to the system memory.

## Disclaimer

This document follows along the development of the virtual machine. While the
best effort is provided to always keep it up to date with the project changes,
it may occasionally lag behind the latest updates and display inaccurate or
outdated informations.

## Licensing

![CC BY-SA 4.0](https://creativecommons.org/wp-content/themes/vocabulary-theme/vocabulary/svg/cc/license_badges/big/by_sa.svg)

This document is placed under the Creative Commons Attribution-ShareAlike 4.0
licence. For more information, check
https://creativecommons.org/licenses/by-sa/4.0/.

## Processor registers

The Liftoff CPU defines three programmer-visible registers: the Accumulator (A),
the Low index (L) and the High index (H).

### Accumulator register

The Accumulator register has direct access to the Arithmetic and Logic Unit. It
is intended to store the data arithmetic operations are carried on, and as
intermediate storage in the case of data movement in memory. Its value can also
be trandferred from and to index registers.

### Index registers

The intended use of the index registers is to build and manipulate the memory 
addresses used in select addressing modes. As they are not connected to the
Arithmetic and Logic Unit, limited operations can be carried on the values 
inside without transferring to and from the accumulator.

Among the available operations for the index registers, their value can be
incremented, decremented, stored into and loaded from the memory, transferred
between them and the accumulator, and used in comparisons.

## Addressing modes

### Implied addressing

Some instructions, such as register to register transfer for instance, don't
need the programmer to provide a source or target address in the memory or
additional parameters. These instructions fit on a single byte.

### Immediate addressing

In immediate addressing, the programmer does not specify a memory address; they
directly specify the value the operation will be carried on. For example, 
`LDA #5` will directly place the value 5 into the A register, rather than the
value at the memory address 5.

### Absolute addressing

In absolute addressing, the programmer directly specifies the memory address of
the operand. As a memory address is 16 bits, the instructions spans three bytes
in the memory: the opcode, the low address byte, then the high address byte.
**Note the order of the bytes is reversed**.

### Zero-page addressing

This addressing mode is similar to absolute addressing, but the specified
address is a single byte. While it only allows addressing the first 256 memory
places, it requires less clock cycles than absolute addressing. The instruction
fits on two bytes: the opcode, and the zero-page address.

### Zero-page, L-indexed addressing

This addressing mode also needs the programmer to specify a single byte address,
but in this addressing mode, the contents of the L register will be added to the
specified address. As the addition ignores the carry, the final operand address
is modulo 256. The instruction fits on two bytes: the opcode and the zero-page
address.

### Absolute, L-indexed and H-indexed addressing

Similar to absolute addressing, absolute L-indexed (respectively H-indexed)
addressing needs the programmer to specify a 16-bit (2-byte address). The 
operand address will be formed by adding the contents of the L (resp. H) 
register to the specified address.

### Indirect, L-indexed addressing

Indirect addressing is slower (as it requires a first memory read) and requires
more clock cycles (as it requires additional arithmetic operations).

L-indexed indirect addressing requires the programmer to specify a single-byte 
(zero-page) address. The contents of the L register is added to this zero-page
address (modulo 256) to form an intermediate zero-page address ZP. The operand
address is finally formed by concatenating the values of the memory at ZP and 
ZP+1.

We can illustrate this by an example: `LDA (L, $55)` corresponds to the LDA 
instruction with L-indexed indirect addressing. Let us assume the memory holds 
the value `h01` at addres `$59` and `hFE` at address `$60`., and the register L 
contains the value 4.

First, we add L to the specified address, here `$55` to obtain the address 
`$59`. Then, we fetch the values at addresses `$59` and `$59+1` (= `$60`), which
are respectively `h01` and `hFE`. Finally, we load into register A the contents
of the resulting address `$h01FE`.

### Indirect, H-indexed addressing

H-indexed indirect addressing is similar to L-indexed addressing, safe for the
addition which happens at a different step.

Once again, H-indexed indirect addressing only needs a zero-page address. The
contents of this address and the next (modulo 256 still) are fetched and
concatenated to form a 16-bit address. The contents of the H register is added
to the 16-bit address to form the final address of the operand.

We can also illustrate this by an example: `LDA H, ($55)` corresponds to the LDA 
instruction with L-indexed indirect addressing. Let us assume the memory holds 
the value `h23` at addres `$55` and `hFE` at address `$56`., and the register H 
contains the value 4.

First, we fetch the values in memory at `$55` and `$55+1` (= `$56`), which are
respectively `h23` and `hFE`. We then concatenate them, which makes `$h23FE`
and add the contents of the H register, which makes `$h2402`. Finally, we load
into the register A the contents of the resulting address `$h2402`.

### Combined addressing

In this addressing mode, the operand address is formed by concatenating the
values of the H and L register. The instruction also fits on a single byte.

## Instructions matrix

|      |  -0  |  -1  |  -2  |  -3  |  -4  |  -5  |  -6  |  -7  |  -8  |  -9  |  -A  |  -B  |  -C  |  -D  |  -E  |  -F  |
| :--: | :--: | :--: | :--: | :--: | :--: | :--: | :--: | :--: | :--: | :--: | :--: | :--: | :--: | :--: | :--: | :--: |
|  0-  |      | ADC IMM | ADC ABS | ADC ZP | ADC ZPL | ADC ABSL | ADC ABSH | ADC INDL | ADC INDH | ADC CMB |
|  1-  | TLA  | SBC IMM | SBC ABS | SBC ZP | SBC ZPL | SBC ABSL | SBC ABSH | SBC INDL | SBC INDH | SBC CMB |
|  2-  | THA  | AND IMM | AND ABS | AND ZP | AND ZPL | AND ABSL | AND ABSH | AND INDL | AND INDH | AND CMB |
|  3-  | TAL  | ORA IMM | ORA ABS | ORA ZP | ORA ZPL | ORA ABSL | ORA ABSH | ORA INDL | ORA INDH | ORA CMB |
|  4-  | TAH  | EOR IMM | EOR ABS | EOR ZP | EOR ZPL | EOR ABSL | EOR ABSH | EOR INDL | EOR INDH | EOR CMB |
|  5-  | CLC  |
|  6-  | CLV  |
|  7-  |
|  8-  |      |      | STA ABS | STA ZP | STA ZPL | STA ABSL | STA ABSH | STA INDL | STA INDH | STA CMB |
|  9-  |      |      | STH ABS | STH ZP | STH ZPL |      |      |      |      |      | 
|  A-  |      |      | STL ABS | STL ZP |      |      |      |      |      |      | STL ZPH
|  B-  |      | CMP IMM | CMP ABS | CMP ZP | CMP ZPL | CMP ABSL | CMP ABSH | CMP INDL | CMP INDH | CMP CMB |
|  C-  |      |      | LDA ABS | LDA ZP | LDA ZPL | LDA ABSL | LDA ABSH | LDA INDL | LDA INDH | LDA CMB |
|  D-  |      | LDH IMM | LDH ABS | LDH ZP | LDH ZPL | LDH ABSL |      |      |      | LDH CMB |
|  E-  |      | LDL IMM | LDL ABS | LDL ZP |      |      | LDL ABSH |      |      | LDL CMB | LDL ZPH |
|  F-  |
