//! The groove as text: a row an instrument, a column for each step of the
//! finest grid it uses. `X` an accent, `x` a hit, `g` a ghost.

use drum_patterns::{HitKind, Instrument, Pattern};

#[cfg(test)]
#[path = "grid_tests.rs"]
mod tests;

/// The pattern as rows of text.
pub fn grid(pattern: &Pattern) -> String {
    let time = pattern.time();
    let (per_beat, per_bar) = (time.ticks_per_beat(), time.ticks_per_bar());
    let step = pattern.hits().iter().fold(per_beat, |g, h| gcd(g, h.tick));
    let ticks: Vec<u32> = (0..pattern.len_ticks()).step_by(step as usize).collect();
    let row = |label: &str, bar: char, cell: &dyn Fn(u32) -> char| {
        let mut line = format!("{label:<4}");
        for &t in &ticks {
            if t % per_bar == 0 {
                line.push(bar);
            }
            line.push(cell(t));
        }
        line.push(bar);
        line.trim_end().to_string()
    };
    let mut lines = vec![row("", ' ', &|t| {
        if t % per_beat == 0 {
            char::from_digit(t % per_bar / per_beat + 1, 10).unwrap_or('+')
        } else {
            ' '
        }
    })];
    if pattern.hits_of(Instrument::Crash).next().is_some() {
        lines.push(row("CR", '|', &|t| mark(pattern, Instrument::Crash, t)));
    }
    for (label, instrument) in [
        ("HH", Instrument::HiHat),
        ("SN", Instrument::Snare),
        ("BD", Instrument::Kick),
    ] {
        lines.push(row(label, '|', &|t| mark(pattern, instrument, t)));
    }
    lines.join("\n")
}

fn mark(pattern: &Pattern, instrument: Instrument, tick: u32) -> char {
    match pattern.get(tick, instrument).map(|h| h.kind) {
        Some(HitKind::Accent) => 'X',
        Some(HitKind::Normal) => 'x',
        Some(HitKind::Ghost) => 'g',
        None => '-',
    }
}

fn gcd(a: u32, b: u32) -> u32 {
    if b == 0 { a } else { gcd(b, a % b) }
}
