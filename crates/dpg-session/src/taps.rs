//! Notes set by hand. Each tap first pins the whole groove: every counted
//! part keeps the notes it plays as pins, its count at zero, so a tap
//! moves nothing else and a menu's count is its pins plus what the count
//! adds. The hi-hat and the snare's main hits have no count to follow: a
//! tap there is a plain edit laid over the pattern.

use std::ops::Range;

use crate::parts::{MAX_COUNT, Parts, RandomPart};
use drum_patterns::{
    Feel, Grid, Hit, HitKind, Instrument, Pattern, Pins, TimeSignature, snare, snare_feel,
};

#[cfg(test)]
#[path = "taps_tests.rs"]
mod tests;

/// One counted part's pins, once tapped.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Tapped {
    /// The notes, in the order they were pinned - the latest last.
    pub(crate) on: Vec<u32>,
    /// Places a generator would fill on its own, kept empty: only kick
    /// Random's 1s.
    pub(crate) off: Vec<u32>,
}

impl Tapped {
    fn pins(&self) -> Pins {
        Pins::new(self.on.iter().copied(), self.off.iter().copied())
    }

    fn add(&mut self, tick: u32) {
        self.off.retain(|&t| t != tick);
        if !self.on.contains(&tick) {
            self.on.push(tick);
        }
    }

    fn remove(&mut self, tick: u32) {
        self.on.retain(|&t| t != tick);
    }

    fn on_in(&self, ticks: &Range<u32>) -> usize {
        self.on.iter().filter(|t| ticks.contains(t)).count()
    }

    /// Takes away the latest pin within `ticks`, but none of `kept`.
    fn drop_latest(&mut self, ticks: &Range<u32>, kept: &[u32]) {
        if let Some(i) = self
            .on
            .iter()
            .rposition(|t| ticks.contains(t) && !kept.contains(t))
        {
            self.on.remove(i);
        }
    }

    /// Pins counted from the pattern's start, fitted to a new length: cut
    /// where it's shorter, and the bars there before repeated into the
    /// bars added.
    fn fit(&mut self, per_bar: u32, from: u32, to: u32) {
        for pins in [&mut self.on, &mut self.off] {
            fit(pins, per_bar, from, to, |&t| t, |_, tick| Some(tick));
        }
    }
}

/// A hit set or taken away by hand where no count follows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Edit {
    /// Ticks from the pattern's start.
    pub(crate) tick: u32,
    pub(crate) instrument: Instrument,
    /// `None` takes the hit away.
    pub(crate) kind: Option<HitKind>,
}

/// The groove's taps. `None` is a part its generator places alone -
/// every part before the first tap, and a part made afresh since.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Taps {
    pub(crate) accents: Option<Tapped>,
    pub(crate) ghosts: Option<Tapped>,
    pub(crate) base_kicks: Option<Tapped>,
    pub(crate) extra_kicks: Option<Tapped>,
    /// Kick Random's.
    pub(crate) kicks: Option<Tapped>,
    pub(crate) edits: Vec<Edit>,
}

/// The counts the menus show; a part each bar keeps its own as its
/// lowest and highest bar's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct MenuCounts {
    pub(crate) accents: (u8, u8),
    pub(crate) ghosts: u8,
    pub(crate) ghost_random: u8,
    pub(crate) base_kicks: (u8, u8),
    pub(crate) extra_kicks: (u8, u8),
    pub(crate) kick_random: u8,
}

/// A part a menu counts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Counted {
    Accents,
    Ghosts,
    BaseKicks,
    ExtraKicks,
    /// Kick Random's: each bar's 1, and a count for the pattern.
    Kicks,
}

impl Counted {
    const ALL: [Self; 5] = [
        Self::Accents,
        Self::Ghosts,
        Self::BaseKicks,
        Self::ExtraKicks,
        Self::Kicks,
    ];
}

/// How a part's count is kept.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Span {
    /// One bar's, repeated in every bar: pins counted within a bar.
    Repeated,
    /// Each bar its own: pins from the pattern's start.
    EachBar,
    /// One count for the whole pattern: pins from the pattern's start.
    Pattern,
}

impl Parts {
    /// Sets the note at `tick` by hand - in, changed, or away (`None`).
    /// Every counted part playing is pinned first - the notes a count
    /// placed since the last tap too; the note then joins the part its
    /// place and kind belong to, whose count follows. What no part can
    /// play becomes an edit. The crash isn't the pattern's.
    pub fn set_note(&mut self, tick: u32, instrument: Instrument, kind: Option<HitKind>) {
        if instrument == Instrument::Crash || tick >= self.len_ticks() {
            return;
        }
        self.taps
            .edits
            .retain(|e| (e.tick, e.instrument) != (tick, instrument));
        let pattern = self.build();
        let old = pattern.get(tick, instrument).map(|h| h.kind);
        if old == kind {
            return;
        }
        for part in Counted::ALL {
            if self.active(part) && (self.tapped(part).is_none() || self.count(part) > 0) {
                self.pin_all(part, &pattern);
            }
        }
        let main = self.main_hits().contains(&tick);
        if let Some(part) = old.and_then(|k| self.owner(tick, instrument, k, main)) {
            let at = self.pin_tick(part, tick);
            let ones = self.bar_ones();
            let tapped = self.tapped_mut(part).expect("pinned above");
            tapped.remove(at);
            if part == Counted::Kicks && ones.contains(&tick) {
                tapped.off.push(tick);
            }
        }
        if let Some(part) = kind.and_then(|k| self.owner(tick, instrument, k, main)) {
            let at = self.pin_tick(part, tick);
            self.tapped_mut(part).expect("pinned above").add(at);
        }
        if self.build().get(tick, instrument).map(|h| h.kind) != kind {
            self.taps.edits.push(Edit {
                tick,
                instrument,
                kind,
            });
        }
    }

    /// The count a part's menu shows: its count, plus its pins - the
    /// lowest and highest bar's for a part each bar keeps its own.
    pub(crate) fn shown(&self, part: Counted) -> (u8, u8) {
        let count = self.count(part);
        let tapped = self.tapped(part);
        if tapped.is_none() {
            return (count, count);
        }
        match self.span(part) {
            Span::Repeated => {
                let n = self.shown_in(part, &(0..self.per_bar()));
                (n, n)
            }
            Span::Pattern => {
                let n = self.shown_in(part, &(0..self.len_ticks()));
                (n, n)
            }
            Span::EachBar => {
                let bars = self.bar_ranges().map(|b| self.shown_in(part, &b));
                bars.fold((u8::MAX, 0), |(l, h), n| (l.min(n), h.max(n)))
            }
        }
    }

    /// A pinned part's count within `ticks`: its count and its pins there
    /// - kick Random's 1s aside.
    fn shown_in(&self, part: Counted, ticks: &Range<u32>) -> u8 {
        let pinned = self.tapped(part).map_or(0, |tapped| match part {
            Counted::Kicks => tapped
                .on
                .iter()
                .filter(|t| ticks.contains(t) && **t % self.per_bar() != 0)
                .count(),
            _ => tapped.on_in(ticks),
        });
        u8::try_from(self.count(part) as usize + pinned).unwrap_or(u8::MAX)
    }

    /// A menu's new count for a pinned part: more adds to the count; fewer
    /// takes from it, then the latest pins - in every bar, for a part each
    /// bar keeps its own. A part not pinned takes the count as it is.
    pub(crate) fn recount(&mut self, part: Counted, count: u8) {
        let count = count.min(MAX_COUNT);
        if self.tapped(part).is_none() {
            *self.count_mut(part) = count;
            return;
        }
        let (_, shown) = self.shown(part);
        if count >= shown {
            *self.count_mut(part) += count - shown;
            return;
        }
        let ranges: Vec<Range<u32>> = match self.span(part) {
            Span::Repeated => std::iter::once(0..self.per_bar()).collect(),
            Span::Pattern => std::iter::once(0..self.len_ticks()).collect(),
            Span::EachBar => self.bar_ranges().collect(),
        };
        // Kick Random's 1s aren't counted: they stay.
        let kept = match part {
            Counted::Kicks => self.bar_ones(),
            _ => Vec::new(),
        };
        for _ in count..shown {
            if *self.count_mut(part) > 0 {
                *self.count_mut(part) -= 1;
                continue;
            }
            let tapped = self.tapped_mut(part).expect("pinned");
            for range in &ranges {
                tapped.drop_latest(range, &kept);
            }
        }
    }

    /// Makes a part afresh - its Generate or Random: its pins go, and its
    /// count stays as they left it - for a part each bar keeps, the count
    /// most bars have, the higher of a tie.
    pub(crate) fn unpin(&mut self, part: Counted) {
        if self.tapped(part).is_none() {
            return;
        }
        let count = match self.span(part) {
            Span::EachBar => {
                let bars: Vec<u8> = self.bar_ranges().map(|b| self.shown_in(part, &b)).collect();
                let most = |n: &u8| bars.iter().filter(|b| *b == n).count();
                let usual = bars.iter().max_by_key(|n| (most(n), **n));
                usual.copied().unwrap_or_default()
            }
            _ => self.shown(part).1,
        };
        *self.count_mut(part) = count.min(MAX_COUNT);
        *self.tapped_slot(part) = None;
    }

    /// Takes away every note between the 8ths - the 8th triplets, on the
    /// triplet grid - each as a tap would, so Edit's grid can be 8ths
    /// again. The crash plays on a bar's 1 and stays.
    pub fn clear_sixteenths(&mut self) {
        let eighth = self.grid().eighth();
        let between: Vec<(u32, Instrument)> = self
            .build()
            .hits()
            .iter()
            .filter(|h| h.instrument != Instrument::Crash && h.tick % eighth != 0)
            .map(|h| (h.tick, h.instrument))
            .collect();
        for (tick, instrument) in between {
            self.set_note(tick, instrument, None);
        }
    }

    /// The counts the menus show: each part playing, its count plus its
    /// pins; a part not playing, its own count.
    pub(crate) fn menu_counts(&self) -> MenuCounts {
        let own = |part: Counted| {
            let count = self.count(part);
            (count, count)
        };
        let ghosts = self.shown(Counted::Ghosts).1;
        let (generate, random) = match self.ghost_random.on() {
            true => (self.ghosts.count, ghosts),
            false => (ghosts, self.ghost_random_count),
        };
        let kicks = |part| match self.active(part) {
            true => self.shown(part),
            false => own(part),
        };
        MenuCounts {
            accents: self.shown(Counted::Accents),
            ghosts: generate,
            ghost_random: random,
            base_kicks: kicks(Counted::BaseKicks),
            extra_kicks: kicks(Counted::ExtraKicks),
            kick_random: kicks(Counted::Kicks).1,
        }
    }

    /// Whether `instrument` has notes set by hand outside its counts.
    pub(crate) fn edited(&self, instrument: Instrument) -> bool {
        self.taps.edits.iter().any(|e| e.instrument == instrument)
    }

    /// A press of a Random's buttons makes its part afresh.
    pub(crate) fn unpin_random(&mut self, part: RandomPart) {
        match part {
            RandomPart::HiHat => self.drop_edits(Instrument::HiHat),
            RandomPart::Accents => self.unpin(Counted::Accents),
            RandomPart::Ghosts => self.unpin(Counted::Ghosts),
            RandomPart::Kicks => {
                for part in [Counted::BaseKicks, Counted::ExtraKicks, Counted::Kicks] {
                    self.unpin(part);
                }
            }
        }
    }

    /// Takes away the snare's edits on the main hits' places - the feel
    /// about to move them.
    pub(crate) fn drop_main_hit_edits(&mut self) {
        let main = self.main_hits();
        self.taps
            .edits
            .retain(|e| e.instrument != Instrument::Snare || !main.contains(&e.tick));
    }

    /// Takes away every note set by hand, each part made afresh with the
    /// count its notes left - the grid about to change under them.
    pub(crate) fn drop_taps(&mut self) {
        for part in Counted::ALL {
            self.unpin(part);
        }
        self.taps.edits.clear();
    }

    /// Takes away one instrument's edits - its part made afresh.
    pub(crate) fn drop_edits(&mut self, instrument: Instrument) {
        self.taps.edits.retain(|e| e.instrument != instrument);
    }

    /// Fits the pins and edits counted from the pattern's start to
    /// `bars`: cut where it's shorter, the bars there before repeated
    /// into the bars added. Called before the new length is set.
    pub(crate) fn fit_taps(&mut self, bars: u8) {
        let (per_bar, from, to) = (self.per_bar(), u32::from(self.bars), u32::from(bars));
        for part in Counted::ALL {
            if self.span(part) != Span::Repeated
                && let Some(tapped) = self.tapped_slot(part)
            {
                tapped.fit(per_bar, from, to);
            }
        }
        fit(
            &mut self.taps.edits,
            per_bar,
            from,
            to,
            |e| e.tick,
            |e, tick| Some(Edit { tick, ..*e }),
        );
    }

    /// The pins a part's generator takes.
    pub(crate) fn pins(&self, part: Counted) -> Pins {
        self.tapped(part).map(Tapped::pins).unwrap_or_default()
    }

    /// Writes the edits and the kick pins over a built pattern: the
    /// moved snare of half or double time takes no pinned kick.
    pub(crate) fn lay_taps(&self, pattern: &mut Pattern) {
        for part in [Counted::BaseKicks, Counted::ExtraKicks, Counted::Kicks] {
            if !self.active(part) {
                continue;
            }
            for &tick in self.tapped(part).map(|t| t.on.as_slice()).unwrap_or(&[]) {
                if tick < pattern.len_ticks() {
                    let hit = Hit::new(tick, Instrument::Kick, HitKind::Normal);
                    pattern.set(hit).expect("checked against the length");
                }
            }
        }
        for e in &self.taps.edits {
            match e.kind {
                Some(kind) if e.tick < pattern.len_ticks() => {
                    let hit = Hit::new(e.tick, e.instrument, kind);
                    pattern.set(hit).expect("checked against the length");
                }
                _ => {
                    pattern.remove(e.tick, e.instrument);
                }
            }
        }
    }

    /// Every note a part plays now, as pins - those not pinned yet after
    /// its pins, so the latest still goes first; its count to zero.
    fn pin_all(&mut self, part: Counted, pattern: &Pattern) {
        let edited = |tick: u32, instrument| {
            self.taps
                .edits
                .iter()
                .any(|e| (e.tick, e.instrument) == (tick, instrument))
        };
        let main = self.main_hits();
        let mut placed: Vec<u32> = pattern
            .hits()
            .iter()
            .filter(|h| !edited(h.tick, h.instrument))
            .filter(|h| {
                self.owner(h.tick, h.instrument, h.kind, main.contains(&h.tick)) == Some(part)
            })
            .map(|h| self.pin_tick(part, h.tick))
            .collect();
        placed.sort_unstable();
        placed.dedup();
        let tapped = self.tapped_slot(part).get_or_insert_with(Tapped::default);
        placed.retain(|t| !tapped.on.contains(t));
        tapped.on.extend(placed);
        *self.count_mut(part) = 0;
    }

    /// The counted part a hit of `kind` at `tick` belongs to, if any.
    /// On a main hit's place the snare takes only an accent: a ghost or a
    /// normal hit there is an edit.
    fn owner(
        &self,
        tick: u32,
        instrument: Instrument,
        kind: HitKind,
        main: bool,
    ) -> Option<Counted> {
        match (instrument, kind) {
            (Instrument::Snare, HitKind::Accent) => Some(Counted::Accents),
            (Instrument::Snare, HitKind::Ghost) if !main => Some(Counted::Ghosts),
            (Instrument::Kick, _) if self.kick_random.on() => Some(Counted::Kicks),
            (Instrument::Kick, _) => {
                if self.grid().on_eighth(tick % self.per_bar()) {
                    Some(Counted::BaseKicks)
                } else {
                    Some(Counted::ExtraKicks)
                }
            }
            _ => None,
        }
    }

    /// Where `tick` is pinned: within a bar for a repeated part.
    fn pin_tick(&self, part: Counted, tick: u32) -> u32 {
        match self.span(part) {
            Span::Repeated => tick % self.per_bar(),
            _ => tick,
        }
    }

    fn span(&self, part: Counted) -> Span {
        match part {
            Counted::Accents if self.accent_random.on() => Span::EachBar,
            Counted::Ghosts if self.ghost_random.on() => Span::Pattern,
            Counted::Accents | Counted::Ghosts => Span::Repeated,
            Counted::BaseKicks | Counted::ExtraKicks => Span::EachBar,
            Counted::Kicks => Span::Pattern,
        }
    }

    /// Whether the part plays now: kick Random's or base and extra kicks.
    fn active(&self, part: Counted) -> bool {
        match part {
            Counted::Kicks => self.kick_random.on(),
            Counted::BaseKicks | Counted::ExtraKicks => !self.kick_random.on(),
            Counted::Accents | Counted::Ghosts => true,
        }
    }

    pub(crate) fn tapped(&self, part: Counted) -> Option<&Tapped> {
        let taps = &self.taps;
        match part {
            Counted::Accents => taps.accents.as_ref(),
            Counted::Ghosts => taps.ghosts.as_ref(),
            Counted::BaseKicks => taps.base_kicks.as_ref(),
            Counted::ExtraKicks => taps.extra_kicks.as_ref(),
            Counted::Kicks => taps.kicks.as_ref(),
        }
    }

    fn tapped_mut(&mut self, part: Counted) -> Option<&mut Tapped> {
        self.tapped_slot(part).as_mut()
    }

    fn tapped_slot(&mut self, part: Counted) -> &mut Option<Tapped> {
        let taps = &mut self.taps;
        match part {
            Counted::Accents => &mut taps.accents,
            Counted::Ghosts => &mut taps.ghosts,
            Counted::BaseKicks => &mut taps.base_kicks,
            Counted::ExtraKicks => &mut taps.extra_kicks,
            Counted::Kicks => &mut taps.kicks,
        }
    }

    /// The count the part's generator takes now.
    fn count(&self, part: Counted) -> u8 {
        match part {
            Counted::Accents => self.accents,
            Counted::Ghosts if self.ghost_random.on() => self.ghost_random_count,
            Counted::Ghosts => self.ghosts.count,
            Counted::BaseKicks => self.base_kicks,
            Counted::ExtraKicks => self.extra_kicks.count,
            Counted::Kicks => self.kick_random_count,
        }
    }

    fn count_mut(&mut self, part: Counted) -> &mut u8 {
        match part {
            Counted::Accents => &mut self.accents,
            Counted::Ghosts if self.ghost_random.on() => &mut self.ghost_random_count,
            Counted::Ghosts => &mut self.ghosts.count,
            Counted::BaseKicks => &mut self.base_kicks,
            Counted::ExtraKicks => &mut self.extra_kicks.count,
            Counted::Kicks => &mut self.kick_random_count,
        }
    }

    /// The feel's main hits, as ticks.
    fn main_hits(&self) -> Vec<u32> {
        main_hits(self.time, self.bars, self.grid(), self.feel)
    }

    /// Each bar's 1.
    fn bar_ones(&self) -> Vec<u32> {
        self.bar_ranges().map(|b| b.start).collect()
    }

    fn bar_ranges(&self) -> impl Iterator<Item = Range<u32>> + use<> {
        let per_bar = self.per_bar();
        (0..u32::from(self.bars)).map(move |b| b * per_bar..(b + 1) * per_bar)
    }

    fn per_bar(&self) -> u32 {
        self.time.ticks_per_bar()
    }

    fn len_ticks(&self) -> u32 {
        self.per_bar() * u32::from(self.bars)
    }
}

/// The snare's main hits under `feel`, as ticks.
fn main_hits(time: TimeSignature, bars: u8, grid: Grid, feel: Feel) -> Vec<u32> {
    let mut pattern = Pattern::new(time, bars)
        .expect("bars are kept in range")
        .with_grid(grid);
    snare(&mut pattern);
    snare_feel(&mut pattern, feel);
    pattern
        .hits_of(Instrument::Snare)
        .filter(|h| h.kind == HitKind::Normal)
        .map(|h| h.tick)
        .collect()
}

/// Fits things placed from the pattern's start, `from` bars long, to `to`
/// bars: those past the end go; the bars added repeat those before.
fn fit<T>(
    items: &mut Vec<T>,
    per_bar: u32,
    from: u32,
    to: u32,
    tick: impl Fn(&T) -> u32,
    moved: impl Fn(&T, u32) -> Option<T>,
) {
    items.retain(|i| tick(i) < to * per_bar);
    if to <= from {
        return;
    }
    let mut added = Vec::new();
    for bar in from..to {
        let source = bar % from;
        for item in items.iter() {
            let t = tick(item);
            if t / per_bar == source {
                added.extend(moved(item, bar * per_bar + t % per_bar));
            }
        }
    }
    items.extend(added);
}
