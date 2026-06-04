//! This module offers conversions from string to another type
//! Note that we convert to 64 bit numbers for performance as most processors follow a 64 bit architecture 
//! Converting to 64 bit numbers is also done for deterministic input output on any platform
use crate::errors::StringConversionError;

pub trait ConvertString {
    fn to_int(&self) -> Result<i64, StringConversionError>;
    fn to_uint(&self) -> Result<u64, StringConversionError>;
    fn to_float(&self) -> Result<f64, StringConversionError>;
    fn to_bool(&self) -> Result<bool, StringConversionError>;
}

impl ConvertString for str {
    fn to_int(&self) -> Result<i64, StringConversionError> {
        let result = match self.parse::<i64>() {
            Ok(res) => Ok(res),
            Err(e) => Err(StringConversionError::InvalidInteger { source: e }),
        };
        return result;
    }
    fn to_uint(&self) -> Result<u64, StringConversionError> {
        let result = match self.parse::<u64>() {
            Ok(res) => Ok(res),
            Err(e) => Err(StringConversionError::InvalidUnsignedInteger { source: e }),
        };
        return result;
    }
    fn to_float(&self) -> Result<f64, StringConversionError> {
        let result = match self.parse::<f64>() {
            Ok(res) => Ok(res),
            Err(e) => Err(StringConversionError::InvalidFloatingPointInteger { source: e }),
        };
        return result;
    }
    fn to_bool(&self) -> Result<bool, StringConversionError> {
        let result = match self.parse::<bool>() {
            Ok(res) => Ok(res),
            Err(e) => Err(StringConversionError::InvalidBoolean { source: e }),
        };
        return result;
    }
}