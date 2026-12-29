# err-report

<!-- prettier-ignore-start -->

[![crates.io](https://img.shields.io/crates/v/err-report?label=latest)](https://crates.io/crates/err-report)
[![Documentation](https://docs.rs/err-report/badge.svg?version=0.1.5)](https://docs.rs/err-report/0.1.5)
![Version](https://img.shields.io/badge/rustc-1.81+-ab6000.svg)
![MIT or Apache 2.0 licensed](https://img.shields.io/crates/l/err-report.svg)
<br />
[![Dependency Status](https://deps.rs/crate/err-report/0.1.5/status.svg)](https://deps.rs/crate/err-report/0.1.5)
[![Download](https://img.shields.io/crates/d/err-report.svg)](https://crates.io/crates/err-report)

<!-- cargo-rdme start -->

Clone of the unstable [`std::error::Report`](https://doc.rust-lang.org/stable/std/error/struct.Report.html) type.

Backtrace support is omitted due to nightly requirement.

Copied on 2025-09-09.

## Examples

```rust
use std::ffi::CString;

use err_report::Report;

let invalid_utf8 = [b'f', 0xff, b'o', b'o'];
let c_string = CString::new(invalid_utf8).unwrap();
let err = c_string.into_string().unwrap_err();

// without Report, the source/root error is not printed
assert_eq!("C string contained non-utf8 bytes", err.to_string());

// with Report, all details in error chain are printed
assert_eq!(
    "C string contained non-utf8 bytes: invalid utf-8 sequence of 1 bytes from index 1",
    Report::new(err).to_string(),
);
```

Use [`.as_report()`](https://docs.rs/err-report/latest/err_report/ext/trait.ErrorExt.html#method.as_report) to borrow an error for logging.
Use [`.into_report()`](https://docs.rs/err-report/latest/err_report/ext/trait.ErrorExt.html#method.into_report) to move the error into a report.

```rust
use std::io;

use err_report::{ErrorExt as _, Report};

fn read_config() -> Result<String, Report<io::Error>> {
    std::fs::read_to_string("config.toml").map_err(|err| {
        eprintln!("Could not read config.toml: {}", err.as_report());

        err.into_report().pretty(true)
    })
}
```

Use [`.expect_or_report()`](https://docs.rs/err-report/latest/err_report/ext/trait.ResultExt.html#tymethod.expect_or_report) or
[`.unwrap_or_report()`](https://docs.rs/err-report/latest/err_report/ext/trait.ResultExt.html#tymethod.unwrap_or_report) to include the error and its
sources in a panic message.

```rust
use std::ffi::CString;

use err_report::ResultExt as _;

let name = CString::new([b'f', 0xff]).unwrap();
name.into_string().expect_or_report("name should be UTF-8");
```

The panic message includes the cause of the conversion error.

```text
name should be UTF-8: C string contained non-utf8 bytes: invalid utf-8 sequence of 1 bytes from index 1
```

<!-- cargo-rdme end -->

<!-- prettier-ignore-end -->
