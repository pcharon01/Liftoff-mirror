# Liftoff VM

`lftvm` is a virtual machine built around a CPU implementing the Liftoff ISA.
It provides 32kB RAM and 32kB ROM.

## Usage

The virtual machine executes Liftoff flat binary files at the specified clock
frequency. The clock frequency can be specified in hertz, kilohertz or megahertz
with the `-f`, `-k` or `-m` (or `--hz`, `--khz` or `--mhz`) flags.

```
cargo run -- -f 1 program.bin    # Run at 1Hz
cargo run -- -k 1 program.bin    # Run at 1kHz
cargo run -- -m 1 program.bin    # Run at 1MHz
```

## License

This project is licensed under the 
[GNU General Public License](https://www.gnu.org/licenses/gpl-3.0.html), version 
3.0 or later. For more information, see [LICENSE.md](./LICENSE.md).
