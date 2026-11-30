//! The playhead: where the notation shows the sound to be, how brightly
//! each drum of the kit is lit by what was just heard, and Tap tempo's
//! blink. The engine
//! reports the heard tick once an audio block; between reports the line
//! runs on at the tempo, so it glides at the screen's rate instead of
//! stepping a block at a time.

use dpg_engine::{BarSkip, CHANNELS, Channel, Click, CrashRule, Subdivision, click_at, hits_at};
use drum_patterns::{HitKind, Instrument, Pattern, TimeSignature};
use serde::Serialize;

#[cfg(test)]
#[path = "playhead_tests.rs"]
mod tests;

/// Where the sound is in the notation, and the kit's lights.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize)]
pub struct Playhead {
    /// Which lap of the pattern is playing.
    pub lap: usize,
    /// The tick within it, between whole ticks while gliding.
    pub tick: f64,
    /// How brightly each drum is lit.
    pub lit: Lit,
    /// How brightly Tap tempo blinks, 0 to 1.
    pub blink: f32,
}

/// Each drum's light, 0 (dark) to 1: bright as a hit is heard, by how
/// hard it is, fading over [`LIGHT_SECONDS`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Lit {
    /// The hi-hat.
    pub hi_hat: f32,
    /// The snare.
    pub snare: f32,
    /// The kick.
    pub kick: f32,
    /// The crash.
    pub crash: f32,
}

impl Lit {
    fn slot(&mut self, instrument: Instrument) -> &mut f32 {
        match instrument {
            Instrument::HiHat => &mut self.hi_hat,
            Instrument::Snare => &mut self.snare,
            Instrument::Kick => &mut self.kick,
            Instrument::Crash => &mut self.crash,
        }
    }
}

/// How long a drum's light takes to fade after a hit, in seconds: long
/// enough to catch the eye, short enough that 16ths still flicker.
pub const LIGHT_SECONDS: f64 = 0.15;

/// What a hit's light starts at, by how hard it is.
fn brightness(kind: HitKind) -> f32 {
    match kind {
        HitKind::Accent => 1.0,
        HitKind::Normal => 0.75,
        HitKind::Ghost => 0.4,
    }
}

/// Tap tempo's blink at `tick` of playback, counted from Start: bright on
/// each beat, dimmer on the metronome's subdivisions - its clicks, heard
/// or not - fading over [`LIGHT_SECONDS`].
pub fn blink(
    tick: f64,
    ticks_per_second: f64,
    time: TimeSignature,
    subdivision: Subdivision,
) -> f32 {
    let window = LIGHT_SECONDS * ticks_per_second;
    let first = (tick - window).ceil().max(0.0) as u64;
    (first..=tick.max(0.0).floor() as u64)
        .filter_map(|t| {
            let bright = match click_at(t, time, subdivision)? {
                Click::Bar | Click::Beat => 1.0,
                Click::Between => 0.4,
            };
            Some(bright * (1.0 - (tick - t as f64) / window) as f32)
        })
        .fold(0.0, f32::max)
}

/// The kit's lights at `tick` of playback, counted from Start: every hit
/// heard in the last [`LIGHT_SECONDS`], by the engine's own rules, fading
/// with age. A drum the mix silences - muted, soloed out, fader down -
/// stays dark.
pub fn lights(
    laps: &[Pattern],
    tick: f64,
    ticks_per_second: f64,
    skip: Option<BarSkip>,
    crash: CrashRule,
    gains: &[f32; CHANNELS],
) -> Lit {
    let mut lit = Lit::default();
    let window = LIGHT_SECONDS * ticks_per_second;
    let per_bar = u64::from(laps[0].time().ticks_per_bar());
    let first = (tick - window).ceil().max(0.0) as u64;
    for t in first..=tick.max(0.0).floor() as u64 {
        let fade = (1.0 - (tick - t as f64) / window) as f32;
        hits_at(laps, t, per_bar, skip, crash, |instrument, kind| {
            if gains[Channel::from(instrument).index()] > 0.0 {
                let slot = lit.slot(instrument);
                *slot = slot.max(brightness(kind) * fade);
            }
        });
    }
    lit
}

/// How long the line runs on without a new report, in seconds. Past it
/// the audio has stalled, and the line waits for it.
pub const MAX_GLIDE: f64 = 0.1;

/// Carries the engine's position on between its reports.
#[derive(Debug, Default)]
pub struct Glide {
    /// The latest report and when it was first seen.
    report: Option<(f64, f64)>,
    /// The tick shown last.
    shown: f64,
}

impl Glide {
    /// The tick to show at `now`, in seconds on a steady clock, given the
    /// engine's latest report and the tempo in ticks a second; `None`
    /// while stopped. Never moves back while playing: a report seen late
    /// would otherwise pull the line back a little. A report behind the
    /// last one is a new Start - the screen doesn't ask while stopped, so
    /// the stop itself may never be seen.
    pub fn at(&mut self, heard: Option<f64>, now: f64, ticks_per_second: f64) -> Option<f64> {
        let Some(heard) = heard else {
            self.report = None;
            return None;
        };
        let since = match self.report {
            Some((tick, seen)) if tick == heard => now - seen,
            Some((tick, _)) if heard > tick => {
                self.report = Some((heard, now));
                0.0
            }
            _ => {
                self.report = Some((heard, now));
                self.shown = heard;
                0.0
            }
        };
        let tick = heard + since.clamp(0.0, MAX_GLIDE) * ticks_per_second;
        self.shown = tick.max(self.shown);
        Some(self.shown)
    }
}

/// Splits `tick`, counted from Start, into the lap playing and the tick
/// within it, as the engine picks laps: in turn, one a pass.
pub fn locate(tick: f64, len: u32, laps: usize) -> Playhead {
    let len = f64::from(len);
    let pass = (tick / len).floor();
    Playhead {
        lap: pass as usize % laps,
        tick: tick - pass * len,
        lit: Lit::default(),
        blink: 0.0,
    }
}
