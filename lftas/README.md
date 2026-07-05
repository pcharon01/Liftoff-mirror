# Liftoff assembler

`lftas` compiles Liftoff assembly to Liftoff flat binaries.

## Usage

The assembler can be invoked by running
```
cargo run -- program.asm
```
This will compile `program.asm` to `program.asm.bin`.

By default, the compiled output file has the same name as the input file,
augmented with the `.bin` extension. This can be changed using the `-o` flag,
e.g.
```
cargo run -- program.asm -o executable.bin
```
will compile `program.asm` to `executable.bin`.

## License

This project is licensed under the 
[GNU General Public License](https://www.gnu.org/licenses/gpl-3.0.html), version 
3.0 or later. For more information, see [LICENSE.md](./LICENSE.md).
