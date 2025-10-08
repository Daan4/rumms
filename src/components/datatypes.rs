/// Defines MMS data types.
use chrono::{DateTime, Utc};

pub type Boolean = bool;
pub type BitString = Vec<bool>;
pub type BooleanArray = Vec<bool>;
pub type Integer8 = i8;
pub type Integer16 = i16;
pub type Integer32 = i32;
pub type Integer64 = i64;
pub type Integer128 = i128;
pub type Unsigned8 = u8;
pub type Unsigned16 = u16;
pub type Unsigned32 = u32;
pub type Unsigned64 = u64;
pub type Unsigned128 = u128;
pub type Float32 = f32;
pub type Float64 = f64;
pub type Real = f64; // This should be ISO 8824 float?
pub type OctetString = Vec<u8>;
pub type VisibleString = String; // This should be ISO 10646 string?
pub type GeneralizedTime = DateTime<Utc>; // This should be ISO 8824 time in ms resolution of date and time
pub type BinaryTime = Vec<u8>; // This is a time format specified by MMS and represents either 1) time of day by a value which is equal to the number of milliseconds from midnight or 2) date and time by a value that is equal to the time of day and the number of days since January 1, 1984.
pub type BCD = Vec<u8>; // Binary Coded Decimal format is where four-bits are used to hold a binary value of a single digit of zero to ten. The size parameter is the number of decimal digits that the BCD value can represent.

pub struct ObjectIdentifier(String); // Special class of object defined by ISO 8824 to define network objects.
pub struct InvalidIdentifierError;
impl ObjectIdentifier {
    pub fn new(id: &str) -> Result<Self, InvalidIdentifierError> {
        if is_valid_identifier(id) {
            Ok(ObjectIdentifier(id.to_string()))
        } else {
            Err(InvalidIdentifierError)
        }
    }
}

const VALID_IDENTIFIER_CHARS: &str = "AaBbCcDdEeFfGgHhIiJjKkLlMmNnOoPpQqRrSsTtUuVvWwXxYyZz0123456789_$";

pub fn is_valid_identifier(name: &str) -> bool {
    if name.is_empty() || name.len() > 32 {
        return false;
    } 
    for c in name.chars() {
        if !VALID_IDENTIFIER_CHARS.contains(c) {
            return false;
        }
    }
    true
}


pub enum MmsType {
    Boolean(Boolean),
    BitString(BitString),
    BooleanArray(BooleanArray),
    Integer8(Integer8),
    Integer16(Integer16),
    Integer32(Integer32),
    Integer64(Integer64),
    Integer128(Integer128),
    Unsigned8(Unsigned8),
    Unsigned16(Unsigned16),
    Unsigned32(Unsigned32),
    Unsigned64(Unsigned64),
    Unsigned128(Unsigned128),
    Float32(Float32),
    Float64(Float64),
    Real(Real),
    OctetString(OctetString),
    VisibleString(VisibleString),
    GeneralizedTime(GeneralizedTime),
    BinaryTime(BinaryTime),
    BCD(BCD),
    ObjectIdentifier(ObjectIdentifier),
}
