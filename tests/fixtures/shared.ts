/** The systems, the seeded random generator and the encoders shared by every fixture. */
import Staquia, { InvalidCharacterError, OverflowError, SystemMismatchError, ThresholdReachedError } from "../../../javascript/src/export.js";
import type { IPosition, IPositionResult, LexicalError } from "../../../javascript/src/export.js";

/** A system and its characters (the zero followed by every digit), to write random strings and digits. */
export interface FixtureSystem {
  create: () => Staquia;
  characters: string;
  ln: number;
  lz: number;
}

/** A system of a range from `first` to `last`. */
export const range = (zero: string, first: string, last: string, ln: number, lz: number, factor: number): FixtureSystem => {
  let characters = zero;
  for (let code = first.charCodeAt(0); code <= last.charCodeAt(0); code++) characters += String.fromCharCode(code);
  return { create: () => Staquia.create(zero, first, last, ln, lz, factor).expect("a fixture system"), characters, ln, lz };
};

/** A system of a set of characters. */
export const set = (characters: string, ln: number, lz: number, create: () => Staquia): FixtureSystem => ({ create, characters, ln, lz });

/** The systems, the Rust test creates the same ones by index. */
export const SYSTEMS: FixtureSystem[] = [
  range("!", "a", "z", 5, 15, 0.15),
  range("!", "a", "z", 4, 12, 0.15),
  range("!", "°", "ұ", 5, 15, 0.15),
  range("!", "a", "z", 2, 3, 0.15),
  range("0", "1", "9", 3, 6, 0.3),
  range("!", "a", "c", 3, 8, 0.1),
  range("!", "a", "z", 1, 31, 0),
  // The presets with sets, and a short custom set so its edges and threshold are reached
  set("!#$%&()*+,-./0123456789:;<=>?@ABCDEFGHIJKLMNOPQRSTUVWXYZ[]^_abcdefghijklmnopqrstuvwxyz{|}~", 5, 20, () => Staquia.ascii({ noise: "off" }).expect("the ascii preset")),
  set("-0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ_abcdefghijklmnopqrstuvwxyz", 5, 20, () => Staquia.urlSafe({ noise: "off" }).expect("the url safe preset")),
  set("0123456789abcdefghijklmnopqrstuvwxyz", 5, 20, () => Staquia.base36({ noise: "off" }).expect("the base 36 preset")),
  set("0bcdfghjklmnpqrstvwxyz", 3, 8, () => Staquia.fromCharacters("0bcdfghjklmnpqrstvwxyz", 3, 8, 0.1).expect("a fixture system")),
];

/** A seeded random generator (mulberry32), so the fixtures are reproducible. */
export const random = (() => {
  let seed = 0x5ea9c1a;
  return () => {
    seed |= 0;
    seed = (seed + 0x6d2b79f5) | 0;
    let t = Math.imul(seed ^ (seed >>> 15), 1 | seed);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
})();
export const integer = (max: number) => Math.floor(random() * max);
export const pick = <T>(array: T[]) => array[integer(array.length)]!;

/** Encodes a result: the position string, or the kind of error. */
export const encode = (result: IPositionResult): string => {
  if (result.ok) return result.value.toString();
  const error = result.error;
  if (error instanceof ThresholdReachedError) return `!threshold:${error.position.toString()}`;
  if (error instanceof OverflowError) return "!overflow";
  if (error instanceof InvalidCharacterError) return `!invalid:${error.index}`;
  if (error instanceof SystemMismatchError) return "!mismatch";
  throw new Error(`Unknown error ${error}`);
};

/** The position of a result, also when it reached the threshold (it is still valid). */
export const usable = (result: IPositionResult): IPosition | undefined => {
  if (result.ok) return result.value;
  if (result.error instanceof ThresholdReachedError) return result.error.position;
  return undefined;
};

export interface Task {
  id: number;
  position: string;
}

export const kind = (error: LexicalError) => error.type;
