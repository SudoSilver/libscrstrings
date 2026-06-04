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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_conversion_to_integer() {
        let valid_int = "45";
        let invalid_int = "hello";
        let valid_neg_int = "-45";
        let float = "3.14";
        let empty_string = "";
        
        assert_eq!(valid_int.to_int(), Ok(45));
        assert_eq!(valid_neg_int.to_int(), Ok(-45));
        
        assert!(invalid_int.to_int().is_err());
        assert!(float.to_int().is_err());
        assert!(empty_string.to_int().is_err()); 
    }
    #[test]
    fn test_conversion_to_floating_point_integer() {
        let valid_float = "3.14";
        let valid_neg_float = "-3.14";
        let invalid_float = "hello";
        let integer = "3";
        let empty_string = "";
        
        assert_eq!(valid_float.to_float(), Ok(3.14));
        assert_eq!(valid_neg_float.to_float(), Ok(-3.14));
        assert_eq!(integer.to_float(), Ok(3.0));
        
        assert!(invalid_float.to_float().is_err());
        assert!(empty_string.to_float().is_err());
    }
    #[test]
    fn test_conversion_to_unsigned_integer() {
        let valid_unsigned_int = "2022";
        let signed_int = "-2022";
        let invalid_usigned_int = "hello";
        let float = "3.14";
        let empty_string = "";

        assert_eq!(valid_unsigned_int.to_uint(), Ok(2022));
        
        assert!(signed_int.to_uint().is_err());
        assert!(invalid_usigned_int.to_uint().is_err());
        assert!(float.to_uint().is_err());
        assert!(empty_string.to_uint().is_err());
    }
    #[test]
    fn test_conversion_to_boolean() {
        let valid_bool_true = "true";
        let valid_bool_false = "false";
        let invalid_bool = "insert random text here";
        let empty_string = "";

        assert_eq!(valid_bool_false.to_bool(), Ok(false));
        assert_eq!(valid_bool_true.to_bool(), Ok(true));
        
        assert!(invalid_bool.to_bool().is_err());
        assert!(empty_string.to_bool().is_err());
    }
}