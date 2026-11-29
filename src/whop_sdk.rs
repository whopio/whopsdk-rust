#![doc = include_str!("../README.md")]

// Fern's src/lib.rs, as a module: the crate's own modules sit beside it, and everything it exports
// is the crate's. The compiler's and clippy's lints hold the hand-written modules, not Fern's output.
#[allow(warnings, clippy::all)]
#[path = "lib.rs"]
mod generated;

pub use generated::*;

pub mod helpers;
pub mod live;
pub mod oidc;
