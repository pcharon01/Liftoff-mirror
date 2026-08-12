# The Liftoff Instruction set

**⚠️ This document is obsolete and has been planned to be replaced. Its contents
may be outdated, inaccurate and incomplete. ⚠️**

The Liftoff ISA is a modified MOS6502 instruction set (opcode reordering, minor 
registers changes and renaming), and extends it with an additional addressing 
mode (the "combined" addressing mode).

The instruction set is based on the reference available at 
<https://www.masswerk.at/6502/6502_instruction_set.html>.

## Vectors

The *reset vector* is the address of the program entry point. This restart
vector is located in the memory at address 0xFFFE-0xFFFF. When started up, the
CPU will concatenate the contents of these locations and jump at the formed
address.

## Registers

### General purpose registers

The Liftoff ISA specifies three general purpose registers: `A` (Accumulator), 
`H` (Index, combined high byte) and `L` (Index, combined low byte).

### Status register

The status register `sr` contains the processor status flags: Negative (`N`), 
Zero (`Z`), Carry (`C`), Overflow (`V`).

| 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 |
| :--- | :--- | :--- | :---  | :--- | :--- | :--- | :---  |
| N | Z | C | V |

## Implemented instructions

This section will be completed as the project evolves.

| Opcode | Operation | Details |
| :--- | :--- | :--- |
| 0x01 | ADC #immediate | Fetches the next byte and adds it and the carry to the contents of the A register. |
| 0x02 | ADC *absolute* | Fetches the two next bytes, concatenates them into an address, and adds the contents of this address and the carry to the contents of the A register. |
| 0x03 | ADC *zeropage* | Fetches the next byte, and adds the contents of the address pointed by the byte and the carry to the contents of the A register. |
| 0x0A | LDA *zeropage* | Fetches the next byte, and copies the value at the address pointed by this byte in the A register. |
| 0x0B | LDA *L, zeropage* | Fetches the next byte, adds the contents of L to it, wraps to 255 and load the address pointed by the calculated value in register A. |
| 0x0C | LDA *absolute* | Fetches the two next bytes, concatenates them, and loads  the contents of the computed address in the A register. |
| 0x12 | STA *zeropage* | Fetches the next byte, and copies the contents of the A register to the address pointed by the fetched byte. |
| 0x13 | LDA *L, zeropage* | Fetches the next byte, adds the contents of L to it, wraps to 255 and stores register A to the pointed address. |
| 0x14 | STA *absolute* | Fetches the two next bytes, concatenates them, and stores the contents of the A register to the computed address. |
| 0x20 | TLA | Transfers the value of L to A |
| 0x21 | THA | Transfers the value of H to A |
| 0x22 | TAL | Transfers the value of A to L |
| 0x23 | TAH | Transfers the value of A to H |
| 0x24 | CLC | Clears the Carry flag |
| 0x25 | CLV | Cleaers the Overflow flag |
