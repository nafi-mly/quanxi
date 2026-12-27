//! Puzzle 4: GGUF header, metadata, tensor table, and tensor slicing.

use crate::cursor::CursorError;

/// Four-byte GGUF file magic.
pub const GGUF_MAGIC: [u8; 4] = *b"GGUF";

/// Oldest supported GGUF version.
pub const GGUF_VERSION_MIN: u32 = 1;

/// Newest supported GGUF version.
pub const GGUF_VERSION_MAX: u32 = 3;

/// Default tensor data alignment when `general.alignment` is absent.
pub const GGUF_DEFAULT_ALIGNMENT: u64 = 32;

/// GGML type id for 32-bit floats.
pub const GGML_TYPE_F32: u32 = 0;

/// GGML type id for 16-bit floats.
pub const GGML_TYPE_F16: u32 = 1;

/// GGML type id for Q8_0 blocks.
pub const GGML_TYPE_Q8_0: u32 = 8;

/// Metadata value type code for u8.
pub const GGUF_VALUE_TYPE_UINT8: u32 = 0;
/// Metadata value type code for i8.
pub const GGUF_VALUE_TYPE_INT8: u32 = 1;
/// Metadata value type code for u16.
pub const GGUF_VALUE_TYPE_UINT16: u32 = 2;
/// Metadata value type code for i16.
pub const GGUF_VALUE_TYPE_INT16: u32 = 3;
/// Metadata value type code for u32.
pub const GGUF_VALUE_TYPE_UINT32: u32 = 4;
/// Metadata value type code for i32.
pub const GGUF_VALUE_TYPE_INT32: u32 = 5;
/// Metadata value type code for f32.
pub const GGUF_VALUE_TYPE_FLOAT32: u32 = 6;
/// Metadata value type code for bool.
pub const GGUF_VALUE_TYPE_BOOL: u32 = 7;
/// Metadata value type code for UTF-8 string.
pub const GGUF_VALUE_TYPE_STRING: u32 = 8;
/// Metadata value type code for arrays.
pub const GGUF_VALUE_TYPE_ARRAY: u32 = 9;
/// Metadata value type code for u64.
pub const GGUF_VALUE_TYPE_UINT64: u32 = 10;
/// Metadata value type code for i64.
pub const GGUF_VALUE_TYPE_INT64: u32 = 11;
/// Metadata value type code for f64.
pub const GGUF_VALUE_TYPE_FLOAT64: u32 = 12;

/// Maximum tensor dimension count accepted by this parser.
pub const GGUF_MAX_TENSOR_DIMENSIONS: usize = 8;
/// Bytes per F32 tensor element.
pub const GGML_F32_SIZE_BYTES: u64 = 4;
/// Bytes per F16 tensor element.
pub const GGML_F16_SIZE_BYTES: u64 = 2;

/// One GGUF metadata key and value.
#[derive(Debug, Clone, PartialEq)]
pub struct MetadataEntry {
    /// Metadata key.
    pub key: String,
    /// Metadata value.
    pub value: MetadataValue,
}

/// A typed GGUF metadata value.
#[derive(Debug, Clone, PartialEq)]
pub enum MetadataValue {
    /// Unsigned 8-bit integer.
    Uint8(u8),
    /// Signed 8-bit integer.
    Int8(i8),
    /// Unsigned 16-bit integer.
    Uint16(u16),
    /// Signed 16-bit integer.
    Int16(i16),
    /// Unsigned 32-bit integer.
    Uint32(u32),
    /// Signed 32-bit integer.
    Int32(i32),
    /// 32-bit float.
    Float32(f32),
    /// Boolean.
    Bool(bool),
    /// UTF-8 string.
    String(String),
    /// Homogeneous array.
    Array {
        /// Element value type code.
        element_type: u32,
        /// Array elements.
        values: Vec<MetadataValue>,
    },
    /// Unsigned 64-bit integer.
    Uint64(u64),
    /// Signed 64-bit integer.
    Int64(i64),
    /// 64-bit float.
    Float64(f64),
}

/// One tensor table entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TensorInfo {
    /// Tensor name.
    pub name: String,
    /// Dimensions as stored in the GGUF table.
    pub dimensions: Vec<u64>,
    /// Raw GGML type id.
    pub ggml_type: u32,
    /// Byte offset relative to the start of the tensor data section.
    pub offset: u64,
}

impl TensorInfo {
    /// Total number of scalar elements in the tensor.
    pub fn element_count(&self) -> Result<u64, GgufError> {
        todo!("multiply dimensions with overflow checking")
    }

    /// Payload byte length for supported tensor types.
    pub fn byte_len(&self) -> Result<usize, GgufError> {
        todo!("compute bytes for F32, F16, and Q8_0; reject other types")
    }
}

/// Parsed GGUF file description.
#[derive(Debug, Clone)]
pub struct GgufFile {
    /// GGUF format version.
    pub version: u32,
    /// Tensor data alignment in bytes.
    pub alignment: u64,
    /// Metadata entries in file order.
    pub metadata: Vec<MetadataEntry>,
    /// Tensor table entries in file order.
    pub tensors: Vec<TensorInfo>,
    /// Offset of the tensor data section from the start of the file.
    pub data_offset: usize,
}

impl GgufFile {
    /// Parse a complete GGUF file buffer.
    pub fn parse(_bytes: &[u8]) -> Result<Self, GgufError> {
        todo!("parse header, metadata, tensor table, and data offset")
    }

    /// Look up a tensor by name.
    pub fn tensor(&self, _name: &str) -> Option<&TensorInfo> {
        todo!("find the first tensor with the requested name")
    }

    /// Bounds-checked slice of one tensor payload.
    pub fn tensor_slice<'a>(&self, _bytes: &'a [u8], _name: &str) -> Result<&'a [u8], GgufError> {
        todo!("compute the tensor byte range and slice the buffer")
    }
}

/// GGUF parsing errors.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GgufError {
    /// File does not start with `GGUF`.
    InvalidMagic,
    /// GGUF version is outside the supported range.
    UnsupportedVersion(u32),
    /// File ended before the expected field.
    UnexpectedEof,
    /// A metadata string was not valid UTF-8.
    InvalidUtf8,
    /// Metadata value type id is unknown.
    UnknownMetadataValueType(u32),
    /// Boolean metadata byte was not 0 or 1.
    InvalidBool(u8),
    /// String length cannot fit in memory.
    InvalidStringLength(u64),
    /// Alignment value is invalid.
    InvalidAlignment(u64),
    /// Tensor declared too many dimensions.
    TooManyTensorDimensions(usize),
    /// Integer arithmetic overflowed.
    ArithmeticOverflow,
    /// Tensor type is not supported by this operation.
    UnsupportedTensorType(u32),
    /// Q8_0 element count is not a multiple of 32.
    InvalidQ8_0ElementCount(u64),
    /// Named tensor was not found in the table.
    TensorNotFound(String),
    /// Metadata arrays are nested too deeply.
    ArrayNestingTooDeep,
}

impl From<CursorError> for GgufError {
    fn from(error: CursorError) -> Self {
        match error {
            CursorError::UnexpectedEof => Self::UnexpectedEof,
            CursorError::InvalidStringLength(length) => Self::InvalidStringLength(length),
            CursorError::InvalidUtf8 => Self::InvalidUtf8,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::q8_0::{Q8_0_BLOCK_BYTES, QK8_0};

    fn push_string(output: &mut Vec<u8>, value: &str) {
        output.extend_from_slice(&(value.len() as u64).to_le_bytes());
        output.extend_from_slice(value.as_bytes());
    }

    fn push_key(output: &mut Vec<u8>, key: &str, value_type: u32) {
        push_string(output, key);
        output.extend_from_slice(&value_type.to_le_bytes());
    }

    fn pad_to_alignment(output: &mut Vec<u8>, alignment: usize) {
        let padded_length = output.len().div_ceil(alignment) * alignment;
        output.resize(padded_length, 0xaa);
    }

    fn sample_gguf() -> (Vec<u8>, Vec<u8>) {
        let mut output = Vec::new();
        output.extend_from_slice(&GGUF_MAGIC);
        output.extend_from_slice(&3_u32.to_le_bytes());
        output.extend_from_slice(&1_u64.to_le_bytes());
        output.extend_from_slice(&3_u64.to_le_bytes());

        push_key(&mut output, "general.alignment", GGUF_VALUE_TYPE_UINT32);
        output.extend_from_slice(&(GGUF_DEFAULT_ALIGNMENT as u32).to_le_bytes());

        push_key(&mut output, "test.name", GGUF_VALUE_TYPE_STRING);
        push_string(&mut output, "quanxi");

        push_key(&mut output, "test.tags", GGUF_VALUE_TYPE_ARRAY);
        output.extend_from_slice(&GGUF_VALUE_TYPE_STRING.to_le_bytes());
        output.extend_from_slice(&2_u64.to_le_bytes());
        push_string(&mut output, "a");
        push_string(&mut output, "b");

        push_string(&mut output, "weights");
        output.extend_from_slice(&2_u32.to_le_bytes());
        output.extend_from_slice(&(QK8_0 as u64).to_le_bytes());
        output.extend_from_slice(&2_u64.to_le_bytes());
        output.extend_from_slice(&GGML_TYPE_Q8_0.to_le_bytes());
        output.extend_from_slice(&0_u64.to_le_bytes());

        pad_to_alignment(&mut output, GGUF_DEFAULT_ALIGNMENT as usize);

        let tensor_data = vec![0x11_u8; 2 * Q8_0_BLOCK_BYTES];
        output.extend_from_slice(&tensor_data);
        (output, tensor_data)
    }

    #[test]
    fn parses_metadata_tensor_table_and_data() {
        let (bytes, tensor_data) = sample_gguf();
        let gguf = GgufFile::parse(&bytes).expect("sample GGUF parses");

        assert_eq!(gguf.version, 3);
        assert_eq!(gguf.alignment, 32);
        assert_eq!(gguf.metadata.len(), 3);
        assert_eq!(
            gguf.metadata[1].value,
            MetadataValue::String("quanxi".to_owned())
        );
        assert_eq!(
            gguf.metadata[2].value,
            MetadataValue::Array {
                element_type: GGUF_VALUE_TYPE_STRING,
                values: vec![
                    MetadataValue::String("a".to_owned()),
                    MetadataValue::String("b".to_owned()),
                ],
            }
        );
        assert_eq!(gguf.tensors.len(), 1);

        let tensor = gguf.tensor("weights").expect("weights tensor exists");
        assert_eq!(tensor.dimensions, vec![QK8_0 as u64, 2]);
        assert_eq!(tensor.ggml_type, GGML_TYPE_Q8_0);
        assert_eq!(tensor.offset, 0);
        assert_eq!(tensor.element_count(), Ok(64));
        assert_eq!(tensor.byte_len(), Ok(tensor_data.len()));

        let slice = gguf
            .tensor_slice(&bytes, "weights")
            .expect("weights slice exists");
        assert_eq!(slice, tensor_data.as_slice());
    }

    #[test]
    fn parses_every_metadata_value_type() {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&GGUF_MAGIC);
        bytes.extend_from_slice(&3_u32.to_le_bytes());
        bytes.extend_from_slice(&0_u64.to_le_bytes());
        bytes.extend_from_slice(&13_u64.to_le_bytes());

        push_key(&mut bytes, "u8", GGUF_VALUE_TYPE_UINT8);
        bytes.push(7);
        push_key(&mut bytes, "i8", GGUF_VALUE_TYPE_INT8);
        bytes.extend_from_slice(&(-7_i8).to_le_bytes());
        push_key(&mut bytes, "u16", GGUF_VALUE_TYPE_UINT16);
        bytes.extend_from_slice(&300_u16.to_le_bytes());
        push_key(&mut bytes, "i16", GGUF_VALUE_TYPE_INT16);
        bytes.extend_from_slice(&(-300_i16).to_le_bytes());
        push_key(&mut bytes, "u32", GGUF_VALUE_TYPE_UINT32);
        bytes.extend_from_slice(&70_000_u32.to_le_bytes());
        push_key(&mut bytes, "i32", GGUF_VALUE_TYPE_INT32);
        bytes.extend_from_slice(&(-70_000_i32).to_le_bytes());
        push_key(&mut bytes, "f32", GGUF_VALUE_TYPE_FLOAT32);
        bytes.extend_from_slice(&0.5_f32.to_le_bytes());
        push_key(&mut bytes, "bool", GGUF_VALUE_TYPE_BOOL);
        bytes.push(1);
        push_key(&mut bytes, "str", GGUF_VALUE_TYPE_STRING);
        push_string(&mut bytes, "hi");
        push_key(&mut bytes, "arr", GGUF_VALUE_TYPE_ARRAY);
        bytes.extend_from_slice(&GGUF_VALUE_TYPE_UINT32.to_le_bytes());
        bytes.extend_from_slice(&2_u64.to_le_bytes());
        bytes.extend_from_slice(&1_u32.to_le_bytes());
        bytes.extend_from_slice(&2_u32.to_le_bytes());
        push_key(&mut bytes, "u64", GGUF_VALUE_TYPE_UINT64);
        bytes.extend_from_slice(&5_000_000_000_u64.to_le_bytes());
        push_key(&mut bytes, "i64", GGUF_VALUE_TYPE_INT64);
        bytes.extend_from_slice(&(-5_000_000_000_i64).to_le_bytes());
        push_key(&mut bytes, "f64", GGUF_VALUE_TYPE_FLOAT64);
        bytes.extend_from_slice(&1.25_f64.to_le_bytes());

        pad_to_alignment(&mut bytes, GGUF_DEFAULT_ALIGNMENT as usize);

        let gguf = GgufFile::parse(&bytes).expect("all metadata types parse");
        assert_eq!(gguf.alignment, GGUF_DEFAULT_ALIGNMENT);
        assert_eq!(
            gguf.metadata,
            vec![
                MetadataEntry {
                    key: "u8".to_owned(),
                    value: MetadataValue::Uint8(7),
                },
                MetadataEntry {
                    key: "i8".to_owned(),
                    value: MetadataValue::Int8(-7),
                },
                MetadataEntry {
                    key: "u16".to_owned(),
                    value: MetadataValue::Uint16(300),
                },
                MetadataEntry {
                    key: "i16".to_owned(),
                    value: MetadataValue::Int16(-300),
                },
                MetadataEntry {
                    key: "u32".to_owned(),
                    value: MetadataValue::Uint32(70_000),
                },
                MetadataEntry {
                    key: "i32".to_owned(),
                    value: MetadataValue::Int32(-70_000),
                },
                MetadataEntry {
                    key: "f32".to_owned(),
                    value: MetadataValue::Float32(0.5),
                },
                MetadataEntry {
                    key: "bool".to_owned(),
                    value: MetadataValue::Bool(true),
                },
                MetadataEntry {
                    key: "str".to_owned(),
                    value: MetadataValue::String("hi".to_owned()),
                },
                MetadataEntry {
                    key: "arr".to_owned(),
                    value: MetadataValue::Array {
                        element_type: GGUF_VALUE_TYPE_UINT32,
                        values: vec![MetadataValue::Uint32(1), MetadataValue::Uint32(2)],
                    },
                },
                MetadataEntry {
                    key: "u64".to_owned(),
                    value: MetadataValue::Uint64(5_000_000_000),
                },
                MetadataEntry {
                    key: "i64".to_owned(),
                    value: MetadataValue::Int64(-5_000_000_000),
                },
                MetadataEntry {
                    key: "f64".to_owned(),
                    value: MetadataValue::Float64(1.25),
                },
            ]
        );
    }

    #[test]
    fn computes_supported_tensor_byte_lengths() {
        let f32_tensor = TensorInfo {
            name: "f32".to_owned(),
            dimensions: vec![2, 3],
            ggml_type: GGML_TYPE_F32,
            offset: 0,
        };
        let f16_tensor = TensorInfo {
            name: "f16".to_owned(),
            dimensions: vec![2, 3],
            ggml_type: GGML_TYPE_F16,
            offset: 0,
        };
        let bad_q8 = TensorInfo {
            name: "bad".to_owned(),
            dimensions: vec![31],
            ggml_type: GGML_TYPE_Q8_0,
            offset: 0,
        };
        let unsupported = TensorInfo {
            name: "other".to_owned(),
            dimensions: vec![32],
            ggml_type: 99,
            offset: 0,
        };

        assert_eq!(f32_tensor.element_count(), Ok(6));
        assert_eq!(f32_tensor.byte_len(), Ok(24));
        assert_eq!(f16_tensor.byte_len(), Ok(12));
        assert_eq!(
            bad_q8.byte_len(),
            Err(GgufError::InvalidQ8_0ElementCount(31))
        );
        assert_eq!(
            unsupported.byte_len(),
            Err(GgufError::UnsupportedTensorType(99))
        );
    }

    #[test]
    fn rejects_invalid_headers_and_short_data() {
        assert!(matches!(
            GgufFile::parse(b"NOPE"),
            Err(GgufError::InvalidMagic)
        ));
        assert!(matches!(
            GgufFile::parse(&GGUF_MAGIC),
            Err(GgufError::UnexpectedEof)
        ));

        let mut unsupported = GGUF_MAGIC.to_vec();
        unsupported.extend_from_slice(&99_u32.to_le_bytes());
        assert!(matches!(
            GgufFile::parse(&unsupported),
            Err(GgufError::UnsupportedVersion(99))
        ));

        let (mut bytes, _) = sample_gguf();
        let gguf = GgufFile::parse(&bytes).expect("sample GGUF parses");
        assert_eq!(
            gguf.tensor_slice(&bytes, "missing"),
            Err(GgufError::TensorNotFound("missing".to_owned()))
        );

        bytes.truncate(bytes.len() - 1);
        assert_eq!(
            gguf.tensor_slice(&bytes, "weights"),
            Err(GgufError::UnexpectedEof)
        );
    }
}
