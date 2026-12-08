//! Systems and lists in a `const`, a `static` or a `thread_local!`, without a `OnceLock` or a `LazyLock`: the
//! handwritten presets, `staquia!`, `LexicalList::new`, `use_system` and `configure` (Rust only: the other
//! libraries have no `const`).

use std::cell::RefCell;
use std::sync::Mutex;

use staquia::{
    CreateError, Item, LexicalError, LexicalList, Noise, Options, Position, Staquia, staquia,
};

#[derive(Debug)]
struct Task {
    id: u32,
    position: String,
}

impl Item for Task {
    type Id = u32;
    fn id(&self) -> &u32 {
        &self.id
    }
    fn position(&self) -> &str {
        &self.position
    }
    fn set_position(&mut self, position: &Position) {
        self.position = position.to_string();
    }
}

fn task(id: u32) -> Task {
    Task {
        id,
        position: String::new(),
    }
}

/// Every field of the system, the computed ones too (base, lengths, threshold length, forger).
fn data(system: Staquia) -> String {
    format!("{system:?}")
}

#[test]
fn each_handwritten_preset_equals_create() {
    let presets = [
        ("default", Staquia::default(), Options::default()),
        ("alphabet", Staquia::alphabet(), Options::alphabet()),
        ("ascii", Staquia::ascii(), Options::ascii()),
        ("url_safe", Staquia::url_safe(), Options::url_safe()),
        ("base36", Staquia::base36(), Options::base36()),
    ];
    for (name, preset, options) in presets {
        let created = Staquia::create_with_options(options).unwrap();
        assert_eq!(data(preset), data(created), "{name}");
        assert_eq!(preset.options(), options, "{name}");
    }
}

#[test]
fn the_traits_give_the_const_values() {
    assert_eq!(
        data(<Staquia as Default>::default()),
        data(Staquia::default())
    );
    assert_eq!(<Options as Default>::default(), Options::default());
}

const DEFAULT: Staquia = Staquia::default();
static ASCII: Staquia = Staquia::ascii();
static SHARED: Mutex<LexicalList<Task>> = Mutex::new(LexicalList::new(Staquia::alphabet()));

thread_local! {
    static TASKS: RefCell<LexicalList<Task>> = const { RefCell::new(LexicalList::new(Staquia::default())) };
}

#[test]
fn presets_and_lists_live_in_consts_and_statics() {
    assert_eq!(data(DEFAULT), data(Staquia::default()));
    assert_eq!(data(ASCII), data(Staquia::ascii()));

    TASKS.with(|tasks| {
        let mut tasks = tasks.borrow_mut();
        tasks
            .push(task(1))
            .map_err(|rejected| rejected.error)
            .unwrap();
        tasks
            .unshift(task(2))
            .map_err(|rejected| rejected.error)
            .unwrap();
        let ids: Vec<u32> = tasks.iter().map(|item| item.value().id).collect();
        assert_eq!(ids, [2, 1]);
    });

    // The startup of the app fills the static
    let mut system = Staquia::alphabet();
    system.deterministic();
    let mut shared = SHARED.lock().unwrap();
    shared.use_system(system).unwrap();
    let rows = vec![
        Task {
            id: 1,
            position: "mmmmm!".into(),
        },
        Task {
            id: 2,
            position: "mmmmn!".into(),
        },
    ];
    shared.set(rows).map_err(|rejected| rejected.error).unwrap();
    let pushed = shared
        .push(task(3))
        .map_err(|rejected| rejected.error)
        .unwrap();
    assert_eq!(pushed.position().to_string(), "mmmmo!");
}

static MACRO_DEFAULT: Staquia = staquia!();
static MACRO_OPTIONS: Staquia = staquia!(Options {
    ln: 8,
    noise: Noise::Off,
    ..Options::ascii()
});
static MACRO_ARGS: Staquia = staquia!('!', 'a', 'z', 5, 15, 0.15);
static MACRO_SET: Staquia = staquia!(Options {
    characters: Some(&"!°±²"),
    noise: Noise::Off,
    ..Options::default()
});

#[test]
fn the_macro_creates_the_same_systems() {
    assert_eq!(data(MACRO_DEFAULT), data(Staquia::default()));
    let options = Options {
        ln: 8,
        noise: Noise::Off,
        ..Options::ascii()
    };
    assert_eq!(
        data(MACRO_OPTIONS),
        data(Staquia::create_with_options(options).unwrap())
    );
    assert_eq!(
        data(MACRO_ARGS),
        data(Staquia::create('!', 'a', 'z', 5, 15, 0.15).unwrap())
    );
    assert_eq!(MACRO_ARGS.start().unwrap().to_string(), "mmmmm!");
    // Consecutive digits are stored as their range
    assert_eq!(MACRO_SET.base(), 4);
    assert_eq!(MACRO_SET.options().characters, None);
}

#[test]
fn sets_of_any_utf8_width_are_read_in_const() {
    let set = |characters: &'static &'static str| {
        Staquia::create_with_options(Options {
            characters: Some(characters),
            noise: Noise::Off,
            ..Options::default()
        })
    };
    // 2 and 3 bytes per character
    assert_eq!(set(&"!ʰ€").map(|system| system.base()), Ok(3));
    assert_eq!(set(&"!±°"), Err(CreateError::Unsorted(2)));
    assert_eq!(set(&"°"), Err(CreateError::FewCharacters(1)));
    // 4 bytes: beyond U+FFFF
    assert_eq!(set(&"!😀"), Err(CreateError::Character('😀')));
}

#[test]
fn use_system_only_changes_an_empty_list() {
    let mut list: LexicalList<Task> = LexicalList::new(Staquia::default());
    assert_eq!(list.use_system(Staquia::alphabet()), Ok(()));
    assert_eq!(data(*list.system()), data(Staquia::alphabet()));

    list.push(task(1))
        .map_err(|rejected| rejected.error)
        .unwrap();
    assert_eq!(
        list.use_system(Staquia::ascii()),
        Err(LexicalError::NotEmpty)
    );
    assert_eq!(data(*list.system()), data(Staquia::alphabet()));
}

#[test]
fn configure_keeps_the_system_on_error() {
    let mut system = Staquia::alphabet();
    assert_eq!(
        system.configure(Options {
            ln: 0,
            ..Options::alphabet()
        }),
        Err(CreateError::Length { ln: 0, lz: 20 })
    );
    assert_eq!(data(system), data(Staquia::alphabet()));
    assert_eq!(
        system.configure(Options {
            ln: 8,
            ..Options::alphabet()
        }),
        Ok(())
    );
    assert_eq!(system.ln(), 8);
}
