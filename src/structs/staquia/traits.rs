//! The public traits of a system, each delegating to the method of the same name (so the methods work without
//! importing the traits).

use super::Staquia;
use crate::Position;
use crate::errors::PositionError;
use crate::traits::{ConfigurableNoise, Forger, OverflowVerifier, Spacer};

impl Forger for Staquia {
    fn start(&self) -> Result<Position, PositionError> {
        Staquia::start(self)
    }

    fn next(&self, reference: &Position) -> Result<Position, PositionError> {
        Staquia::next(self, reference)
    }

    fn previous(&self, reference: &Position) -> Result<Position, PositionError> {
        Staquia::previous(self, reference)
    }

    fn core(&self, previous: &Position, next: &Position) -> Result<Position, PositionError> {
        Staquia::core(self, previous, next)
    }

    fn forge(&self, string: &str) -> Result<Position, PositionError> {
        Staquia::forge(self, string)
    }

    fn from_digits(&self, digits: &[u16]) -> Result<Position, PositionError> {
        Staquia::from_digits(self, digits)
    }
}

impl Spacer for Staquia {
    fn spread(&self, left: &Position, right: &Position, count: usize) -> Option<Vec<Position>> {
        Staquia::spread(self, left, right, count)
    }

    fn stack_room(&self, count: usize) -> Result<(), PositionError> {
        Staquia::stack_room(self, count)
    }
}

impl OverflowVerifier for Staquia {
    fn has_overflow(&self, position: &Position) -> bool {
        Staquia::has_overflow(self, position)
    }

    fn is_threshold_reached(&self, position: &Position) -> bool {
        Staquia::is_threshold_reached(self, position)
    }
}

impl ConfigurableNoise for Staquia {
    fn noisy(&mut self) {
        Staquia::noisy(self);
    }

    fn deterministic(&mut self) {
        Staquia::deterministic(self);
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        ConfigurableNoise, Forger, OverflowVerifier, Position, PositionError, Spacer, Staquia,
    };
    use std::cell::Cell;

    /// A wrapper over any forger that counts the positions it creates.
    struct Counting<F: Forger> {
        inner: F,
        created: Cell<usize>,
    }

    impl<F: Forger> Counting<F> {
        fn count(
            &self,
            result: Result<Position, PositionError>,
        ) -> Result<Position, PositionError> {
            self.created.set(self.created.get() + 1);
            result
        }
    }

    impl<F: Forger> Forger for Counting<F> {
        fn start(&self) -> Result<Position, PositionError> {
            self.count(self.inner.start())
        }

        fn next(&self, reference: &Position) -> Result<Position, PositionError> {
            self.count(self.inner.next(reference))
        }

        fn previous(&self, reference: &Position) -> Result<Position, PositionError> {
            self.count(self.inner.previous(reference))
        }

        fn core(&self, previous: &Position, next: &Position) -> Result<Position, PositionError> {
            self.count(self.inner.core(previous, next))
        }

        fn forge(&self, string: &str) -> Result<Position, PositionError> {
            self.inner.forge(string)
        }

        fn from_digits(&self, digits: &[u16]) -> Result<Position, PositionError> {
            self.inner.from_digits(digits)
        }
    }

    fn deterministic() -> Staquia {
        let mut system = Staquia::alphabet();
        ConfigurableNoise::deterministic(&mut system);
        system
    }

    #[test]
    fn forger_through_the_trait() {
        let forger = Counting {
            inner: deterministic(),
            created: Cell::new(0),
        };
        let start = forger.start().unwrap();
        let next = forger.next(&start).unwrap();
        let core = forger.core(&start, &next).unwrap();
        let texts: Vec<String> = [&start, &next, &core]
            .iter()
            .map(|p| p.to_string())
            .collect();
        assert_eq!(texts, ["mmmmm!", "mmmmn!", "mmmmmn"]);
        assert_eq!(forger.created.get(), 3);
        assert_eq!(forger.forge("mmmmm").unwrap(), start);
        assert_eq!(forger.from_digits(next.digits()).unwrap(), next);
    }

    #[test]
    fn spacer_and_verifier_through_the_traits() {
        let system = deterministic();
        let start = Forger::start(&system).unwrap();
        let next = Forger::next(&system, &start).unwrap();
        assert_eq!(
            Spacer::spread(&system, &start, &next, 3).map(|p| p.len()),
            Some(3)
        );
        assert!(Spacer::stack_room(&system, 10).is_ok());
        assert!(!OverflowVerifier::has_overflow(&system, &start));
        assert!(!OverflowVerifier::is_threshold_reached(&system, &start));
    }

    #[test]
    fn configurable_noise_through_the_trait() {
        let mut system = deterministic();
        assert_eq!(Forger::start(&system).unwrap().to_string(), "mmmmm!");
        ConfigurableNoise::noisy(&mut system);
        assert_eq!(Forger::start(&system).unwrap().len(), 6);
    }
}
