use crate::{Error, Report};

mod sealed {
    use crate::Error;

    pub trait SealedError {}

    impl<E: Error + ?Sized> SealedError for E {}

    // Match the success type so other crates cannot implement ResultExt<Local> for Result<(), E>.
    pub trait SealedResult<T> {}

    impl<T, E: Error> SealedResult<T> for Result<T, E> {}
}

/// Extends [`Error`] with methods to create a [`Report`].
///
/// This trait is sealed and cannot be implemented outside this crate.
pub trait ErrorExt: Error + sealed::SealedError {
    /// Returns a report that borrows this error.
    ///
    /// Equivalent to `Report::new(&err)` for an owned error `err`.
    fn as_report(&self) -> Report<&Self> {
        Report::new(self)
    }

    /// Moves this error into a report.
    ///
    /// Equivalent to `Report::new(err)`.
    fn into_report(self) -> Report<Self>
    where
        Self: Sized,
    {
        Report::new(self)
    }
}

impl<E: Error + ?Sized> ErrorExt for E {}

/// Extends [`Result`] with methods that use [`Report`] to format panic messages.
///
/// This trait is sealed and cannot be implemented outside this crate.
pub trait ResultExt<T>: sealed::SealedResult<T> {
    /// Returns the contained [`Ok`] value.
    ///
    /// Equivalent to `self.map_err(Report::new).expect(msg)`.
    ///
    /// # Panics
    ///
    /// Panics on [`Err`] with `msg` followed by the error and its sources.
    #[track_caller]
    fn expect_or_report(self, msg: &str) -> T;

    /// Returns the contained [`Ok`] value.
    ///
    /// Equivalent to `self.map_err(Report::new).unwrap()`.
    ///
    /// # Panics
    ///
    /// Panics on [`Err`] with the standard [`.unwrap()`](Result::unwrap) message followed by
    /// the error and its sources.
    #[track_caller]
    fn unwrap_or_report(self) -> T;
}

impl<T, E: Error> ResultExt<T> for Result<T, E> {
    fn expect_or_report(self, msg: &str) -> T {
        self.map_err(Report::new).expect(msg)
    }

    fn unwrap_or_report(self) -> T {
        self.map_err(Report::new).unwrap()
    }
}
