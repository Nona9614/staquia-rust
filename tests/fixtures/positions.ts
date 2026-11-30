/** `positions.tsv`: random strings, digits and operations on every system. */
import { Digits } from "../../../javascript/src/export.js";
import type { IPosition, IPositionResult } from "../../../javascript/src/export.js";
import { SYSTEMS, random, integer, pick, encode, usable } from "./shared.ts";

/** Records the position operations, one line each. */
export function recordPositions(): string[] {
  const positions: string[] = [];
  SYSTEMS.forEach(({ create, characters, ln, lz }, s) => {
    const system = create();
    const lmax = ln + lz;
    const base = characters.length;
    const zero = characters[0]!;
    const first = characters[1]!;
    const last = characters[base - 1]!;
    const character = (digit: number) => characters[digit]!;
    const record = (operation: string, a: string, b: string, result: IPositionResult) => {
      positions.push([s, operation, a, b, encode(result)].join("\t"));
      const position = usable(result);
      if (position) pool.push(position);
    };
    const pool: IPosition[] = [];
    const start = system.start();
    record("start", "", "", start);

    // Forge: valid strings of every length (also too long ones) and some invalid characters
    for (let i = 0; i < 250; i++) {
      const length = integer(lmax + 3);
      let string = "";
      for (let k = 0; k < length; k++) {
        const r = random();
        if (r < 0.02) string += "~";
        else if (r < 0.15) string += zero;
        else if (r < 0.25) string += pick([first, last, character(Math.ceil(base / 2))]);
        else string += character(1 + integer(base - 1));
      }
      record("forge", string, "", system.forge(string));
    }
    // The edges of N
    record("forge", last.repeat(ln), "", system.forge(last.repeat(ln)));
    record("forge", zero.repeat(ln), "", system.forge(zero.repeat(ln)));

    // Next and previous of random positions, also chained
    for (let i = 0; i < 300; i++) {
      let reference = pick(pool);
      const steps = 1 + integer(4);
      for (let k = 0; k < steps; k++) {
        const operation = random() < 0.5 ? "next" : "previous";
        const result = operation === "next" ? system.next(reference) : system.previous(reference);
        record(operation, reference.toString(), "", result);
        const next = usable(result);
        if (!next) break;
        reference = next;
      }
    }
    record("next", last.repeat(ln), "", system.next(system.forge(last.repeat(ln))));
    record("previous", zero.repeat(ln), "", system.previous(system.forge(zero.repeat(ln))));

    // Core of random pairs, also equal and swapped ones
    for (let i = 0; i < 500; i++) {
      const a = pick(pool);
      const b = random() < 0.03 ? a : pick(pool);
      record("core", a.toString(), b.toString(), system.core(a, b));
    }
    // Moving again and again into the same gap until it is exhausted
    for (let i = 0; i < 40; i++) {
      let a = pick(pool);
      let b = random() < 0.5 ? usable(system.next(a)) ?? pick(pool) : pick(pool);
      for (let k = 0; k < 40; k++) {
        const result = system.core(a, b);
        record("core", a.toString(), b.toString(), result);
        const c = usable(result);
        if (!c) break;
        if (random() < 0.5) a = c;
        else b = c;
      }
    }

    // From digits: positions rebuilt from their digits, and random numbers
    for (let i = 0; i < 150; i++) {
      let digits: number[];
      if (random() < 0.5) {
        const position = pick(pool);
        const number = position.digits();
        digits = [];
        for (let k = number.upperBound; k >= number.lowerBound; k--) digits.push(number.get(k));
      } else {
        const length = 1 + integer(lmax + 1);
        digits = Array.from({ length }, () => integer(base));
      }
      const number = new Digits();
      number._map = new Map();
      number.lowerBound = 0;
      number.upperBound = digits.length - 1;
      digits.forEach((digit, k) => number.set(digits.length - 1 - k, digit));
      record("from", digits.join(","), "", system.from(number));
    }

    // Positions of another system can't be mixed
    const other = SYSTEMS[(s + 1) % SYSTEMS.length]!.create();
    const foreign = other.start();
    if (foreign.ok) {
      record("mismatch", pick(pool).toString(), String((s + 1) % SYSTEMS.length), system.core(pick(pool), foreign.value));
    }
  });
  return positions;
}
