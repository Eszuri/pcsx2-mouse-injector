#[derive(Debug)]
pub enum PineError {
    NotReachable,
    Timeout,
    ConnectionLost,
    Protocol,
}

impl PineError {
    pub fn user_message(&self) -> &'static str {
        match self {
            Self::NotReachable => {
                "PINE server not reachable. This version only supports PCSX2 1.7 or newer \
                 with PINE enabled (PCSX2: Settings > Advanced > Enable PINE). \
                 On PCSX2 1.6 and older it may still work, but bugs are possible."
            }
            Self::Timeout => {
                "PCSX2 is not responding to PINE requests. The emulator may be busy or \
                 frozen - reconnecting automatically."
            }
            Self::ConnectionLost => {
                "Connection to PCSX2 was lost. Waiting for the emulator to come back..."
            }
            Self::Protocol => {
                "PCSX2 sent an unexpected PINE response. Please use a recent \
                 PCSX2 1.7+ (Qt) build."
            }
        }
    }
}

pub(super) fn from_io(err: std::io::Error) -> PineError {
    match err.kind() {
        std::io::ErrorKind::ConnectionRefused => PineError::NotReachable,
        std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock => PineError::Timeout,
        _ => PineError::ConnectionLost,
    }
}

pub(super) fn from_pine(err: pine_ipc::PINEError) -> PineError {
    match err {
        pine_ipc::PINEError::IO(e) => from_io(e),
        _ => PineError::Protocol,
    }
}