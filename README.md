# Liftoff

Liftoff is a hobby 8-bit computer architecture experiment, aiming to recreate 
a 1980s era home computer. The project strongly emphasises CPU and ISA design.

This repository contains the source code for the Liftoff virtual machine and an 
assembler program to create Liftoff executable binary files.

## Prerequisites

This project is built using the latest Rust stable version, tested with Rust 
1.96.1. If you haven't yet installed Rust, check out the 
[installation instructions](https://rust-lang.org/tools/install/).

## Quickstart

The assembler can be invoked from the project's top-level directory by running
```
cargo run --bin lftasm -- program.asm
```
This will compile `program.asm` to `program.asm.bin`.

Similarly, the virtual machine can be invoked by running
```
cargo run --bin lftvm -- -m 1 program.asm.bin
```

More information is available in the README file of each individual tool.

## Documentation

The `doc/` folder contains a partial specification for the Liftoff ISA.

Liftoff assaembly code examples are provided in the `examples/` folder.

## Licensing

This project is licensed under the 
[GNU General Public License](https://www.gnu.org/licenses/gpl-3.0.html), version 
3.0 or later. For more information, see [LICENSE.md](./LICENSE.md).
