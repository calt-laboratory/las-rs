//! Types for defining named *Extra Bytes* (user-defined point attributes) in LAS.
//!
//! These types let you describe extra per-point attributes (e.g., an "rbl" float)
//! that can be laid out in the point record via `point::Format::extra_bytes` and,
//! in a follow-up step, described in an Extra Bytes VLR for interoperability.

/// Primitive data types supported for an Extra Bytes field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExtraBytesType {
    /// Unsigned 8-bit integer.
    U8,
    /// Unsigned 16-bit integer.
    U16,
    /// Unsigned 32-bit integer.
    U32,
    /// Unsigned 64-bit integer.
    U64,
    /// Signed 8-bit integer.
    I8,
    /// Signed 16-bit integer.
    I16,
    /// Signed 32-bit integer.
    I32,
    /// Signed 64-bit integer.
    I64,
    /// 32-bit IEEE-754 floating point.
    F32,
    /// 64-bit IEEE-754 floating point.
    F64,
}

impl ExtraBytesType {
    /// Returns the size in bytes of this type.
    #[inline]
    pub fn size_in_bytes(self) -> u16 {
        match self {
            ExtraBytesType::U8 | ExtraBytesType::I8 => 1,
            ExtraBytesType::U16 | ExtraBytesType::I16 => 2,
            ExtraBytesType::U32 | ExtraBytesType::I32 | ExtraBytesType::F32 => 4,
            ExtraBytesType::U64 | ExtraBytesType::I64 | ExtraBytesType::F64 => 8,
        }
    }
}

/// Describes a single user-defined attribute to be stored in Extra Bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtraBytesField {
    /// The attribute name as it should appear in tooling (e.g., `"rbl"`).
    pub name: String,
    /// The attribute's storage type.
    pub data_type: ExtraBytesType,
    /// Optional human-readable description.
    pub description: Option<String>,
}

impl ExtraBytesField {
    /// Creates a new `ExtraBytesField` with the given `name` and `data_type`.
    pub fn new<N: Into<String>>(name: N, data_type: ExtraBytesType) -> Self {
        Self {
            name: name.into(),
            data_type,
            description: None,
        }
    }

    /// Creates a new `ExtraBytesField` and sets a `description`.
    pub fn with_description<N: Into<String>, D: Into<String>>(
        name: N,
        data_type: ExtraBytesType,
        description: D,
    ) -> Self {
        Self {
            name: name.into(),
            data_type,
            description: Some(description.into()),
        }
    }
}
