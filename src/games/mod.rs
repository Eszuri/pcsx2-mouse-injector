use crate::pine::PineMemory;

pub mod black;
pub mod serial;

pub trait GameDriver: Send + Sync {
    fn name(&self) -> &'static str;
    fn display_name(&self, serial: &str) -> String;
    fn detect(&self, serial: &str) -> bool;
    fn tickrate_ms(&self) -> u64;
    fn inject(&self, mem: &mut PineMemory, dx: i32, dy: i32, sens: u32, invert_pitch: bool);
}

pub fn get_available_games() -> Vec<Box<dyn GameDriver>> {
    vec![Box::new(black::BlackGame)]
}