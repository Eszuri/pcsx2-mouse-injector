use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};
use std::thread;

use mouse_injector_pcsx2_gui::games::black::BlackGame;
use mouse_injector_pcsx2_gui::games::GameDriver;
use mouse_injector_pcsx2_gui::pine::{PineMemory, PineSession};
use pine_ipc::PINEStatus;

#[derive(Default)]
struct MockState {
    status: u32,
    serial: String,
    fail_all: bool,
    mem: HashMap<u32, u32>,
    batches: u32,
}

fn put_str(payload: &mut Vec<u8>, s: &str) {
    let bytes = s.as_bytes();
    payload.extend_from_slice(&((bytes.len() + 1) as u32).to_le_bytes());
    payload.extend_from_slice(bytes);
    payload.push(0);
}

fn spawn_mock() -> (u16, Arc<Mutex<MockState>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let state = Arc::new(Mutex::new(MockState {
        status: 0,
        serial: "SLUS-21376".to_string(),
        ..Default::default()
    }));
    let srv_state = state.clone();

    thread::spawn(move || {
        let (mut sock, _) = listener.accept().unwrap();
        loop {
            let mut len_buf = [0u8; 4];
            if sock.read_exact(&mut len_buf).is_err() {
                break;
            }
            let size = u32::from_le_bytes(len_buf) as usize;
            let mut body = vec![0u8; size - 4];
            if sock.read_exact(&mut body).is_err() {
                break;
            }

            let mut st = srv_state.lock().unwrap();
            st.batches += 1;

            if st.fail_all {
                let mut resp = Vec::new();
                resp.extend_from_slice(&5u32.to_le_bytes());
                resp.push(0xFF);
                sock.write_all(&resp).unwrap();
                continue;
            }

            let mut payload = Vec::new();
            let mut i = 0;
            while i < body.len() {
                match body[i] {
                    2 => {
                        let addr = u32::from_le_bytes(body[i + 1..i + 5].try_into().unwrap());
                        let val = st.mem.get(&addr).copied().unwrap_or(0);
                        payload.extend_from_slice(&val.to_le_bytes());
                        i += 5;
                    }
                    6 => {
                        let addr = u32::from_le_bytes(body[i + 1..i + 5].try_into().unwrap());
                        let val = u32::from_le_bytes(body[i + 5..i + 9].try_into().unwrap());
                        st.mem.insert(addr, val);
                        i += 9;
                    }
                    8 => {
                        put_str(&mut payload, "PCSX2 v2.1.0");
                        i += 1;
                    }
                    12 => {
                        let serial = st.serial.clone();
                        put_str(&mut payload, &serial);
                        i += 1;
                    }
                    15 => {
                        payload.extend_from_slice(&st.status.to_le_bytes());
                        i += 1;
                    }
                    _ => {
                        i += 1;
                    }
                }
            }

            let mut resp = Vec::new();
            resp.extend_from_slice(&((5 + payload.len()) as u32).to_le_bytes());
            resp.push(0);
            resp.extend_from_slice(&payload);
            sock.write_all(&resp).unwrap();
        }
    });

    (port, state)
}

#[test]
fn session_version_status_and_game_info() {
    let (port, state) = spawn_mock();
    state.lock().unwrap().status = 1; // Paused

    let mut session = PineSession::connect(port).unwrap();
    assert_eq!(session.version().unwrap(), "PCSX2 v2.1.0");
    assert!(matches!(session.status().unwrap(), PINEStatus::Paused));

    let serial = session.game_info().unwrap().unwrap();
    assert_eq!(serial, "SLUS-21376");
}

#[test]
fn pine_memory_batches_reads_and_writes() {
    let (port, state) = spawn_mock();
    {
        let mut st = state.lock().unwrap();
        st.mem.insert(0x005A_8FA8, 10.0f32.to_bits());
        st.mem.insert(0x005A_8FAC, (-5.0f32).to_bits());
    }

    let mut session = PineSession::connect(port).unwrap();
    {
        let mut mem = PineMemory::new(&mut session);
        let x = mem.read_f32(0x005A_8FA8);
        let y = mem.read_f32(0x005A_8FAC);
        assert_eq!(x, 10.0);
        assert_eq!(y, -5.0);
        assert!(matches!(mem.status(), Some(PINEStatus::Running)));

        assert!(mem.write_f32(0x005A_8FA8, 12.5));
        assert!(mem.write_f32(0x005A_8FAC, -7.25));
        mem.flush();
        assert!(mem.error().is_none());
    }

    let st = state.lock().unwrap();
    assert_eq!(st.mem[&0x005A_8FA8], 12.5f32.to_bits());
    assert_eq!(st.mem[&0x005A_8FAC], (-7.25f32).to_bits());
    // 2 read round-trips (first piggybacks MsgStatus) + 1 flushed write batch.
    assert_eq!(st.batches, 3);
}

#[test]
fn game_info_returns_none_without_vm() {
    let (port, state) = spawn_mock();
    state.lock().unwrap().fail_all = true;

    let mut session = PineSession::connect(port).unwrap();
    assert!(session.game_info().unwrap().is_none());
}

#[test]
fn read_failure_yields_nan_and_error() {
    let (port, state) = spawn_mock();
    state.lock().unwrap().fail_all = true;

    let mut session = PineSession::connect(port).unwrap();
    let mut mem = PineMemory::new(&mut session);
    assert!(mem.read_f32(0x005A_8FA8).is_nan());
    assert!(mem.error().is_some());
    // Further calls stay inert instead of hammering a broken session.
    assert!(mem.read_f32(0x005A_8FAC).is_nan());
    assert!(!mem.write_f32(0x005A_8FA8, 1.0));
}

#[test]
fn black_serial_detection_normalizes() {
    let game = BlackGame;
    assert!(game.detect("SLUS-21376"));
    assert!(game.detect("SLUS_213.76"));
    assert!(game.detect("slus-21376"));
    // PAL camera addresses are unmapped.
    assert!(!game.detect("SLES-53886"));
    assert!(!game.detect("SLES_538.86"));
    assert!(!game.detect("SCES-12345"));
    assert!(!game.detect(""));
}

#[test]
fn black_display_name_shows_region_and_serial() {
    let game = BlackGame;
    let ntsc = game.display_name("SLUS-21376");
    assert_eq!(ntsc, "Black (NTSC-U, SLUS-21376)");
    assert!(!ntsc.contains('/'));
}

#[test]
fn unsupported_serial_still_reports_region() {
    use mouse_injector_pcsx2_gui::games::serial;
    let game = BlackGame;
    for (serial, region) in [
        ("SLES-53886", "PAL"),
        ("SLPS-25052", "NTSC-J"),
        ("SCES-12345", "PAL"),
        ("SLKA-25000", "NTSC-K"),
        ("ABCD-00000", "Unknown"),
    ] {
        assert!(!game.detect(serial));
        assert_eq!(serial::region(serial), region);
    }
}