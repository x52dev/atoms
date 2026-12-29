#![allow(missing_docs)]

use std::{error::Error as StdError, fmt, io};

use err_report::{ErrorExt as _, Report, ResultExt as _};

#[derive(Debug)]
struct WrappedError<E>(&'static str, E);

impl<E> fmt::Display for WrappedError<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}

impl<E> StdError for WrappedError<E>
where
    E: StdError + 'static,
{
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.1)
    }
}

fn read_config() -> Result<String, impl StdError> {
    Err(WrappedError(
        "failed to read config",
        WrappedError(
            "could not open config.toml",
            io::Error::other("file not found"),
        ),
    ))
}

#[test]
fn as_report_borrows_error_and_includes_sources() {
    let err = read_config().unwrap_err();

    assert_eq!(
        err.as_report().to_string(),
        "failed to read config: could not open config.toml: file not found"
    );
    assert_eq!(err.to_string(), "failed to read config");
}

#[test]
fn as_report_accepts_dyn_error() {
    let err = WrappedError("Wrapped", io::Error::other("Root error"));
    let err = &err as &dyn StdError;
    let report: Report<&dyn StdError> = err.as_report();

    assert_eq!(
        report.pretty(true).to_string(),
        "Wrapped\n\nCaused by:\n      Root error"
    );
}

#[test]
fn into_report_owns_error_and_includes_sources() {
    let report: Report<WrappedError<io::Error>> = {
        let err = WrappedError("Wrapped", io::Error::other("Root error"));

        err.into_report()
    };

    assert_eq!(report.to_string(), "Wrapped: Root error");
}

#[test]
fn or_report_returns_ok_value() {
    assert_eq!(
        Ok::<_, io::Error>(42).expect_or_report("answer should be available"),
        42
    );
    assert_eq!(Ok::<_, io::Error>(42).unwrap_or_report(), 42);
}

#[test]
#[should_panic(
    expected = "installer should provide a default config: failed to read config: could not open config.toml: file not found"
)]
fn expect_or_report_includes_message_and_sources() {
    read_config().expect_or_report("installer should provide a default config");
}

#[test]
#[should_panic(
    expected = "called `Result::unwrap()` on an `Err` value: failed to read config: could not open config.toml: file not found"
)]
fn unwrap_or_report_includes_sources() {
    read_config().unwrap_or_report();
}

#[test]
fn standalone_error_single_line() {
    assert_eq!(
        "Verbatim",
        Report::new(io::Error::other("Verbatim")).to_string(),
    );

    assert_eq!(
        "Passed non-utf8 string",
        Report::new(io::Error::new(
            io::ErrorKind::InvalidData,
            "Passed non-utf8 string"
        ))
        .to_string(),
    );
}

#[test]
fn wrapped_error_single_line() {
    assert_eq!(
        "Wrapped: Verbatim",
        Report::new(WrappedError("Wrapped", io::Error::other("Verbatim"))).to_string(),
    );

    assert_eq!(
        "Wrapped: Passed non-utf8 string",
        Report::new(WrappedError(
            "Wrapped",
            io::Error::new(io::ErrorKind::InvalidData, "Passed non-utf8 string")
        ))
        .to_string(),
    );
}

#[test]
fn standalone_error_pretty() {
    assert_eq!(
        "Verbatim",
        Report::new(io::Error::other("Verbatim"))
            .pretty(true)
            .to_string(),
    );

    assert_eq!(
        "Passed non-utf8 string",
        Report::new(io::Error::new(
            io::ErrorKind::InvalidData,
            "Passed non-utf8 string"
        ))
        .pretty(true)
        .to_string(),
    );
}

#[test]
fn wrapped_error_pretty() {
    assert_eq!(
        indoc::indoc! {"
            Wrapped
            
            Caused by:
                  Verbatim"},
        Report::new(WrappedError("Wrapped", io::Error::other("Verbatim")))
            .pretty(true)
            .to_string(),
    );

    assert_eq!(
        indoc::indoc! {"
            Wrapped

            Caused by:
                  Root error"},
        Report::new(WrappedError("Wrapped", io::Error::other("Root error")))
            .pretty(true)
            .to_string(),
    );

    assert_eq!(
        indoc::indoc! {"
            Wrapped

            Caused by:
               0: Wrapped
               1: Root error"},
        Report::new(WrappedError(
            "Wrapped",
            WrappedError("Wrapped", io::Error::other("Root error"))
        ))
        .pretty(true)
        .to_string(),
    );
}
