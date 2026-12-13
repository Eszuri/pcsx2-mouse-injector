use super::serial;
use super::GameDriver;
use crate::logging::LogThrottle;
use crate::pine::PineMemory;

pub struct BlackGame;

const CAM_X: u32 = 0x5A8FA8;
const CAM_Y: u32 = 0x5A8FAC;
const SENS_DIVISOR: f32 = 500.0;
const PITCH_RATIO: f32 = 4.0 / 3.0;
static CAM_LOG: LogThrottle = LogThrottle::new();

impl GameDriver for BlackGame {
    fn name(&self) -> &'static str {
        "Black"
    }

    fn display_name(&self, serial: &str) -> String {
        format!("{} ({}, {})", self.name(), serial::region(serial), serial.trim())
    }

    fn detect(&self, serial: &str) -> bool {
        // PAL (SLES-53886) camera addresses are unmapped; NTSC-U only.
        serial::normalize(serial) == "SLUS21376"
    }

    fn tickrate_ms(&self) -> u64 {
        1
    }

    fn inject(&self, mem: &mut PineMemory, dx: i32, dy: i32, sens: u32, invert_pitch: bool) {
        if dx == 0 && dy == 0 {
            return;
        }

        let look_sensitivity = (sens as f32) / SENS_DIVISOR;

        let old_cam_x = mem.read_f32(CAM_X);
        let mut cam_x = old_cam_x;
        if cam_x.is_finite() {
            cam_x -= (dx as f32) * look_sensitivity;
            if cam_x.is_finite() {
                mem.write_f32(CAM_X, cam_x);
            }
        }

        let old_cam_y = mem.read_f32(CAM_Y);
        let mut cam_y = old_cam_y;
        if cam_y.is_finite() {
            let eff_dy = if invert_pitch { -(dy as f32) } else { dy as f32 };
            cam_y += eff_dy * look_sensitivity * PITCH_RATIO;
            cam_y = cam_y.clamp(-85.0, 85.0);
            if cam_y.is_finite() {
                mem.write_f32(CAM_Y, cam_y);
            }
        }

        let is_flick = dx.abs() > 40 || dy.abs() > 40;
        CAM_LOG.log(is_flick, 200, || {
            let tag = if is_flick { "[CAMERA FLICK]" } else { "[CAMERA]" };
            format!(
                "{} dx={}, dy={} | CamX: {:.2} -> {:.2} (delta: {:.2}) | CamY: {:.2} -> {:.2} (delta: {:.2})",
                tag, dx, dy, old_cam_x, cam_x, cam_x - old_cam_x, old_cam_y, cam_y, cam_y - old_cam_y
            )
        });
    }
}