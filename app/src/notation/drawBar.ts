// Draws one bar with VexFlow at the width it is given, and reports where
// each tick sits so the count, the konnakol and the playhead line up with
// the notes. What to draw - values, dots, tuplets, rests - comes spelled
// from Rust (crates/dpg-session/src/notation.rs).

import {
  Beam,
  Dot,
  Formatter,
  Modifier,
  Parenthesis,
  Renderer,
  Stave,
  StaveNote,
  Stem,
  Tuplet,
  Voice,
  type RenderContext,
} from "vexflow/bravura";
import type { Instrument, NoteEvent, NoteGroup } from "../session";

/**
 * Notes are drawn this much larger than VexFlow's size, to read from a
 * stand - less when a bar is too busy for its width.
 */
const SCALE = 1.25;

/** Room left and right of the notes, in VexFlow units. */
const MARGIN = 16;

/** A stem's length up from the top note, in VexFlow units. */
const STEM = 35;

/** The accent mark over the stems: its gap above the beam, height, half its width. */
const ACCENT = { gap: 2, height: 6, half: 5 } as const;

/**
 * Room above the hi-hat's line, in VexFlow units: its stems and an accent
 * mark always - a tapped accent moves nothing - then the crash and the
 * triplet brackets, where the groove has them.
 */
const ABOVE = STEM + ACCENT.gap + ACCENT.height + 3;

/** A triplet bracket and its number, over the accent marks. */
const BRACKET = 18;

/** Room under the kick's line, at least, in VexFlow units. */
const BELOW = 11;

/** The smallest square, where a short landscape screen leaves no more. */
const LEAST_SQUARE = 16;

/** Each instrument's place, lowest first, and its notehead. */
const KEYS: [Instrument, string][] = [
  ["kick", "f/4"],
  ["snare", "c/5"],
  ["hiHat", "g/5/x2"],
  ["crash", "a/5/d2"],
];

/**
 * The drums with a square in the Notes grid, and the staff line of each,
 * from the top line down: two staff spaces apart, a square each.
 */
const ROWS = { hiHat: -0.5, snare: 1.5, kick: 3.5 } as const;

/** What the groove has above the hi-hat, the same in every bar. */
export interface Headroom {
  crash: boolean;
  brackets: boolean;
}

/** Where one bar's notes landed, in CSS pixels from the bar's left edge. */
export interface BarLayout {
  /** Where `tick` (from the pattern's start) falls in this bar. */
  xAt(tick: number): number;
  /** Each note's centre, by its tick. */
  notes: { tick: number; x: number; event: NoteEvent }[];
  /** A column's width, and so a square's side. */
  square: number;
  /** How many columns. */
  columns: number;
  /** Each drum's line, from the drawing's top. */
  rows: Record<keyof typeof ROWS, number>;
}

function color(name: string): string {
  return getComputedStyle(document.documentElement).getPropertyValue(name).trim();
}

function staveNote(
  event: NoteEvent,
  colors: Record<Instrument, string>,
  ink: string,
): StaveNote {
  // VexFlow draws stems and flags black whatever the context says: black
  // on this background hides them and cuts into the noteheads.
  const style = { fillStyle: ink, strokeStyle: ink };
  if (event.rest) {
    const rest = new StaveNote({
      keys: ["b/4"],
      duration: `${event.value}r`,
      dots: event.dots,
    });
    rest.setStyle(style);
    if (event.dots > 0) Dot.buildAndAttach([rest], { all: true });
    return rest;
  }
  const keys = KEYS.filter(([instrument]) =>
    event.hits.some((h) => h.instrument === instrument),
  );
  const note = new StaveNote({
    keys: keys.map(([, key]) => key),
    duration: `${event.value}`,
    dots: event.dots,
    stemDirection: Stem.UP,
  });
  note.setStyle(style);
  keys.forEach(([instrument], i) => {
    const c = colors[instrument];
    note.setKeyStyle(i, { fillStyle: c, strokeStyle: c });
    const hit = event.hits.find((h) => h.instrument === instrument);
    if (hit?.kind === "ghost") {
      note.addModifier(new Parenthesis(Modifier.Position.LEFT), i);
      note.addModifier(new Parenthesis(Modifier.Position.RIGHT), i);
    }
  });
  if (event.dots > 0) Dot.buildAndAttach([note], { all: true });
  return note;
}

/**
 * The accent mark, just over the stem's tip: VexFlow's own sits a staff
 * space above it, and the staff's spaces here are a square's half. In the
 * accented instrument's colour, not the lowest notehead's: a hi-hat accent
 * over a kick stays cyan.
 */
function drawAccent(
  ctx: RenderContext,
  note: StaveNote,
  event: NoteEvent,
  colors: Record<Instrument, string>,
) {
  const hit = event.hits.find((h) => h.kind === "accent");
  if (event.rest || !hit) return;
  const x = (note.getNoteHeadBeginX() + note.getNoteHeadEndX()) / 2;
  const y = note.getStemExtents().topY - ACCENT.gap;
  const { half, height } = ACCENT;
  ctx.save();
  ctx.setStrokeStyle(colors[hit.instrument]);
  ctx.setLineWidth(1.6);
  ctx.beginPath();
  ctx.moveTo(x - half, y - height);
  ctx.lineTo(x + half, y - height / 2);
  ctx.lineTo(x - half, y);
  ctx.stroke();
  ctx.restore();
}

/** Beams each run of notes shorter than a quarter; a rest ends a run. */
function beams(notes: StaveNote[], events: NoteEvent[]): Beam[] {
  const out: Beam[] = [];
  let run: StaveNote[] = [];
  const close = () => {
    if (run.length > 1) out.push(new Beam(run));
    run = [];
  };
  events.forEach((event, i) => {
    if (event.rest || event.value < 8) close();
    else run.push(notes[i]);
  });
  close();
  return out;
}

/**
 * Draws `groups` - one bar, starting at `start` - into `host`, at most
 * `width` CSS pixels wide and `height` tall, replacing what was there.
 * Every note sits in the middle of its column, a column a `step` of ticks,
 * and the drums' lines are a column's width apart: the Notes grid's
 * squares, whether it's shown or not, so turning it on moves nothing.
 */
export function drawBar(
  host: HTMLElement,
  groups: NoteGroup[],
  start: number,
  ticksPerBar: number,
  ticksPerBeat: number,
  width: number,
  height: number,
  step: number,
  headroom: Headroom,
): BarLayout {
  host.replaceChildren();
  const colors: Record<Instrument, string> = {
    crash: color("--crash"),
    hiHat: color("--hi-hat"),
    snare: color("--snare"),
    kick: color("--kick"),
  };
  const ink = color("--text");

  const notes: StaveNote[] = [];
  const events: NoteEvent[] = [];
  const allBeams: Beam[] = [];
  const tuplets: Tuplet[] = [];
  for (const group of groups) {
    const own = group.events.map((e) => staveNote(e, colors, ink));
    notes.push(...own);
    events.push(...group.events);
    allBeams.push(...beams(own, group.events));
    if (group.tuplet) {
      tuplets.push(
        new Tuplet(own, {
          numNotes: group.tuplet.notes,
          notesOccupied: group.tuplet.occupied,
          ratioed: false,
          bracketed: true,
          yOffset: -(ACCENT.gap + ACCENT.height),
        }),
      );
    }
  }
  const voice = new Voice({
    numBeats: ticksPerBar / ticksPerBeat,
    // A quarter a beat: the app plays 4/4 only. Another time signature
    // would send its beat's value with the notation.
    beatValue: 4,
  }).setMode(Voice.Mode.SOFT);
  voice.addTickables(notes);
  const formatter = new Formatter().joinVoices([voice]);

  // Smaller rather than cut off: 24 notes a bar need the room. In
  // landscape the bar fits the height it is given, its squares smaller.
  const least = formatter.preCalculateMinTotalWidth([voice]) + 3 * MARGIN;
  const scale = Math.min(SCALE, width / least);
  const columns = ticksPerBar / step;
  const above = ABOVE + (headroom.brackets ? BRACKET : 0);
  // The crash's line is a quarter square over the hi-hat's.
  const tall = (height - (above + BELOW) * scale) / (headroom.crash ? 2.75 : 2.5);
  const square = Math.max(LEAST_SQUARE, Math.min(width / columns, tall));

  // A staff space is half a square. The top line is half a space under
  // the hi-hat's, and that sits `above` from the top - and the crash's
  // half a space higher still.
  const space = square / 2 / scale;
  const top = above + (headroom.crash ? space / 2 : 0) + space / 2;
  const units = top + ROWS.kick * space + Math.max(BELOW, space);

  const renderer = new Renderer(host as HTMLDivElement, Renderer.Backends.SVG);
  renderer.resize(width, units * scale);
  const ctx = renderer.getContext();
  ctx.scale(scale, scale);
  ctx.setFillStyle(ink);
  ctx.setStrokeStyle(ink);

  const stave = new Stave(0, top, (columns * square) / scale, {
    leftBar: false,
    rightBar: false,
    spacingBetweenLinesPx: space,
    spaceAboveStaffLn: 0,
  });
  stave.setContext(ctx);
  formatter.format([voice], stave.getNoteEndX() - stave.getNoteStartX() - MARGIN);
  // Every note to the middle of its column: one voice, so each tick has a
  // context of its own, and the beams follow the notes.
  const column = square / scale;
  notes.forEach((note, i) => {
    note.setStave(stave);
    const middle = ((events[i].tick - start) / step + 0.5) * column;
    const now = (note.getNoteHeadBeginX() + note.getNoteHeadEndX()) / 2;
    const context = note.getTickContext();
    context.setX(context.getX() + middle - now);
  });
  voice.draw(ctx, stave);
  allBeams.forEach((b) => b.setContext(ctx).draw());
  notes.forEach((note, i) => drawAccent(ctx, note, events[i], colors));
  tuplets.forEach((t) => t.setContext(ctx).draw());

  const placed = notes.map((note, i) => ({
    tick: events[i].tick,
    x: ((note.getNoteHeadBeginX() + note.getNoteHeadEndX()) / 2) * scale,
    event: events[i],
  }));
  // The bar ends where its last column does.
  const end = { tick: start + ticksPerBar, x: columns * square };
  const points = [...placed, end];

  return {
    xAt(tick: number) {
      if (points.length === 1 || tick <= points[0].tick) return points[0].x;
      for (let i = 1; i < points.length; i++) {
        const [a, b] = [points[i - 1], points[i]];
        if (tick <= b.tick) {
          return a.x + ((tick - a.tick) / (b.tick - a.tick)) * (b.x - a.x);
        }
      }
      return end.x;
    },
    notes: placed,
    square,
    columns,
    rows: {
      hiHat: stave.getYForLine(ROWS.hiHat) * scale,
      snare: stave.getYForLine(ROWS.snare) * scale,
      kick: stave.getYForLine(ROWS.kick) * scale,
    },
  };
}
