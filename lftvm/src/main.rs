#![warn(clippy::all, clippy::pedantic)]
#![allow(clippy::redundant_field_names)]

use clap::{Args, Parser};
use std::time::Duration;

use cpu::CPU;
use cpu::peripheral::Peripheral;

mod peripherals;
use peripherals::address_decoder::AddressDecoder;
use peripherals::ram::RandomAccessMemories;
use peripherals::rom::ReadOnlyMemory;
use peripherals::textdisplay::TextDisplay;

#[derive(Args)]
#[group(required = true, multiple = false)]
struct FrequencyArguments {
    /// CPU frequency in MHz
    #[arg(long, short = 'm')]
    mhz: Option<u16>,

    /// CPU frequency in kHz
    #[arg(long, short = 'k')]
    khz: Option<u16>,

    /// CPU frequency in Hz
    #[arg(long, short = 'f')]
    hz: Option<u16>,
}

#[derive(Parser)]
struct CliOptions {
    #[clap(flatten)]
    freq: FrequencyArguments,

    /// Prints the state of the CPU before each instruction
    #[arg(long, short)]
    debug: bool,

    /// Flat binary file to execute
    filename: String,
}

fn main() {
    let mut period = Duration::from_micros(1);
    let cli_options = CliOptions::parse();

    if let Some(freq) = cli_options.freq.mhz {
        period = Duration::from_nanos(u64::from(1000 / freq));
    }

    if let Some(freq) = cli_options.freq.khz {
        period = Duration::from_micros(u64::from(1000 / freq));
    }

    if let Some(freq) = cli_options.freq.hz {
        period = Duration::from_millis(u64::from(1000 / freq));
    }

    let ram = RandomAccessMemories::new(2048);
    let mut rom = ReadOnlyMemory::new(32764);
    let textdisplay = TextDisplay::new(1);

    // Boot RAM for testing, while there is no proper compiler
    let mut bootram = RandomAccessMemories::new(2);
    bootram.send(0x00, 0x80, true).unwrap();
    bootram.send(0x01, 0x00, true).unwrap();

    if let Err(message) = rom.load_bytes(cli_options.filename) {
        println!("Error: {message}");
        std::process::exit(0);
    }

    let mut address_decoder = AddressDecoder::new(0);
    address_decoder.register_peripheral(Box::new(ram), 0x00);
    address_decoder.register_peripheral(Box::new(rom), 0x8000);
    address_decoder.register_peripheral(Box::new(textdisplay), 0xFFFC);
    address_decoder.register_peripheral(Box::new(bootram), 0xFFFE);

    let mut cpu = CPU::new(&mut address_decoder);
    cpu.run(period, cli_options.debug);
}
