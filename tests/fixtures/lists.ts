/** `list.tsv`: random list operations, then gaps exhausted and repaired. */
import { LexicalList } from "../../../javascript/src/export.js";
import type { LexicalError } from "../../../javascript/src/export.js";
import { integer, kind, pick, random, SYSTEMS, Task } from "./shared.ts";


/** Records the list operations with the state after each one. */
export function recordLists(): string[] {
  const lists: string[] = [];
  // Lists: random operations, the list state written after each one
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
  return lists;
}
