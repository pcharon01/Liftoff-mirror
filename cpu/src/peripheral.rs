#![warn(clippy::all, clippy::pedantic)]
#![allow(clippy::redundant_field_names)]

pub trait Peripheral: Send {
    fn new(size: u16) -> Self
    where
        Self: Sized;
    fn send(&mut self, address: u16, data: u8, write: bool) -> Result<u8, String>;
    fn size(&self) -> u16;
}
