use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, RwLock};

use crate::config::InjectionMode;

pub struct SharedState {
    pub mode: AtomicU32,
    pub sensitivity: AtomicU32,
    pub invert_pitch: AtomicBool,

    pub pcsx2_connected: AtomicBool,
    pub pcsx2_pid: AtomicU32,
    pub pcsx2_name: RwLock<String>,
    pub pcsx2_focused: AtomicBool,
    pub pcsx2_paused: AtomicBool,
    pub pine_connected: AtomicBool,
    pub emu_version: RwLock<String>,
    pub status_message: RwLock<Option<String>>,
    pub active_game_name: RwLock<Option<String>>,
    pub unsupported_serial: RwLock<Option<String>>,
}

impl SharedState {
    pub fn new(mode: InjectionMode, sensitivity: u32, invert_pitch: bool) -> Arc<Self> {
        Arc::new(Self {
            mode: AtomicU32::new(mode_val(mode)),
            sensitivity: AtomicU32::new(sensitivity),
            invert_pitch: AtomicBool::new(invert_pitch),

            pcsx2_connected: AtomicBool::new(false),
            pcsx2_pid: AtomicU32::new(0),
            pcsx2_name: RwLock::new(String::new()),
            pcsx2_focused: AtomicBool::new(false),
            pcsx2_paused: AtomicBool::new(false),
            pine_connected: AtomicBool::new(false),
            emu_version: RwLock::new(String::new()),
            status_message: RwLock::new(None),
            active_game_name: RwLock::new(None),
            unsupported_serial: RwLock::new(None),
        })
    }

    pub fn get_mode(&self) -> InjectionMode {
        match self.mode.load(Ordering::Relaxed) {
            1 => InjectionMode::Auto,
            _ => InjectionMode::Off,
        }
    }

    pub fn set_mode(&self, mode: InjectionMode) {
        self.mode.store(mode_val(mode), Ordering::Relaxed);
    }
}

fn mode_val(mode: InjectionMode) -> u32 {
    match mode {
        InjectionMode::Off => 0,
        InjectionMode::Auto => 1,
    }
}