/**
 * Generates the cross-language fixtures: random operations run with the JavaScript library (the reference),
 * written with their results so the Rust tests can assert the same strings.
 *
 * Run it from the `javascript/` folder (it uses its `tsx`):
 *
 *   node_modules/.bin/tsx ../rust/tests/fixtures/generate.ts
 *
 * Outputs (tab separated, one operation per line):
 * - `positions.tsv`: `system  operation  argument1  argument2  expected`
 * - `list.tsv`:      `system  scenario  operation  arguments  result  state`
 */
import { writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import Staquia, {
  Digits,
  InvalidCharacterError,
  LexicalList,
  OverflowError,
  SystemMismatchError,
  ThresholdReachedError,
  CollisionRiskError,
} from "../../../javascript/src/export.js";
import type { IPosition, IPositionResult, IStaquiaOptions, LexicalError } from "../../../javascript/src/export.js";

const here = dirname(fileURLToPath(import.meta.url));

/** A system and its characters (the zero followed by every digit), to write random strings and digits. */
interface FixtureSystem {
  create: () => Staquia;
  characters: string;
  ln: number;
  lz: number;
}

/** A system of a range from `first` to `last`. */
const range = (zero: string, first: string, last: string, ln: number, lz: number, factor: number): FixtureSystem => {
  let characters = zero;
  for (let code = first.charCodeAt(0); code <= last.charCodeAt(0); code++) characters += String.fromCharCode(code);
  return { create: () => Staquia.create(zero, first, last, ln, lz, factor), characters, ln, lz };
};

/** A system of a set of characters. */
const set = (characters: string, ln: number, lz: number, create: () => Staquia): FixtureSystem => ({ create, characters, ln, lz });

/** The systems, the Rust test creates the same ones by index. */
const SYSTEMS: FixtureSystem[] = [
  range("!", "a", "z", 5, 15, 0.15),
  range("!", "a", "z", 4, 12, 0.15),
  range("!", "°", "ұ", 5, 15, 0.15),
  range("!", "a", "z", 2, 3, 0.15),
  range("0", "1", "9", 3, 6, 0.3),
  range("!", "a", "c", 3, 8, 0.1),
  range("!", "a", "z", 1, 31, 0),
  // The presets with sets, and a short custom set so its edges and threshold are reached
  set("!#$%&()*+,-./0123456789:;<=>?@ABCDEFGHIJKLMNOPQRSTUVWXYZ[]^_abcdefghijklmnopqrstuvwxyz{|}~", 5, 15, () => Staquia.ascii()),
  set("-0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ_abcdefghijklmnopqrstuvwxyz", 5, 15, () => Staquia.urlSafe()),
  set("0123456789abcdefghijklmnopqrstuvwxyz", 5, 15, () => Staquia.base36()),
  set("0bcdfghjklmnpqrstvwxyz", 3, 8, () => Staquia.fromCharacters("0bcdfghjklmnpqrstvwxyz", 3, 8, 0.1)),
];

/** A seeded random generator (mulberry32), so the fixtures are reproducible. */
const random = (() => {
  let seed = 0x5ea9c1a;
  return () => {
    seed |= 0;
    seed = (seed + 0x6d2b79f5) | 0;
    let t = Math.imul(seed ^ (seed >>> 15), 1 | seed);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
})();
const integer = (max: number) => Math.floor(random() * max);
const pick = <T>(array: T[]) => array[integer(array.length)]!;

/** Encodes a result: the position string, or the kind of error. */
const encode = (result: IPositionResult): string => {
  if (result.ok) return result.value.toString();
  const error = result.error;
  if (error instanceof ThresholdReachedError) return `!threshold:${error.position.toString()}`;
  if (error instanceof OverflowError) return "!overflow";
  if (error instanceof InvalidCharacterError) return `!invalid:${error.index}`;
  if (error instanceof SystemMismatchError) return "!mismatch";
  throw new Error(`Unknown error ${error}`);
};

/** The position of a result, also when it reached the threshold (it is still valid). */
const usable = (result: IPositionResult): IPosition | undefined => {
  if (result.ok) return result.value;
  if (result.error instanceof ThresholdReachedError) return result.error.position;
  return undefined;
};

const positions: string[] = [];
const lists: string[] = [];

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

// Lists: random operations, the list state written after each one
interface Task {
  id: number;
  position: string;
}
const kind = (error: LexicalError) => error.type;
for (const s of [0, 3, 5, 8, 10]) {
  const system = SYSTEMS[s]!.create();
  for (let scenario = 0; scenario < 6; scenario++) {
    const list = new LexicalList<number, Task>(system);
    let counter = 1;
    const state = () => {
      const array = list.toArray();
      if (!array.ok) throw array.error;
      return array.value.map((item) => `${item.id}=${item.position.toString()}`).join(",");
    };
    const ids = () => {
      const array = list.toArray();
      if (!array.ok) throw array.error;
      return array.value.map((item) => item.id);
    };
    const write = (operation: string, args: string, result: string) => {
      lists.push([s, scenario, operation, args, result, state()].join("\t"));
    };
    for (let step = 0; step < 220; step++) {
      const r = random();
      const current = ids();
      if (r < 0.25 || current.length < 2) {
        const id = random() < 0.05 && current.length ? pick(current) : counter++;
        const result = list.push({ id, position: "" });
        write("push", String(id), result.ok ? "ok" : `err:${kind(result.error)}`);
      } else if (r < 0.37) {
        const id = random() < 0.05 ? pick(current) : counter++;
        const result = list.unshift({ id, position: "" });
        write("unshift", String(id), result.ok ? "ok" : `err:${kind(result.error)}`);
      } else if (r < 0.45) {
        const id = random() < 0.1 ? 100000 : pick(current);
        const result = list.delete(id);
        write("delete", String(id), result.ok ? "ok" : `err:${kind(result.error)}`);
      } else if (r < 0.85) {
        const id = pick(current);
        const rest = current.filter((x) => x !== id);
        let previous: number | undefined;
        let next: number | undefined;
        if (random() < 0.9) {
          // A valid place, often the same gap to exhaust it
          const index = random() < 0.4 ? Math.min(1, rest.length) : integer(rest.length + 1);
          previous = rest[index - 1];
          next = rest[index];
        } else {
          previous = random() < 0.8 ? pick(current) : undefined;
          next = random() < 0.8 ? pick(current) : undefined;
        }
        const result = list.move(id, previous, next);
        write("move", [id, previous ?? "", next ?? ""].join(","), result.ok ? "ok" : `err:${kind(result.error)}`);
      } else if (r < 0.9) {
        const result = list.sort((a, b) => (a.position.less(b.position) ? -1 : 1));
        if (!result.ok) break;
        const affected = result.value[0].map((item) => item.id).sort((a, b) => a - b);
        write("rebalance", "", `ok:${affected.join(",")}`);
      } else {
        // The stored rows, shuffled and partly broken
        const rows: Task[] = current.map((id) => ({ id, position: list.find(id)!.position.toString() }));
        const untrusted = random() < 0.75;
        if (untrusted) {
          for (let k = rows.length - 1; k > 0; k--) {
            const j = integer(k + 1);
            [rows[k], rows[j]] = [rows[j]!, rows[k]!];
          }
          for (const row of rows) {
            const x = random();
            if (x < 0.1) row.position = "";
            else if (x < 0.15) row.position = "A";
            else if (x < 0.3) row.position = pick(rows).position;
          }
        } else if (random() < 0.3 && rows.length > 1) {
          [rows[0], rows[1]] = [rows[1]!, rows[0]!];
        }
        const args = rows.map((row) => `${row.id}=${row.position}`).join(",");
        const result = list.set(rows, { untrusted });
        const outcome = result.ok
          ? `ok:${result.value[0]
              .map((item) => item.id)
              .sort((a, b) => a - b)
              .join(",")}`
          : `err:${kind(result.error)}`;
        write(untrusted ? "set_untrusted" : "set", args, outcome);
      }
    }
  }
}

// Lists repaired (after the other lists, so their lines don't change): moves that keep narrowing the same gap
// until it is exhausted, then `repair` around it; also `repair` at random with a random reach
for (const s of [0, 3, 5, 8, 10]) {
  const system = SYSTEMS[s]!.create();
  for (let scenario = 6; scenario < 9; scenario++) {
    const list = new LexicalList<number, Task>(system);
    let counter = 1;
    const state = () => {
      const array = list.toArray();
      if (!array.ok) throw array.error;
      return array.value.map((item) => `${item.id}=${item.position.toString()}`).join(",");
    };
    const ids = () => {
      const array = list.toArray();
      if (!array.ok) throw array.error;
      return array.value.map((item) => item.id);
    };
    const write = (operation: string, args: string, result: string) => {
      lists.push([s, scenario, operation, args, result, state()].join("\t"));
    };
    const repair = (id: number, reach: number | undefined) => {
      const result = reach === undefined ? list.repair(id) : list.repair(id, reach);
      const outcome = result.ok
        ? `ok:${result.value
            .map((item) => item.id)
            .sort((a, b) => a - b)
            .join(",")}`
        : `err:${kind(result.error)}`;
      write("repair", `${id},${reach ?? ""}`, outcome);
    };
    for (let k = 0; k < 30; k++) {
      const id = counter++;
      const result = list.push({ id, position: "" });
      write("push", String(id), result.ok ? "ok" : `err:${kind(result.error)}`);
    }
    let anchor = pick(ids());
    for (let step = 0; step < 400; step++) {
      const current = ids();
      const r = random();
      if (r < 0.03) {
        const id = counter++;
        const result = list.push({ id, position: "" });
        write("push", String(id), result.ok ? "ok" : `err:${kind(result.error)}`);
      } else if (r < 0.08) {
        repair(pick(current), integer(5));
      } else if (r < 0.1) {
        anchor = pick(current);
      } else {
        const id = pick(current.filter((x) => x !== anchor));
        const rest = current.filter((x) => x !== id);
        const index = rest.indexOf(anchor) + 1;
        const previous = rest[index - 1];
        const next = rest[index];
        const result = list.move(id, previous, next);
        write("move", [id, previous ?? "", next ?? ""].join(","), result.ok ? "ok" : `err:${kind(result.error)}`);
        if (result.ok) anchor = id;
        else if (result.error.type === "position") repair(anchor, undefined);
      }
    }
  }
}

// Noise (after the other fixtures, so their lines don't change): lists of noisy systems driven by a seeded
// generator, reset at the start of each scenario with the seed written in every line
const seeded = (seed: number) => () => {
  seed |= 0;
  seed = (seed + 0x6d2b79f5) | 0;
  let t = Math.imul(seed ^ (seed >>> 15), 1 | seed);
  t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
};
const NOISY: [string, (options: IStaquiaOptions) => Staquia][] = [
  ["alphabet", (options) => Staquia.alphabet(options)],
  ["default", (options) => Staquia.default(options)],
  ["ascii", (options) => Staquia.ascii(options)],
  ["base36", (options) => Staquia.base36(options)],
  // Short enough to reach the collision risk and the overflow
  ["tiny", (options) => Staquia.create("!", "a", "z", 2, 4, 0, options)],
];
const noises: string[] = [];
const encodeNoisy = (result: IPositionResult): string => {
  if (!result.ok && result.error instanceof CollisionRiskError) return `!collision:${result.error.position.toString()}:${result.error.random}`;
  return encode(result);
};
for (const [name, create] of NOISY) {
  for (const noise of ["low", "high"] as const) {
    for (let scenario = 0; scenario < 3; scenario++) {
      const seed = 1000 + 97 * scenario + (noise === "high" ? 7 : 0) + 13 * name.length;
      const system = create({ noise, random: seeded(seed) });
      const list = new LexicalList<number, Task>(system);
      let counter = 1;
      const state = () => {
        const array = list.toArray();
        if (!array.ok) throw array.error;
        return array.value.map((item) => `${item.id}=${item.position.toString()}`).join(",");
      };
      const ids = () => {
        const array = list.toArray();
        if (!array.ok) throw array.error;
        return array.value.map((item) => item.id);
      };
      const write = (operation: string, args: string, result: string) => {
        noises.push([name, noise, scenario, seed, operation, args, result, state()].join("\t"));
      };
      const outcome = (result: { ok: true } | { ok: false; error: LexicalError }) => (result.ok ? "ok" : `err:${kind(result.error)}`);
      for (let k = 0; k < 8; k++) {
        const id = counter++;
        write("push", String(id), outcome(list.push({ id, position: "" })));
      }
      let anchor = pick(ids());
      for (let step = 0; step < 200; step++) {
        const current = ids();
        const r = random();
        if (r < 0.1) {
          const id = counter++;
          write("push", String(id), outcome(list.push({ id, position: "" })));
        } else if (r < 0.15) {
          const id = counter++;
          write("unshift", String(id), outcome(list.unshift({ id, position: "" })));
        } else if (r < 0.2 && current.length > 3) {
          const id = pick(current.filter((x) => x !== anchor));
          write("delete", String(id), outcome(list.delete(id)));
        } else if (r < 0.3 && current.length > 1) {
          // The system directly: the core of two neighbors, the list doesn't change
          const index = integer(current.length - 1);
          const a = list.find(current[index]!)!.position;
          const b = list.find(current[index + 1]!)!.position;
          write("core", `${current[index]},${current[index + 1]}`, encodeNoisy(system.core(a, b)));
        } else if (r < 0.32) {
          anchor = pick(current);
        } else {
          const id = pick(current.filter((x) => x !== anchor));
          const rest = current.filter((x) => x !== id);
          const index = rest.indexOf(anchor) + 1;
          const previous = rest[index - 1];
          const next = rest[index];
          const result = list.move(id, previous, next);
          write("move", [id, previous ?? "", next ?? ""].join(","), outcome(result));
          if (result.ok) anchor = id;
          else if (result.error.type === "position") {
            const repaired = list.repair(anchor);
            write(
              "repair",
              `${anchor},`,
              repaired.ok
                ? `ok:${repaired.value
                    .map((item) => item.id)
                    .sort((a, b) => a - b)
                    .join(",")}`
                : `err:${kind(repaired.error)}`,
            );
          }
        }
      }
      // The system directly: narrows the gap after the first item until the noise doesn't fit, then overflows
      const first = list.first();
      if (first?.next !== undefined) {
        let high = list.find(first.next)!.position;
        for (let k = 0; k < 40; k++) {
          const result = system.core(first.position, high);
          write("chain", "", encodeNoisy(result));
          const position = result.ok ? result.value : result.error instanceof CollisionRiskError || result.error instanceof ThresholdReachedError ? result.error.position : undefined;
          if (!position) break;
          high = position;
        }
      }
    }
  }
}

writeFileSync(join(here, "positions.tsv"), positions.join("\n") + "\n");
writeFileSync(join(here, "list.tsv"), lists.join("\n") + "\n");
writeFileSync(join(here, "noise.tsv"), noises.join("\n") + "\n");
console.log(`positions.tsv: ${positions.length} lines, list.tsv: ${lists.length} lines, noise.tsv: ${noises.length} lines`);
