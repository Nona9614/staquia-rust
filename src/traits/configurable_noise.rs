//! The public contract of turning the noise off and on (JavaScript `IConfigurableNoise`, C#
//! `IConfigurableNoise`).

/// Turns the random digits at the end of new positions off and on. [`Staquia`](crate::Staquia) implements it.
///
/// ```
/// use staquia::{ConfigurableNoise, Forger, Staquia};
///
/// // Spaces positions the same way on every run, whatever the system
/// fn first(system: &mut (impl Forger + ConfigurableNoise)) -> Result<String, staquia::PositionError> {
///     system.deterministic();
///     let start = system.start();
///     system.noisy();
///     Ok(start?.to_string())
/// }
///
/// assert_eq!(first(&mut Staquia::alphabet())?, "mmmmm!");
/// # Ok::<(), staquia::Error>(())
/// ```
pub trait ConfigurableNoise {
    /// Turns the noise back on after [`deterministic`](Self::deterministic).
    fn noisy(&mut self);

    /// Turns the noise off until [`noisy`](Self::noisy): the new positions are the same on every run.
    fn deterministic(&mut self);
}
