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
 * - `noise.tsv`:     `system  noise  scenario  seed  operation  arguments  result  state`
 *
 * Every part draws from the same seeded generator (`shared.ts`), so they run in this order.
 */
import { writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { recordPositions } from "./positions.ts";
import { recordLists } from "./lists.ts";
import { recordNoise } from "./noise.ts";

const here = dirname(fileURLToPath(import.meta.url));

const positions = recordPositions();
const lists = recordLists();
const noises = recordNoise();

writeFileSync(join(here, "positions.tsv"), positions.join("\n") + "\n");
writeFileSync(join(here, "list.tsv"), lists.join("\n") + "\n");
writeFileSync(join(here, "noise.tsv"), noises.join("\n") + "\n");
console.log(`positions.tsv: ${positions.length} lines, list.tsv: ${lists.length} lines, noise.tsv: ${noises.length} lines`);
