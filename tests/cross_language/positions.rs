//! Replays tests/fixtures/positions.tsv.

use super::*;

#[test]
fn positions_match_javascript() {
    let fixture = include_str!("../fixtures/positions.tsv");
    let mut failures = Vec::new();
    let mut total = 0;
    for (number, line) in fixture.lines().enumerate() {
        let fields: Vec<&str> = line.split('\t').collect();
        let [index, operation, a, b, expected] = fields[..] else {
            panic!("line {}: bad format", number + 1)
        };
        let system = system(index);
        let actual = match operation {
            "start" => system.start(),
            "forge" => system.forge(a),
            "next" => system.next(&parse(&system, a)),
            "previous" => system.previous(&parse(&system, a)),
            "core" => system.core(&parse(&system, a), &parse(&system, b)),
            "from" => {
                let digits: Vec<u16> = a
                    .split(',')
                    .map(|digit| digit.parse().expect("digit"))
                    .collect();
                system.from_digits(&digits)
            }
            "mismatch" => {
                let other = self::system(b).start().expect("start");
                system.core(&parse(&system, a), &other)
            }
            _ => panic!("line {}: unknown operation {operation}", number + 1),
        };
        total += 1;
        let actual = encode(actual);
        if actual != expected {
            failures.push(format!("line {}: system {index} {operation}({a:?}, {b:?}) = {actual:?}, JavaScript {expected:?}", number + 1));
        }
    }
    report(&failures, total);
}
