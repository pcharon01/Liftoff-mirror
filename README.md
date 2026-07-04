# Liftoff

The Liftoff ISA is a 8 bits hobby ISA. It draws its primary inspiration from the MOS6502 ISA, as documented [here](https://www.masswerk.at/6502/6502_instruction_set.html), with some modifications.

This repository hosts a virtual machine implementing the Liftoff ISA, as well as a reference assembler program.

## Prerequisites

This project is coded in Rust and relies on Cargo for dependencies management. If you haven't yet installed Rust, check out the [installation instructions](https://rust-lang.org/tools/install/).

## Quick start

To compile a Liftoff assembly program, just execute `cargo run --bin lftas -- <FILE NAME>`. To execute a compiled binary, execute `cargo run --bin lftvm -- -m 1 <FILE NAME>.bin`.

More information about the assembler and the virtual machine are available in the `lftas` and `lftvm` directories. A partial ISA specification can be found in the `lftisa` directory.

## Licensing

This project is licensed under the [GNU General Public License](https://www.gnu.org/licenses/gpl-3.0.html), version 3.0 or later. For more inforation, see [LICENSE.md](./LICENSE.md).
