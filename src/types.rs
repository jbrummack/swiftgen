//! Swift's type grammar, modeled as a Rust enum.

use std::fmt;

/// A Swift type reference (as it would appear after a `:` in a declaration).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SwiftType {
    Int,
    Int8,
    Int16,
    Int32,
    Int64,
    UInt,
    Float,
    Double,
    Bool,
    String,
    Character,
    /// Foundation's `UUID` type.
    Uuid,
    Void,
    /// Any user-defined nominal type: a struct, class, enum, protocol, or
    /// external framework type, referenced by name (e.g. "Person", "Codable").
    Custom(String),
    /// `Wrapped?`
    Optional(Box<SwiftType>),
    /// `[Element]`
    Array(Box<SwiftType>),
    /// `[Key: Value]`
    Dictionary(Box<SwiftType>, Box<SwiftType>),
    /// `(A, B, C)`
    Tuple(Vec<SwiftType>),
    /// `Name<Arg1, Arg2>` for generic instantiations, e.g. `Result<Int, Error>`.
    Generic(String, Vec<SwiftType>),
}

impl SwiftType {
    pub fn custom<S: Into<String>>(name: S) -> SwiftType {
        SwiftType::Custom(name.into())
    }

    pub fn optional(self) -> SwiftType {
        SwiftType::Optional(Box::new(self))
    }

    pub fn array(element: SwiftType) -> SwiftType {
        SwiftType::Array(Box::new(element))
    }

    pub fn dictionary(key: SwiftType, value: SwiftType) -> SwiftType {
        SwiftType::Dictionary(Box::new(key), Box::new(value))
    }

    pub fn tuple(members: Vec<SwiftType>) -> SwiftType {
        SwiftType::Tuple(members)
    }

    pub fn generic<S: Into<String>>(name: S, args: Vec<SwiftType>) -> SwiftType {
        SwiftType::Generic(name.into(), args)
    }

    /// True if this type is already `Optional` at the top level.
    pub fn is_optional(&self) -> bool {
        matches!(self, SwiftType::Optional(_))
    }
}

impl fmt::Display for SwiftType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SwiftType::Int => write!(f, "Int"),
            SwiftType::Int8 => write!(f, "Int8"),
            SwiftType::Int16 => write!(f, "Int16"),
            SwiftType::Int32 => write!(f, "Int32"),
            SwiftType::Int64 => write!(f, "Int64"),
            SwiftType::UInt => write!(f, "UInt"),
            SwiftType::Float => write!(f, "Float"),
            SwiftType::Double => write!(f, "Double"),
            SwiftType::Bool => write!(f, "Bool"),
            SwiftType::String => write!(f, "String"),
            SwiftType::Character => write!(f, "Character"),
            SwiftType::Uuid => write!(f, "UUID"),
            SwiftType::Void => write!(f, "Void"),
            SwiftType::Custom(name) => write!(f, "{}", name),
            SwiftType::Optional(inner) => write!(f, "{}?", inner),
            SwiftType::Array(inner) => write!(f, "[{}]", inner),
            SwiftType::Dictionary(k, v) => write!(f, "[{}: {}]", k, v),
            SwiftType::Tuple(members) => {
                write!(f, "(")?;
                for (i, m) in members.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{}", m)?;
                }
                write!(f, ")")
            }
            SwiftType::Generic(name, args) => {
                write!(f, "{}<", name)?;
                for (i, a) in args.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{}", a)?;
                }
                write!(f, ">")
            }
        }
    }
}
