//! The characters and lengths of a system.

use super::Staquia;

impl Staquia {
    /// The character of the zero digit.
    ///
    /// It is the digit `0`: it only appears in the `Z` section (`start` ends with it) and when a stored string is
    /// completed with [`forge`](Self::forge).
    ///
    /// ```
    /// use staquia::Staquia;
    ///
    /// let system = Staquia::create('!', 'a', 'z', 5, 15, 0.15)?;
    /// assert_eq!(system.zero(), '!');
    /// assert_eq!(system.forge("ab")?.to_string(), "ab!!!!");
    /// # Ok::<(), staquia::Error>(())
    /// ```
    pub fn zero(&self) -> char {
        self.system.signature.zero()
    }

    /// The character of the first digit (`1`), the smallest character after the zero.
    ///
    /// ```
    /// use staquia::Staquia;
    ///
    /// let system = Staquia::create('!', 'a', 'z', 5, 15, 0.15)?;
    /// assert_eq!(system.first(), 'a');
    /// # Ok::<(), staquia::Error>(())
    /// ```
    pub fn first(&self) -> char {
        self.system.signature.first()
    }

    /// The character of the last digit (`base - 1`), the largest character of the system.
    ///
    /// ```
    /// use staquia::Staquia;
    ///
    /// let system = Staquia::create('!', 'a', 'z', 5, 15, 0.15)?;
    /// assert_eq!(system.last(), 'z');
    /// # Ok::<(), staquia::Error>(())
    /// ```
    pub fn last(&self) -> char {
        self.system.signature.last()
    }

    /// The base of the system: the zero plus the characters from `first` to `last`, `(last - first) + 2`.
    ///
    /// A bigger base gives more room in each digit, so positions stay shorter for the same number of items and
    /// moves.
    ///
    /// ```
    /// use staquia::Staquia;
    ///
    /// // "!" plus the 26 letters from "a" to "z"
    /// let system = Staquia::create('!', 'a', 'z', 5, 15, 0.15)?;
    /// assert_eq!(system.base(), 27);
    ///
    /// assert_eq!(Staquia::default().base(), 1027);
    /// # Ok::<(), staquia::Error>(())
    /// ```
    pub fn base(&self) -> u32 {
        self.system.base as u32
    }

    /// The fixed length of the `N` section.
    ///
    /// `N` is used to stack items before or after the others ([`next`](Self::next) and
    /// [`previous`](Self::previous)), so it never grows: with base `b` it holds `b^ln` values.
    ///
    /// ```
    /// use staquia::Staquia;
    ///
    /// let system = Staquia::create('!', 'a', 'z', 5, 15, 0.15)?;
    /// assert_eq!(system.ln(), 5);
    /// assert_eq!(system.start()?.n().len(), 5);
    /// # Ok::<(), staquia::Error>(())
    /// ```
    pub fn ln(&self) -> usize {
        self.system.ln()
    }

    /// The max length of the `Z` section.
    ///
    /// `Z` grows by one digit each time an item is moved between two adjacent positions
    /// ([`core`](Self::core)), so `lz` limits how many times the same gap can be split before the list needs a
    /// [`rebalance`](crate::LexicalList::rebalance).
    ///
    /// ```
    /// use staquia::Staquia;
    ///
    /// let system = Staquia::create('!', 'a', 'z', 5, 15, 0.15)?;
    /// assert_eq!(system.lz(), 15);
    /// # Ok::<(), staquia::Error>(())
    /// ```
    pub fn lz(&self) -> usize {
        self.system.lz
    }

    /// The max length of a position, `ln + lz`. A longer position is a [`PositionError::Overflow`](crate::PositionError::Overflow).
    ///
    /// ```
    /// use staquia::{PositionError, Staquia};
    ///
    /// let system = Staquia::create('!', 'a', 'z', 5, 15, 0.15)?;
    /// assert_eq!(system.max_length(), 20);
    ///
    /// let too_long = "a".repeat(21);
    /// assert!(matches!(system.forge(&too_long), Err(PositionError::Overflow { length: 21, limit: 20, .. })));
    /// # Ok::<(), staquia::Error>(())
    /// ```
    pub fn max_length(&self) -> usize {
        self.system.lmax
    }

    /// The length at which a position reaches the threshold: `ceil((1 - threshold) * (ln + lz))`.
    ///
    /// A position of this length or longer is still created, but returned inside a
    /// [`PositionError::ThresholdReached`](crate::PositionError::ThresholdReached), a warning that the list is close to an overflow and should be
    /// [rebalanced](crate::LexicalList::rebalance).
    ///
    /// ```
    /// use staquia::{PositionError, Staquia};
    ///
    /// // ceil((1 - 0.15) * 20) = 17
    /// let system = Staquia::create('!', 'a', 'z', 5, 15, 0.15)?;
    /// assert_eq!(system.threshold_length(), 17);
    ///
    /// let long = "a".repeat(17);
    /// assert!(matches!(system.forge(&long), Err(PositionError::ThresholdReached { length: 17, .. })));
    /// # Ok::<(), staquia::Error>(())
    /// ```
    pub fn threshold_length(&self) -> usize {
        self.system.lthreshold
    }
}
