//! This module contains ways to check if a string can be safely converted to another type
//! Note that for floating point integers, integers, unsigned integers we assume 64 bit numbers
//! Assuming 64 bit numbers is done for performance as most modern processors are of the 64 bit architecture
//! It is also done to ensure every input will give the same output no matter the platform

pub trait CheckString {
    fn is_bool(&self) -> bool;
    fn is_int(&self) -> bool;
    fn is_float(&self) -> bool;
    fn is_uint(&self) -> bool;
}

impl CheckString for str {
    fn is_bool(&self) -> bool {
        if self == "true" || self == "false" {
            return true;
        }
        return false;
    }

    fn is_int(&self) -> bool {
        return self.parse::<i64>().is_ok();
    }

    fn is_float(&self) -> bool {
        return self.parse::<f64>().is_ok();
    }

    fn is_uint(&self) -> bool {
        return self.parse::<u64>().is_ok();
    }
}

#[cfg(test)]
mod tests {
    use super::CheckString;

    #[test]
    fn test_is_bool() {
        let valid_bool_true = "true";
        let valid_bool_false = "false";
        let invalid_bool = "insert random text here";
        let empty_string = "";

        assert!(valid_bool_false.is_bool());
        assert!(valid_bool_true.is_bool());
        assert_eq!(invalid_bool.is_bool(), false);
        assert_eq!(empty_string.is_bool(), false);
    }
    #[test]
    fn test_is_int() {
        let valid_int = "45";
        let invalid_int = "hello";
        let valid_neg_int = "-45";
        let float = "3.14";
        let empty_string = "";
        
        assert!(valid_int.is_int());
        assert!(valid_neg_int.is_int());
        assert_eq!(invalid_int.is_int(), false);
        assert_eq!(float.is_int(), false);
        assert_eq!(empty_string.is_int(), false);
    }
    #[test]
    fn test_is_float() {
        let valid_float = "3.14";
        let valid_neg_float = "-3.14";
        let invalid_float = "hello";
        let integer = "3";
        let empty_string = "";
        
        assert!(valid_float.is_float());
        assert!(valid_neg_float.is_float());
        assert!(integer.is_float());
        assert_eq!(invalid_float.is_float(), false);
        assert_eq!(empty_string.is_float(), false);
    }
    #[test]
    fn test_is_unsigned_int() {
        let valid_unsigned_int = "2022";
        let signed_int = "-2022";
        let invalid_usigned_int = "hello";
        let float = "3.14";
        let empty_string = "";

        assert!(valid_unsigned_int.is_uint());
        assert_eq!(signed_int.is_uint(), false);
        assert_eq!(invalid_usigned_int.is_uint(), false);
        assert_eq!(float.is_uint(), false);
        assert_eq!(empty_string.is_uint(), false);
    }
}