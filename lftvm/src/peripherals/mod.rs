pub mod ram;
pub mod rom;
pub mod textdisplay;

pub trait Peripheral {
    fn new(size: usize) -> Self
    where
        Self: Sized;
    fn send(&mut self, address: u16, data: u8, write: bool) -> Result<u8, String>;
    fn size(&self) -> u16;
}
