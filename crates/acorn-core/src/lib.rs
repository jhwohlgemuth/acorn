//! Portable foundation types and utilities for ACORN
#![cfg_attr(not(feature = "std"), no_std)]

extern crate alloc;
#[cfg(feature = "alloc")]
pub mod big_o;
#[cfg(feature = "alloc")]
pub mod diagnostic;
pub mod error;
#[cfg(feature = "alloc")]
pub mod graph_analysis;
mod location;
pub mod options;
pub mod prelude;
#[cfg(feature = "alloc")]
pub mod similarity;
pub mod time;
mod untrusted;
pub mod util;
pub mod validation;
#[cfg(feature = "alloc")]
pub use diagnostic::{Diagnostic, Severity};
pub use error::{AcornError, AcornResult};
pub use location::{Location, Release, Repository, Scheme, SimpleOrDetailed};
pub use untrusted::{TerminalText, Untrusted};
#[cfg(feature = "alloc")]
pub use util::types::OneOrMany;
pub use util::types::{Noul, NoulError, ThisOrThat};
