use pine_ipc::{PINECommand, PINEResponse, PINEStatus};

use super::error::PineError;
use super::session::PineSession;

// Reads go out immediately (first read piggybacks MsgStatus); writes batch until flush.
pub struct PineMemory<'a> {
    session: &'a mut PineSession,
    pending_writes: Vec<PINECommand>,
    status: Option<PINEStatus>,
    error: Option<PineError>,
}

impl<'a> PineMemory<'a> {
    pub fn new(session: &'a mut PineSession) -> Self {
        Self {
            session,
            pending_writes: Vec::new(),
            status: None,
            error: None,
        }
    }

    pub fn read_f32(&mut self, addr: u32) -> f32 {
        if self.error.is_some() {
            return f32::NAN;
        }
        let want_status = self.status.is_none();
        let mut cmds = Vec::with_capacity(2);
        if want_status {
            cmds.push(PINECommand::MsgStatus);
        }
        cmds.push(PINECommand::MsgRead32 { mem: addr });

        match self.session.send(&cmds) {
            Ok(res) => {
                let mut iter = res.into_iter();
                if want_status {
                    match iter.next() {
                        Some(PINEResponse::ResStatus { status }) => self.status = Some(status),
                        _ => {
                            self.error = Some(PineError::Protocol);
                            return f32::NAN;
                        }
                    }
                }
                match iter.next() {
                    Some(PINEResponse::ResRead32 { val }) => f32::from_bits(val),
                    _ => {
                        self.error = Some(PineError::Protocol);
                        f32::NAN
                    }
                }
            }
            Err(e) => {
                self.error = Some(e);
                f32::NAN
            }
        }
    }

    pub fn write_f32(&mut self, addr: u32, val: f32) -> bool {
        if self.error.is_some() {
            return false;
        }
        self.pending_writes.push(PINECommand::MsgWrite32 {
            mem: addr,
            val: val.to_bits(),
        });
        true
    }

    pub fn flush(&mut self) {
        if self.error.is_some() || self.pending_writes.is_empty() {
            return;
        }
        if let Err(e) = self.session.send(&self.pending_writes) {
            self.error = Some(e);
        }
        self.pending_writes.clear();
    }

    pub fn status(&self) -> Option<PINEStatus> {
        self.status.clone()
    }

    pub fn error(&self) -> Option<&PineError> {
        self.error.as_ref()
    }
}