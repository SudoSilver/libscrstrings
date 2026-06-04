### libscrstrings 

libscrstrings is a library that aims to make the already convenient 
`String` and `&str` types rust offers even more convenient without harming performance.

### Traits

The crate offers two traits `CheckString` and `ConvertString`.

`CheckString` offers:
    1. `.is_int()` returns true if the string it is called on is a valid 64 bit integer
    2. `.is_float()` returns true if the string it is called on is a valid 64 bit floating point integer 
    3. `.is_uint()` returns true if the string it is called on is a valid 64 bit unsigned integer
    4. `.is_bool()` returns true if the string it is called on is a valid boolean
for more information check `src/check_string.rs`

`ConvertString` offers:
    1. `.to_int()` attempts to convert the string to a 64 bit integer if it can not it returns an error 
    2. `.to_float()` attempts to convert the string to a 64 bit floating point integer if it can not it returns an error 
    3. `.to_uint()` attempts to convert the string to a 64 bit unsigned integer if it can not it returns an error 
    4. `.to_bool()` attempts to convert the string to a boolean if it can not it returns an error 
for more information check `src/convert_string.rs`

Both traits work both on `String` and `&str`. 

### Errors

When converting from a `String` or `&str` to another type some errors might occur 
if the type can not be converted.

1. InvalidInteger = the inputted string was not a valid 64 bit integer
2. InvalidUnsignedInteger = the inputted string was not a valid 64 bit unsigned integer
3. InvalidFloatingPointInteger = the inputted string was not a valid 64 bit floating point integer
4. InvalidBoolean = the inputted string was not a valid boolean

More information about the errors can be found in `src/errors.rs`.


### Developers Note

Contribution and peer review is always welcome as long as it is respectful and has good intentions. 
If you wish to contribute please check `CONTRIBUTORS.md`. If you spot any issues in the code please 
open an issue in github to bring it to contributors attention.