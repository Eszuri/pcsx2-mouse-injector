use std::net::{Ipv4Addr, SocketAddrV4, TcpStream};
use std::time::Duration;

use pine_ipc::{PINEBatch, PINECommand, PINEResponse, PINEStatus, PINE};

use super::error::{from_io, from_pine, PineError};

pub const DEFAULT_SLOT: u16 = 28011;
const CONNECT_TIMEOUT: Duration = Duration::from_millis(500);
const IO_TIMEOUT: Duration = Duration::from_millis(500);

pub struct PineSession {
    pine: PINE<TcpStream>,
}

impl PineSession {
    pub fn connect(slot: u16) -> Result<Self, PineError> {
        let addr = SocketAddrV4::new(Ipv4Addr::LOCALHOST, slot);
        let stream = TcpStream::connect_timeout(&addr.into(), CONNECT_TIMEOUT).map_err(from_io)?;
        // 1ms tick loopback: no Nagle, no unbounded blocking reads.
        let _ = stream.set_nodelay(true);
        let _ = stream.set_read_timeout(Some(IO_TIMEOUT));
        let _ = stream.set_write_timeout(Some(IO_TIMEOUT));
        Ok(Self {
            pine: PINE::from_stream(stream),
        })
    }

    pub(super) fn send(&mut self, cmds: &[PINECommand]) -> Result<Vec<PINEResponse>, PineError> {
        let mut batch = PINEBatch::new();
        for cmd in cmds {
            batch.add(*cmd);
        }
        self.pine.send(&mut batch).map_err(from_pine)
    }

    pub fn status(&mut self) -> Result<PINEStatus, PineError> {
        let res = self.send(&[PINECommand::MsgStatus])?;
        match res.first() {
            Some(PINEResponse::ResStatus { status }) => Ok(status.clone()),
            _ => Err(PineError::Protocol),
        }
    }

    pub fn version(&mut self) -> Result<String, PineError> {
        let res = self.send(&[PINECommand::MsgVersion])?;
        match res.into_iter().next() {
            Some(PINEResponse::ResVersion { version }) => Ok(version),
            _ => Err(PineError::Protocol),
        }
    }

    pub fn game_info(&mut self) -> Result<Option<String>, PineError> {
        match self.send(&[PINECommand::MsgID]) {
            Ok(res) => Ok(res.into_iter().find_map(|r| match r {
                PINEResponse::ResID { id } => Some(id),
                _ => None,
            })),
            // The whole batch fails while no VM is running.
            Err(PineError::Protocol) => Ok(None),
            Err(e) => Err(e),
        }
    }
}