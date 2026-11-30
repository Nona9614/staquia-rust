//! Forging and comparing positions.

use super::*;

/// Should pad a 3 character string to the right with zeroes.
#[test]
fn staquia_forge_pads_three_characters() {
    assert_eq!(forge("abc").to_string(), "abc!!");
}

/// Should pad a 2 character string to the right with zeroes.
#[test]
fn staquia_forge_pads_two_characters() {
    assert_eq!(forge("xy").to_string(), "xy!!!");
}

/// Should pad a single character string to the right with zeroes.
#[test]
fn staquia_forge_pads_one_character() {
    assert_eq!(forge("b").to_string(), "b!!!!");
}

/// Should keep the string order of the forged strings.
#[test]
fn staquia_forge_keeps_order() {
    let strings = ["abc", "abcs", "b", "bbbb", "mmmm!m", "mmmma", "xy", "zzzz"];
    let positions: Vec<Position> = strings.iter().map(|s| forge(s)).collect();
    for pair in positions.windows(2) {
        assert_before(&pair[0], &pair[1]);
    }
}

/// Should forge back the same position from its string representation.
#[test]
fn staquia_forge_round_trip() {
    let system = system();
    let start = system.start().unwrap();
    let next = system.next(&start).unwrap();
    for position in [
        start,
        next,
        system.previous(&start).unwrap(),
        system.core(&start, &next).unwrap(),
    ] {
        let forged = system.forge(&position.to_string()).unwrap();
        assert_eq!(forged.to_string(), position.to_string());
        assert_eq!(
            forged, position,
            "The forged '{forged}' must be equal to '{position}'."
        );
    }
}

/// Should reject characters that are not digits of the system.
#[test]
fn staquia_forge_rejects_foreign_characters() {
    assert_invalid("¼¼¼¼¿!", 0); // From another system
    assert_invalid("abcD", 3); // Uppercase is below 'a'
    assert_invalid("ab{c", 2); // Right after the last character 'z'
    assert_invalid("mmmm!m😀", 6); // Outside the Basic Multilingual Plane
}

/// Should reject characters between the zero and the first character.
#[test]
fn staquia_forge_rejects_characters_between_zero_and_first() {
    assert_invalid("a\"aa", 1);
    assert_invalid("aa`a", 2);
    assert_invalid("aaa0", 3);
}

/// Should accept the zero, the first and the last characters.
#[test]
fn staquia_forge_accepts_edge_characters() {
    assert_eq!(forge("!azz!a").to_string(), "!azz!a");
}

/// Should compare positions with different z lengths by their string order.
#[test]
fn staquia_compare_different_z_lengths() {
    assert_before(&forge("mmmm!m"), &forge("mmmma"));
    assert_before(&forge("mmmm!"), &forge("mmmm!m"));
    assert_before(&forge("mmmma"), &forge("mmmmaa"));
    assert_before(&forge("mmmm!z"), &forge("mmmma!"));
}

/// Should consider trailing zeroes as equal positions.
#[test]
fn staquia_compare_trailing_zeroes() {
    assert_eq!(forge("mmmma"), forge("mmmma!!"));
}
