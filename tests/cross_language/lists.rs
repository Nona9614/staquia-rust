//! Replays tests/fixtures/list.tsv.

use super::*;

#[test]
fn lists_match_javascript() {
    let fixture = include_str!("../fixtures/list.tsv");
    let mut failures = Vec::new();
    let mut total = 0;
    let mut current = ("", "");
    let mut list: Option<LexicalList<Task>> = None;
    for (number, line) in fixture.lines().enumerate() {
        let fields: Vec<&str> = line.split('\t').collect();
        let [
            index,
            scenario,
            operation,
            arguments,
            expected,
            expected_state,
        ] = fields[..]
        else {
            panic!("line {}: bad format", number + 1)
        };
        if current != (index, scenario) {
            current = (index, scenario);
            list = Some(LexicalList::new(system(index)));
        }
        let Some(list) = list.as_mut() else {
            unreachable!()
        };
        let result = match operation {
            "push" => match list.push(Task::new(arguments.parse().expect("id"), "")) {
                Ok(_) => "ok".to_owned(),
                Err(rejected) => format!("err:{}", kind(&rejected.error)),
            },
            "unshift" => match list.unshift(Task::new(arguments.parse().expect("id"), "")) {
                Ok(_) => "ok".to_owned(),
                Err(rejected) => format!("err:{}", kind(&rejected.error)),
            },
            "delete" => match list.delete(&arguments.parse().expect("id")) {
                Ok(_) => "ok".to_owned(),
                Err(error) => format!("err:{}", kind(&error)),
            },
            "move" => {
                let ids: Vec<&str> = arguments.split(',').collect();
                let (item, previous, next) = (ids[0].parse().expect("id"), id(ids[1]), id(ids[2]));
                match list.move_to(&item, previous.as_ref(), next.as_ref()) {
                    Ok(_) => "ok".to_owned(),
                    Err(error) => format!("err:{}", kind(&error)),
                }
            }
            "rebalance" => match list.rebalance() {
                Ok(items) => affected(items),
                Err(error) => format!("err:{}", kind(&error)),
            },
            "repair" => {
                let (item, reach) = arguments.split_once(',').expect("id,reach");
                let item: u32 = item.parse().expect("id");
                let result = if reach.is_empty() {
                    list.repair(&item)
                } else {
                    list.repair_with(&item, reach.parse().expect("reach"))
                };
                match result {
                    Ok(items) => affected(items),
                    Err(error) => format!("err:{}", kind(&error)),
                }
            }
            "set" | "set_untrusted" => {
                let rows = rows(arguments);
                let result = if operation == "set" {
                    list.set(rows)
                } else {
                    list.set_untrusted(rows)
                };
                match result {
                    Ok(items) => affected(items),
                    Err(rejected) => format!("err:{}", kind(&rejected.error)),
                }
            }
            _ => panic!("line {}: unknown operation {operation}", number + 1),
        };
        total += 1;
        let state = state(list);
        if result != expected || state != expected_state {
            failures.push(format!(
                "line {}: system {index} scenario {scenario} {operation}({arguments})\n  rust: {result} [{state}]\n  js:   {expected} [{expected_state}]",
                number + 1
            ));
        }
    }
    report(&failures, total);
}
