//! This is the entrypoint to the module libscrstrings
//! The primary purpose of the crate is expanding 
//! on the standard library strings with some additional properties
//! The crate exposes
//! 1. CheckString to validate if a string can safely turn to another type
//! 2. ConvertString to convert the string to another type
//! 3. StringConversionError a wrapper around rust errors 
//!    that can occur when parsing a type to another

pub mod errors;
pub mod check_string;
pub mod convert_string;

pub use crate::check_string::CheckString;
pub use crate::convert_string::ConvertString;
pub use crate::errors::StringConversionError;