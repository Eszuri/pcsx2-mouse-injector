use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::{Duration, Instant};
use windows_sys::Win32::Media::timeBeginPeriod;

use pine_ipc::PINEStatus;

use crate::config::InjectionMode;
use crate::games::{get_available_games, GameDriver};
use crate::logging::{log, LogThrottle};
use crate::pine::{PineMemory, PineSession, DEFAULT_SLOT};
use crate::platform::cursor::CursorLock;
use crate::platform::process::{find_pcsx2_process, is_pid_focused, is_process_alive, Pcsx2Info};
use crate::platform::raw_input::{
    ensure_raw_input_registered, start_raw_input_listener, RawMouseAccumulator,
};
use crate::state::SharedState;

static INPUT_LOG: LogThrottle = LogThrottle::new();

pub fn spawn_injector_thread(state: Arc<SharedState>) -> std::thread::JoinHandle<()> {
    std::thread::spawn(move || {
        unsafe { timeBeginPeriod(1) };

        let accumulator = RawMouseAccumulator::new();
        start_raw_input_listener(accumulator.clone());

        let games: Vec<Box<dyn GameDriver>> = get_available_games();
        let mut proc: Option<Pcsx2Info> = None;
        let mut pine: Option<PineSession> = None;
        let mut cursor = CursorLock::new();
        let mut last_scan = Instant::now() - Duration::from_secs(5);
        let mut last_pine_attempt = Instant::now() - Duration::from_secs(5);
        let mut last_status_poll = Instant::now() - Duration::from_secs(5);
        let mut last_game_poll = Instant::now() - Duration::from_secs(5);
        let mut emu_running = false;
        let mut vm_active = false;
        let mut last_serial = String::new();
        let mut active_game_idx: Option<usize> = None;
        let mut was_injecting = false;

        loop {
            if let Some(ref info) = proc {
                if !is_process_alive(info.pid) {
                    proc = None;
                    pine = None;
                }
            }

            if proc.is_none() {
                state.pcsx2_connected.store(false, Ordering::Relaxed);
                state.pcsx2_pid.store(0, Ordering::Relaxed);
                *state.pcsx2_name.write().unwrap() = String::new();
                state.pcsx2_focused.store(false, Ordering::Relaxed);
                state.pcsx2_paused.store(false, Ordering::Relaxed);
                state.pine_connected.store(false, Ordering::Relaxed);
                *state.emu_version.write().unwrap() = String::new();
                *state.status_message.write().unwrap() = None;
                *state.active_game_name.write().unwrap() = None;
                *state.unsupported_serial.write().unwrap() = None;
                active_game_idx = None;
                emu_running = false;
                vm_active = false;

                if was_injecting {
                    was_injecting = false;
                    CursorLock::release();
                    accumulator.reset();
                }

                if last_scan.elapsed() >= Duration::from_millis(600) {
                    last_scan = Instant::now();
                    if let Some(info) = find_pcsx2_process() {
                        log(&format!("PCSX2 found: {} (PID: {})", info.name, info.pid));
                        state.pcsx2_connected.store(true, Ordering::Relaxed);
                        state.pcsx2_pid.store(info.pid, Ordering::Relaxed);
                        *state.pcsx2_name.write().unwrap() = info.name.clone();
                        proc = Some(info);
                        last_pine_attempt = Instant::now() - Duration::from_secs(5);
                    }
                }

                std::thread::sleep(Duration::from_millis(50));
                continue;
            }

            let info = proc.as_ref().unwrap();
            let is_focused = is_pid_focused(info.pid);
            state.pcsx2_focused.store(is_focused, Ordering::Relaxed);

            if pine.is_none() {
                if last_pine_attempt.elapsed() >= Duration::from_millis(800) {
                    last_pine_attempt = Instant::now();
                    match PineSession::connect(DEFAULT_SLOT) {
                        Ok(mut session) => match session.version() {
                            Ok(version) => {
                                log(&format!(
                                    "PINE connected on slot {} ({})",
                                    DEFAULT_SLOT, version
                                ));
                                *state.emu_version.write().unwrap() = version;
                                state.pine_connected.store(true, Ordering::Relaxed);
                                *state.status_message.write().unwrap() = None;
                                pine = Some(session);
                                last_status_poll = Instant::now() - Duration::from_secs(5);
                                last_game_poll = Instant::now() - Duration::from_secs(5);
                            }
                            Err(e) => {
                                log(&format!("PINE version query failed: {:?}", e));
                                *state.status_message.write().unwrap() =
                                    Some(e.user_message().to_string());
                            }
                        },
                        Err(e) => {
                            *state.status_message.write().unwrap() =
                                Some(e.user_message().to_string());
                        }
                    }
                }

                if was_injecting {
                    was_injecting = false;
                    CursorLock::release();
                    accumulator.reset();
                }

                std::thread::sleep(Duration::from_millis(50));
                continue;
            }

            let session = pine.as_mut().unwrap();
            let mode = state.get_mode();
            let mut tick_status: Option<PINEStatus> = None;
            let mut disconnect_msg: Option<String> = None;

            if was_injecting
                && mode == InjectionMode::Auto
                && is_focused
                && let Some(game_idx) = active_game_idx
            {
                let (raw_dx, raw_dy) = accumulator.take();
                let (cur_dx, cur_dy) = cursor.delta();

                if cursor.ticks() % 500 == 0 {
                    ensure_raw_input_registered();
                }

                let (dx, dy) = if raw_dx != 0 || raw_dy != 0 {
                    (raw_dx.clamp(-500, 500), raw_dy.clamp(-350, 350))
                } else {
                    (cur_dx.clamp(-35, 35), cur_dy.clamp(-35, 35))
                };

                if dx != 0 || dy != 0 {
                    let is_flick = dx.abs() > 35 || dy.abs() > 35;
                    INPUT_LOG.log(is_flick, 200, || {
                        let src = if raw_dx != 0 || raw_dy != 0 {
                            "raw"
                        } else {
                            "cursor_fallback"
                        };
                        format!(
                            "[INPUT:{}] raw=({},{}) cur=({},{}) -> applied=({},{})",
                            src, raw_dx, raw_dy, cur_dx, cur_dy, dx, dy
                        )
                    });
                }

                let sens = state.sensitivity.load(Ordering::Relaxed);
                let invert = state.invert_pitch.load(Ordering::Relaxed);

                let mut mem = PineMemory::new(session);
                games[game_idx].inject(&mut mem, dx, dy, sens, invert);
                mem.flush();
                tick_status = mem.status();
                let mem_err_msg = mem.error().map(|e| e.user_message().to_string());
                drop(mem);
                if let Some(msg) = mem_err_msg {
                    // A failed batch can simply mean the VM stopped.
                    match session.status() {
                        Ok(st) => tick_status = Some(st),
                        Err(_) => disconnect_msg = Some(msg),
                    }
                }
            }

            if tick_status.is_none() && last_status_poll.elapsed() >= Duration::from_millis(250) {
                last_status_poll = Instant::now();
                match session.status() {
                    Ok(st) => tick_status = Some(st),
                    Err(e) => disconnect_msg = Some(e.user_message().to_string()),
                }
            }

            if let Some(st) = tick_status {
                emu_running = matches!(st, PINEStatus::Running);
                vm_active = matches!(st, PINEStatus::Running | PINEStatus::Paused);
                state.pcsx2_paused.store(matches!(st, PINEStatus::Paused), Ordering::Relaxed);
            }

            if disconnect_msg.is_none()
                && vm_active
                && last_game_poll.elapsed() >= Duration::from_millis(500)
            {
                last_game_poll = Instant::now();
                match session.game_info() {
                    Ok(Some(serial)) => {
                        let new_idx = games.iter().position(|g| g.detect(&serial));
                        if new_idx != active_game_idx || serial != last_serial {
                            active_game_idx = new_idx;
                            *state.active_game_name.write().unwrap() =
                                new_idx.map(|i| games[i].display_name(&serial));
                            *state.unsupported_serial.write().unwrap() = match new_idx {
                                Some(_) => None,
                                None => Some(serial.clone()),
                            };
                            match new_idx {
                                Some(i) => log(&format!(
                                    "Game detected: {} (serial: {})",
                                    games[i].name(),
                                    serial
                                )),
                                None => {
                                    log(&format!("No supported game for serial: {}", serial))
                                }
                            }
                        }
                        last_serial = serial;
                    }
                    Ok(None) => {
                        if active_game_idx.is_some() {
                            log("Game unloaded / changed");
                            active_game_idx = None;
                            *state.active_game_name.write().unwrap() = None;
                        }
                        *state.unsupported_serial.write().unwrap() = None;
                    }
                    Err(e) => disconnect_msg = Some(e.user_message().to_string()),
                }
            }

            if !vm_active {
                if active_game_idx.is_some() {
                    log("Emulation stopped / returned to game list");
                }
                active_game_idx = None;
                *state.active_game_name.write().unwrap() = None;
                *state.unsupported_serial.write().unwrap() = None;
            }

            if let Some(msg) = disconnect_msg {
                log(&format!("PINE session error: {}", msg));
                pine = None;
                state.pine_connected.store(false, Ordering::Relaxed);
                *state.status_message.write().unwrap() = Some(msg);
                emu_running = false;
                vm_active = false;
                active_game_idx = None;
                *state.active_game_name.write().unwrap() = None;
                *state.unsupported_serial.write().unwrap() = None;
                if was_injecting {
                    was_injecting = false;
                    CursorLock::release();
                    accumulator.reset();
                }
                std::thread::sleep(Duration::from_millis(50));
                continue;
            }

            let should_inject = mode == InjectionMode::Auto
                && is_focused
                && emu_running
                && active_game_idx.is_some();

            if should_inject && !was_injecting {
                was_injecting = true;
                accumulator.reset();
                ensure_raw_input_registered();
                log("Injection ACTIVATED (PCSX2 in foreground and emulation active)");
                cursor.engage();
            } else if !should_inject && was_injecting {
                was_injecting = false;
                CursorLock::release();
                accumulator.reset();
                let reason = if mode == InjectionMode::Off {
                    "Injection mode disabled"
                } else if !is_focused {
                    "PCSX2 lost focus"
                } else if state.pcsx2_paused.load(Ordering::Relaxed) {
                    "PCSX2 emulator paused"
                } else if !emu_running {
                    "Emulation stopped"
                } else {
                    "No supported game loaded"
                };
                log(&format!("Injection DEACTIVATED ({})", reason));
            }

            if was_injecting {
                let tickrate = games[active_game_idx.unwrap()].tickrate_ms();
                std::thread::sleep(Duration::from_millis(tickrate.max(1)));
            } else {
                std::thread::sleep(Duration::from_millis(15));
            }
        }
    })
}