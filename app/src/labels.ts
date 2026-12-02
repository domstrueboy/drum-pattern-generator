// Every label on the screen, in each language: the one Settings chose,
// or the phone's. Reading a label during render follows a change of
// language at once.

import { shallowRef } from "vue";
import type { Theme } from "./look";
import type {
  ClickSound,
  Crash,
  DrumInstrument,
  Feel,
  HiHatAccents,
  Language,
  Preset,
  Pulse,
  Subdivision,
} from "./session";

export interface Labels {
  bars: string;
  stacked: string;
  scrolled: string;
  barSkip: string;
  metronome: string;
  bpm: string;
  less: string;
  more: string;
  muchLess: string;
  muchMore: string;
  clickSounds: Record<ClickSound, string>;
  subdivisions: Record<Subdivision, string>;
  theme: string;
  sound: string;
  grooves: string;
  settings: string;
  tapTempo: string;
  start: string;
  stop: string;
  drums: string;
  instruments: Record<DrumInstrument, string>;
  solo: string;
  mute: string;
  notation: string;
  kit: string;
  /** Rust writes the count's "и" and konnakol's "т" and "к"; how this language writes them. */
  letters: Record<string, string>;
  /** The triplet mark in the note-value row: 8t. */
  triplet: string;
  back: string;
  presets: Record<Preset, string>;
  kits: string;
  myKits: string;
  newKit: string;
  edit: string;
  delete: string;
  /** Delete's second press, to be sure. */
  deleteSure: string;
  name: string;
  normalSample: string;
  ghostSample: string;
  pickFile: string;
  removeFile: string;
  /** The preset playing where the kit has no file. */
  fill: string;
  save: string;
  cancel: string;
  kitErrors: {
    load: (instrument: string, detail: string) => string;
    needsNormal: string;
    noName: string;
    storage: (detail: string) => string;
  };
  myGrooves: string;
  open: string;
  groovesErrors: { noName: string; storage: (detail: string) => string };
  screenOff: string;
  /** What Play with the screen off does, on and off. */
  screenOffHint: { on: string; off: string };
  on: string;
  language: string;
  /** Each language in itself, so it's found whatever the screen reads. */
  languages: Record<Language, string>;
  holdRotation: string;
  freeRotation: string;
  fewer: string;
  plenty: string;
  themeRows: { dark: string; light: string };
  themes: Record<Theme, string>;
  crash: string;
  crashNever: string;
  crashOnce: string;
  /** "Every 4 bars" and on, from the bar count. */
  crashEvery: (bars: number) => string;
  invert: string;
  off: string;
  pulse: string;
  pulses: Record<Pulse, string>;
  random: string;
  previousVariant: string;
  nextVariant: string;
  /** The ghost notes Random frame's caption. */
  wholePattern: string;
  density: string;
  feel: string;
  feels: Record<Feel, string>;
  accents: string;
  /** The snare's accents: hits added on top of the time feel's. */
  extraAccents: string;
  hiHatAccents: Record<HiHatAccents, string>;
  none: string;
  ghosts: string;
  generate: string;
  difficulty: string;
  baseKicks: string;
  extraKicks: string;
}

const en: Labels = {
  bars: "Bars",
  stacked: "Stacked",
  scrolled: "Scrolled",
  barSkip: "Bar skip",
  metronome: "Metronome",
  bpm: "BPM",
  less: "Slower",
  more: "Faster",
  muchLess: "5 slower",
  muchMore: "5 faster",
  clickSounds: {
    click: "Click",
    ableton: "Ableton",
    cowbell: "Cowbell",
    clave: "Clave",
    bongo: "Bongo",
    electronic: "Electronic",
  },
  subdivisions: { "4": "4", "8": "8", "8t": "8t", "16": "16" },
  theme: "Theme",
  sound: "Sound",
  grooves: "Grooves",
  settings: "Settings",
  tapTempo: "Tap tempo",
  start: "Start",
  stop: "Stop",
  drums: "Drums",
  instruments: { hiHat: "Hi-hat", snare: "Snare", kick: "Kick" },
  solo: "Solo",
  mute: "Mute",
  notation: "Notation",
  kit: "Kit",
  letters: { "и": "&", "т": "t", "к": "k" },
  triplet: "t",
  back: "Back",
  presets: { rock: "Rock", hipHop: "Hip-hop", electro: "Electro", jazz: "Jazz", metal: "Metal" },
  kits: "Kit",
  myKits: "My kits",
  newKit: "New kit",
  edit: "Edit",
  delete: "Delete",
  deleteSure: "Delete?",
  name: "Name",
  normalSample: "Normal",
  ghostSample: "Ghost",
  pickFile: "Pick a file",
  removeFile: "Remove the file",
  fill: "Where there's no file",
  save: "Save",
  cancel: "Cancel",
  kitErrors: {
    load: (instrument, detail) => `${instrument}: the file didn't load - ${detail}`,
    needsNormal: "Pick a normal sample first",
    noName: "Give the kit a name",
    storage: (detail) => `The kit couldn't be saved or read - ${detail}`,
  },
  myGrooves: "My grooves",
  open: "Open",
  groovesErrors: {
    noName: "Give the groove a name",
    storage: (detail) => `The groove couldn't be saved, opened or deleted - ${detail}`,
  },
  screenOff: "Play with the screen off",
  screenOffHint: {
    on: "Keeps playing when the phone locks or another app opens",
    off: "Stops when the phone locks or another app opens",
  },
  on: "On",
  language: "Language",
  languages: { phone: "As the phone", english: "English", russian: "Русский" },
  holdRotation: "Hold the screen this way up",
  freeRotation: "Let the screen turn",
  fewer: "Fewer",
  plenty: "More",
  themeRows: { dark: "Dark", light: "Light" },
  themes: {
    black: "Black",
    navy: "Navy",
    plum: "Plum",
    green: "Green",
    white: "White",
    cream: "Cream",
    rose: "Rose",
    sky: "Sky",
  },
  crash: "Crash",
  crashNever: "Never",
  crashOnce: "Once at the start",
  crashEvery: (bars) => `Every ${bars} bars`,
  invert: "Invert",
  off: "Off",
  pulse: "Pulse",
  pulses: { "4": "4", "8": "8", "16": "16", "4t": "4t", "8t": "8t", "16t": "16t", "4.": "4.", "8.": "8." },
  random: "Random",
  previousVariant: "The variant before",
  nextVariant: "The variant after",
  wholePattern: "Random, over the whole pattern",
  density: "Density",
  feel: "Time feel",
  feels: { basic: "Basic", half: "Half time", double: "Double time" },
  accents: "Accents",
  extraAccents: "Extra accents",
  hiHatAccents: { off: "Off", beats: "On the beats", offbeats: "On the &" },
  none: "None",
  ghosts: "Ghost notes",
  generate: "Generate",
  difficulty: "Difficulty",
  baseKicks: "Base kicks (8ths)",
  extraKicks: "Extra kicks (16ths)",
};

const ru: Labels = {
  bars: "Такты",
  stacked: "Друг под другом",
  scrolled: "В ряд",
  barSkip: "Пропуск такта",
  metronome: "Метроном",
  bpm: "BPM",
  less: "Медленнее",
  more: "Быстрее",
  muchLess: "Медленнее на 5",
  muchMore: "Быстрее на 5",
  clickSounds: {
    click: "Клик",
    ableton: "Ableton",
    cowbell: "Ковбелл",
    clave: "Клава",
    bongo: "Бонго",
    electronic: "Электро",
  },
  subdivisions: { "4": "4", "8": "8", "8t": "8т", "16": "16" },
  theme: "Тема",
  sound: "Звук",
  grooves: "Грувы",
  settings: "Настройки",
  tapTempo: "Tap tempo",
  start: "Старт",
  stop: "Стоп",
  drums: "Ударные",
  instruments: { hiHat: "Хай-хет", snare: "Малый", kick: "Бочка" },
  solo: "Соло",
  mute: "Заглушить",
  notation: "Нотация",
  kit: "Установка",
  letters: {},
  triplet: "т",
  back: "Назад",
  presets: { rock: "Рок", hipHop: "Хип-хоп", electro: "Электро", jazz: "Джаз", metal: "Метал" },
  kits: "Установка",
  myKits: "Мои установки",
  newKit: "Новая установка",
  edit: "Изменить",
  delete: "Удалить",
  deleteSure: "Удалить?",
  name: "Название",
  normalSample: "Обычный",
  ghostSample: "Призрачный",
  pickFile: "Выбрать файл",
  removeFile: "Убрать файл",
  fill: "Где нет файла",
  save: "Сохранить",
  cancel: "Отмена",
  kitErrors: {
    load: (instrument, detail) => `${instrument}: файл не загрузился - ${detail}`,
    needsNormal: "Сначала выберите обычный сэмпл",
    noName: "Дайте установке название",
    storage: (detail) => `Установку не удалось сохранить или прочитать - ${detail}`,
  },
  myGrooves: "Мои грувы",
  open: "Открыть",
  groovesErrors: {
    noName: "Дайте груву название",
    storage: (detail) => `Грув не удалось сохранить, открыть или удалить - ${detail}`,
  },
  screenOff: "Играть с выключенным экраном",
  screenOffHint: {
    on: "Играет, когда телефон заблокирован или открыто другое приложение",
    off: "Останавливается, когда телефон заблокирован или открыто другое приложение",
  },
  on: "Вкл.",
  language: "Язык",
  languages: { phone: "Как в телефоне", english: "English", russian: "Русский" },
  holdRotation: "Зафиксировать поворот",
  freeRotation: "Разрешить поворот",
  fewer: "Меньше",
  plenty: "Больше",
  themeRows: { dark: "Тёмные", light: "Светлые" },
  themes: {
    black: "Чёрная",
    navy: "Синяя",
    plum: "Сливовая",
    green: "Зелёная",
    white: "Белая",
    cream: "Кремовая",
    rose: "Розовая",
    sky: "Голубая",
  },
  crash: "Крэш",
  crashNever: "Никогда",
  crashOnce: "Один раз в начале",
  crashEvery: (bars) =>
    bars === 4 ? "Каждый квадрат" : `Каждые ${bars / 4} квадрата`,
  invert: "Наоборот",
  off: "Выкл.",
  pulse: "Пульсация",
  pulses: { "4": "4", "8": "8", "16": "16", "4t": "4т", "8t": "8т", "16t": "16т", "4.": "4.", "8.": "8." },
  random: "Случайно",
  previousVariant: "Предыдущий вариант",
  nextVariant: "Следующий вариант",
  wholePattern: "Случайно, на весь паттерн",
  density: "Плотность",
  feel: "Время",
  feels: { basic: "Базовый", half: "Халф-тайм", double: "Дабл-тайм" },
  accents: "Акценты",
  extraAccents: "Доп. акценты",
  hiHatAccents: { off: "Выкл.", beats: "На доли", offbeats: "На «и»" },
  none: "Нет",
  ghosts: "Призрачные ноты",
  generate: "Сгенерировать",
  difficulty: "Сложность",
  baseKicks: "Основные бочки (8-ые)",
  extraKicks: "Доп. бочки (16-ые)",
};

const phone: Labels = navigator.language.toLowerCase().startsWith("ru") ? ru : en;
const chosen = shallowRef<Labels>(phone);

/** Each label read from the language chosen now. */
const labels = new Proxy({} as Labels, {
  get: (_, key) => chosen.value[key as keyof Labels],
});

/** Switches every label to Settings' language. */
export function setLanguage(language: Language) {
  chosen.value = language === "english" ? en : language === "russian" ? ru : phone;
  document.documentElement.lang = chosen.value === ru ? "ru" : "en";
}

/** The labels in the screen's language. */
export function useLabels(): Labels {
  return labels;
}

/** Where the crash plays, as its menu names it. */
export function crashLabel(rule: Crash): string {
  if (rule === "never") return labels.crashNever;
  if (rule === "once") return labels.crashOnce;
  return labels.crashEvery(rule.every);
}
