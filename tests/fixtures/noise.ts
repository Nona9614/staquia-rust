/** `noise.tsv`: lists of noisy systems, seeded with `noiseSeed` at the start of each scenario. */
import Staquia, { LexicalList, ThresholdReachedError, CollisionRiskError } from "../../../javascript/src/export.js";
import type { IPositionResult, IStaquiaOptions, LexicalError } from "../../../javascript/src/export.js";
import { noiseSeed } from "../../../javascript/src/aggregates/noise/random.js";
import { encode, integer, kind, pick, random, Task } from "./shared.ts";

const NOISY: [string, (options: IStaquiaOptions) => Staquia][] = [
  ["alphabet", (options) => Staquia.alphabet(options).expect("a noisy fixture system")],
  ["default", (options) => Staquia.default(options).expect("a noisy fixture system")],
  ["ascii", (options) => Staquia.ascii(options).expect("a noisy fixture system")],
  ["base36", (options) => Staquia.base36(options).expect("a noisy fixture system")],
  // Short enough to reach the collision risk and the overflow
  ["tiny", (options) => Staquia.create("!", "a", "z", 2, 4, 0, options).expect("a noisy fixture system")],
];
const encodeNoisy = (result: IPositionResult): string => {
  if (!result.ok && result.error instanceof CollisionRiskError) return `!collision:${result.error.position.toString()}:${result.error.random}`;
  return encode(result);
};

/** Records the noisy list operations. */
export function recordNoise(): string[] {
  const noises: string[] = [];
  // Noise (after the other fixtures, so their lines don't change): lists of noisy systems, the noise seeded with
  // `noiseSeed` (SplitMix64, the same in Rust) at the start of each scenario, with the seed written in every line
  for (const [name, create] of NOISY) {
    for (const noise of ["low", "high"] as const) {
      for (let scenario = 0; scenario < 3; scenario++) {
        const seed = 1000 + 97 * scenario + (noise === "high" ? 7 : 0) + 13 * name.length;
        noiseSeed(seed);
        const system = create({ noise });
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
  return noises;
}
