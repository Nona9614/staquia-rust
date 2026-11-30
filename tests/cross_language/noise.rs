//! Replays tests/fixtures/noise.tsv.

use super::*;

#[test]
fn noise_matches_javascript() {
    let text = include_str!("../fixtures/noise.tsv");
    let mut failures = Vec::new();
    let mut total = 0;
    let mut current = (String::new(), String::new(), String::new());
    let mut system = Staquia::default();
    let mut list: LexicalList<Task> = LexicalList::new(system);
    let mut high: Option<Position> = None;
    for (number, line) in text.lines().enumerate() {
        let fields: Vec<&str> = line.split('\t').collect();
        let [
            name,
            noise,
            scenario,
            seed,
            operation,
            arguments,
            expected,
            expected_state,
        ] = fields[..]
        else {
            panic!("line {}: bad format", number + 1)
        };
        let key = (name.to_owned(), noise.to_owned(), scenario.to_owned());
        if current != key {
            current = key;
            staquia::noise_seed(seed.parse::<u64>().expect("seed"));
            system = noisy(name, noise);
            list = LexicalList::new(system);
            high = None;
        }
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
            "repair" => {
                let item: u32 = arguments.trim_end_matches(',').parse().expect("id");
                match list.repair(&item) {
                    Ok(items) => affected(items),
                    Err(error) => format!("err:{}", kind(&error)),
                }
            }
            "core" => {
                let (a, b) = arguments.split_once(',').expect("a,b");
                let a = *list.find(&a.parse().expect("id")).expect("item").position();
                let b = *list.find(&b.parse().expect("id")).expect("item").position();
                encode(system.core(&a, &b))
            }
            "chain" => {
                let first = list.first().expect("first item");
                let low = *first.position();
                let upper = high.unwrap_or_else(|| {
                    *list
                        .find(first.next().expect("second item"))
                        .expect("item")
                        .position()
                });
                let result = system.core(&low, &upper);
                high = match &result {
                    Ok(position)
                    | Err(PositionError::CollisionRisk { position, .. })
                    | Err(PositionError::ThresholdReached { position, .. }) => Some(*position),
                    Err(_) => None,
                };
                encode(result)
            }
            _ => panic!("line {}: unknown operation {operation}", number + 1),
        };
        if operation != "chain" {
            high = None;
        }
        total += 1;
        let state = state(&list);
        if result != expected || state != expected_state {
            failures.push(format!(
                "line {}: {name} {noise} scenario {scenario} {operation}({arguments})\n  rust: {result} [{state}]\n  js:   {expected} [{expected_state}]",
                number + 1
            ));
        }
    }
    report(&failures, total);
}
