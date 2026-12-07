//! The audio output: opened at launch, and again on the next command
//! after it's lost - a phone call, headphones pulled - with the session
//! carried over to it.

use std::time::{SystemTime, UNIX_EPOCH};

use dpg_engine::{Engine, Remote};
use dpg_hal::CpalOutput;
use dpg_session::Session;

use crate::Shell;
use crate::state_writer::attach;

/// The open output and the session driving it.
pub(crate) struct Audio {
    pub(crate) output: CpalOutput,
    pub(crate) session: Session,
}

/// Opens the default output with a new engine; the session gives it a kit.
fn open_output() -> Result<(CpalOutput, Remote), String> {
    let mut remote = None;
    let output = CpalOutput::open(|info| {
        let (engine, r) = Engine::new(info.rate);
        remote = Some(r);
        engine
    })
    .map_err(|e| e.to_string())?;
    // The session makes the kit and sends it.
    Ok((output, remote.expect("open built the engine")))
}

impl Shell {
    /// Opens an output if there's none or it was lost. The old one stays
    /// until a new one opens, so a failure is tried again next time.
    pub(crate) fn connect(&mut self) {
        let lost = self.audio.as_ref().is_some_and(|a| a.output.stats().lost());
        if self.audio.is_some() && !lost {
            return;
        }
        match open_output() {
            Ok((output, remote)) => {
                self.error = None;
                match &mut self.audio {
                    Some(audio) => {
                        audio.session.reconnect(remote);
                        audio.output = output;
                    }
                    None => {
                        let seed = SystemTime::now()
                            .duration_since(UNIX_EPOCH)
                            .map_or(0, |d| d.as_secs());
                        let mut session = Session::new(remote, seed);
                        if let Some(data) = &self.data {
                            attach(&mut session, data);
                        }
                        self.audio = Some(Audio { output, session });
                    }
                }
            }
            Err(e) => self.error = Some(e),
        }
    }
}
