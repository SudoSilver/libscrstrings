//! This module defines all errors the library can return 
//! Opted for manually configuring the errors for the sake of less dependencies
use std::fmt::{Display, Formatter, Result as FmtResult};
use std::num::{ParseFloatError, ParseIntError};
use std::str::ParseBoolError;

#[derive(Debug, PartialEq)]
pub enum StringConversionError {
    /// Error source: std::num::ParseIntError
    /// Cause: Tried to convert a non integer string to an integer
    /// Note: integer may have been above 64 bits
    InvalidInteger {
        source: ParseIntError,
    },
    /// Error source: std::num::ParseFloatError
    /// Cause: Tried to convert a non floating point integer string to a floating point integer
    /// Note: floating point integer may have been above 64 bits
    InvalidFloatingPointInteger {
        source: ParseFloatError,
    },
    /// Error source: std::str::ParseBoolError
    /// Cause: Tried to convert a non boolean string to a boolean
    InvalidBoolean {
        source: ParseBoolError,
    },
    /// Error source: std::num::ParseIntError
    /// Cause: Tried to convert a non unsigned integer string to an unsigned integer
    /// Note: unsigned integer may have been above 64 bits
    InvalidUnsignedInteger {
        source: ParseIntError,
    },
}

impl Display for StringConversionError {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            Self::InvalidInteger { source } => {
                return write!(f, "[ERROR]: Failed to parse token to a 64 bit integer: {}", source);
            },
            Self::InvalidFloatingPointInteger { source } => {
                return write!(f, "[ERROR]: Failed to parse token to a 64 bit floating point integer: {}", source);
            },
            Self::InvalidUnsignedInteger { source } => {
                return write!(f, "[ERROR]: Failed to parse token to a 64 bit unsigned integer: {}", source);
            },
            Self::InvalidBoolean { source } => {
                return write!(f, "[ERROR]: Failed to parse token to a boolean: {}", source);
            },
        }
    }
}

impl std::error::Error for StringConversionError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::InvalidInteger { source } => {
                return Some(source);
            }
            Self::InvalidFloatingPointInteger { source } => {
                return Some(source);
            }
            Self::InvalidBoolean { source } => {
                return Some(source);
            }
            Self::InvalidUnsignedInteger { source } => {
                return Some(source);
            }
        }
    }
}