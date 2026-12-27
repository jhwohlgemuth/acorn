#![doc = include_str!("../README.md")]
#![cfg_attr(not(any(feature = "args", feature = "logging", feature = "terminal")), no_std)]

#[cfg(feature = "assets")]
extern crate alloc;
#[cfg(feature = "args")]
pub mod args;
#[cfg(feature = "assets")]
pub mod assets;
#[cfg(feature = "logging")]
pub mod logging;
#[cfg(feature = "terminal")]
pub mod terminal;
