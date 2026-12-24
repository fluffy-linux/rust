//@ compile-flags: --test --persist-doctests /../../ -Z unstable-options
//@ failure-status: 101
//@ only-linux
//@ normalize-stderr: "Read-only file system \(os error 30\)" -> "Permission denied (os error 13)"

#![crate_name = "foo"]

//! ```rust
//! use foo::dummy;
//! dummy();
//! ```
