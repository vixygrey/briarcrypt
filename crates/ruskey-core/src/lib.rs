#![forbid(unsafe_code)]

#[cfg(all(feature = "test-kdf", not(debug_assertions)))]
compile_error!("test-kdf must not be enabled in release builds");

pub mod config;
pub mod fsx;
pub mod generator;
pub mod model;
pub mod vault;
