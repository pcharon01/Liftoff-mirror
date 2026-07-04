mod address_decoder;
mod cpu;
mod peripherals;

use clap::{Args, Parser};
use std::time::Duration;

use crate::{cpu::CPU, peripherals::{Peripheral, ram::RandomAccessMemories, rom::ReadOnlyMemory}};

#[derive(Args)]
#[group(required = true, multiple = false)]
struct FrequencyArguments {
    #[arg(long, short = 'm')]
    mhz: Option<u16>,

    #[arg(long, short = 'k')]
    khz: Option<u16>,

    #[arg(long, short = 'f')]
    hz: Option<u16>
}

#[derive(Parser)]
struct CliOptions {
    #[clap(flatten)]
    freq: FrequencyArguments,

    filename: String
}

fn main() {
    let mut period = Duration::from_micros(1);
    let cli_options = CliOptions::parse();

    if let Some(freq) = cli_options.freq.mhz {
        period = Duration::from_nanos((1000/freq) as u64);
    }

    if let Some(freq) = cli_options.freq.khz {
        period = Duration::from_micros((1000 / freq) as u64);
    }

    if let Some(freq) = cli_options.freq.hz {
        period = Duration::from_millis((1000 / freq) as u64);
    }

    let ram = RandomAccessMemories::new(2048);
    let mut rom = ReadOnlyMemory::new(32766);

    // Boot RAM for testing, while there is no proper compiler
    let mut bootram = RandomAccessMemories::new(2);
    bootram.send(0x00, 0x80, true).unwrap();
    bootram.send(0x01, 0x00, true).unwrap();

    if let Err(message) = rom.load_bytes(cli_options.filename) {
        println!("Error: {message}");
        std::process::exit(0);
    }

    let mut cpu = CPU::new();

    cpu.register_peripheral(Box::new(ram), 0x00);
    cpu.register_peripheral(Box::new(rom), 0x8000);
    cpu.register_peripheral(Box::new(bootram), 0xFFFE);

    cpu.run(period).join();
}
