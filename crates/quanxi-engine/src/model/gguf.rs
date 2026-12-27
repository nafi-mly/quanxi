//! GGUF v1 to v3 header, metadata, and tensor table parser.

use std::fmt;

use crate::backends::common::gpu_types::q8_0::{Q8_0_BLOCK_BYTES, QK8_0};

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

const MAX_TENSOR_DIMENSIONS: usize = 8;
const MAX_METADATA_ARRAY_DEPTH: u8 = 8;
const ALIGNMENT_METADATA_KEY: &str = "general.alignment";
const F32_SIZE_BYTES: u64 = 4;
const F16_SIZE_BYTES: u64 = 2;

const VALUE_TYPE_UINT8: u32 = 0;
const VALUE_TYPE_INT8: u32 = 1;
const VALUE_TYPE_UINT16: u32 = 2;
const VALUE_TYPE_INT16: u32 = 3;
const VALUE_TYPE_UINT32: u32 = 4;
const VALUE_TYPE_INT32: u32 = 5;
const VALUE_TYPE_FLOAT32: u32 = 6;
const VALUE_TYPE_BOOL: u32 = 7;
const VALUE_TYPE_STRING: u32 = 8;
const VALUE_TYPE_ARRAY: u32 = 9;
const VALUE_TYPE_UINT64: u32 = 10;
const VALUE_TYPE_INT64: u32 = 11;
const VALUE_TYPE_FLOAT64: u32 = 12;

/// One GGUF metadata key and value.
#[derive(Debug, Clone, PartialEq)]
pub struct MetadataEntry {
    key: String,
    value: MetadataValue,
}

impl MetadataEntry {
    /// Metadata key.
    pub fn key(&self) -> &str {
        &self.key
    }

    /// Metadata value.
    pub fn value(&self) -> &MetadataValue {
        &self.value
    }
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
        /// Element value type id.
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

impl MetadataValue {
    fn as_u64(&self) -> Option<u64> {
        match self {
            Self::Uint8(value) => Some(u64::from(*value)),
            Self::Uint16(value) => Some(u64::from(*value)),
            Self::Uint32(value) => Some(u64::from(*value)),
            Self::Uint64(value) => Some(*value),
            _ => None,
        }
    }
}

/// One tensor table entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TensorInfo {
    name: String,
    dimensions: Vec<u64>,
    ggml_type: u32,
    offset: u64,
}

impl TensorInfo {
    /// Tensor name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Tensor dimensions as stored in the GGUF table.
    pub fn dimensions(&self) -> &[u64] {
        &self.dimensions
    }

    /// Raw GGML type id.
    pub fn ggml_type(&self) -> u32 {
        self.ggml_type
    }

    /// Human-readable type name for supported types.
    pub fn type_name(&self) -> &'static str {
        match self.ggml_type {
            GGML_TYPE_F32 => "F32",
            GGML_TYPE_F16 => "F16",
            GGML_TYPE_Q8_0 => "Q8_0",
            _ => "UNKNOWN",
        }
    }

    /// Byte offset relative to the start of the tensor data section.
    pub fn offset(&self) -> u64 {
        self.offset
    }

    /// Total number of scalar elements in the tensor.
    pub fn element_count(&self) -> Result<u64, GgufError> {
        self.dimensions
            .iter()
            .try_fold(1_u64, |total, &dimension| total.checked_mul(dimension))
            .ok_or(GgufError::ArithmeticOverflow)
    }

    /// Byte length of the tensor payload for supported types.
    pub fn byte_len(&self) -> Result<usize, GgufError> {
        let elements = self.element_count()?;
        let bytes = match self.ggml_type {
            GGML_TYPE_F32 => elements.checked_mul(F32_SIZE_BYTES),
            GGML_TYPE_F16 => elements.checked_mul(F16_SIZE_BYTES),
            GGML_TYPE_Q8_0 => {
                let block_elements = QK8_0 as u64;
                if elements % block_elements != 0 {
                    return Err(GgufError::InvalidQ8_0ElementCount(elements));
                }
                let blocks = elements / block_elements;
                blocks.checked_mul(Q8_0_BLOCK_BYTES as u64)
            }
            other => return Err(GgufError::UnsupportedTensorType(other)),
        }
        .ok_or(GgufError::ArithmeticOverflow)?;
        usize::try_from(bytes).map_err(|_| GgufError::ArithmeticOverflow)
    }
}

/// Parsed GGUF file description.
#[derive(Debug, Clone)]
pub struct GgufFile {
    version: u32,
    alignment: u64,
    metadata: Vec<MetadataEntry>,
    tensors: Vec<TensorInfo>,
    data_offset: usize,
}

impl GgufFile {
    /// Parse a GGUF file from a complete byte buffer.
    pub fn parse(bytes: &[u8]) -> Result<Self, GgufError> {
        let mut cursor = Cursor::new(bytes);

        let magic = cursor.read_fixed::<4>()?;
        if magic != GGUF_MAGIC {
            return Err(GgufError::InvalidMagic);
        }

        let version = cursor.read_u32()?;
        if !(GGUF_VERSION_MIN..=GGUF_VERSION_MAX).contains(&version) {
            return Err(GgufError::UnsupportedVersion(version));
        }

        let tensor_count = cursor.read_u64()?;
        let metadata_count = cursor.read_u64()?;

        let mut metadata = Vec::new();
        for _ in 0..metadata_count {
            let key = cursor.read_string()?;
            let value_type = cursor.read_u32()?;
            let value = read_value(&mut cursor, value_type, 0)?;
            metadata.push(MetadataEntry { key, value });
        }

        let alignment = metadata
            .iter()
            .rev()
            .find(|entry| entry.key == ALIGNMENT_METADATA_KEY)
            .and_then(|entry| entry.value.as_u64())
            .unwrap_or(GGUF_DEFAULT_ALIGNMENT);
        if alignment == 0 {
            return Err(GgufError::InvalidAlignment(alignment));
        }

        let mut tensors = Vec::new();
        for _ in 0..tensor_count {
            let name = cursor.read_string()?;
            let dimension_count = cursor.read_u32()? as usize;
            if dimension_count > MAX_TENSOR_DIMENSIONS {
                return Err(GgufError::TooManyTensorDimensions(dimension_count));
            }

            let mut dimensions = Vec::with_capacity(dimension_count);
            for _ in 0..dimension_count {
                dimensions.push(cursor.read_u64()?);
            }

            let ggml_type = cursor.read_u32()?;
            let offset = cursor.read_u64()?;
            tensors.push(TensorInfo {
                name,
                dimensions,
                ggml_type,
                offset,
            });
        }

        let data_offset_u64 = align_up(cursor.position() as u64, alignment)?;
        let data_offset =
            usize::try_from(data_offset_u64).map_err(|_| GgufError::ArithmeticOverflow)?;
        if data_offset > bytes.len() {
            return Err(GgufError::UnexpectedEof);
        }

        Ok(Self {
            version,
            alignment,
            metadata,
            tensors,
            data_offset,
        })
    }

    /// GGUF format version.
    pub fn version(&self) -> u32 {
        self.version
    }

    /// Tensor data alignment in bytes.
    pub fn alignment(&self) -> u64 {
        self.alignment
    }

    /// All metadata entries in file order.
    pub fn metadata_entries(&self) -> &[MetadataEntry] {
        &self.metadata
    }

    /// Look up the last metadata value for a key.
    pub fn metadata_value(&self, key: &str) -> Option<&MetadataValue> {
        self.metadata
            .iter()
            .rev()
            .find(|entry| entry.key == key)
            .map(|entry| &entry.value)
    }

    /// All tensor table entries in file order.
    pub fn tensors(&self) -> &[TensorInfo] {
        &self.tensors
    }

    /// Look up a tensor by name.
    pub fn tensor(&self, name: &str) -> Option<&TensorInfo> {
        self.tensors.iter().find(|tensor| tensor.name == name)
    }

    /// Offset of the tensor data section from the start of the file.
    pub fn data_offset(&self) -> usize {
        self.data_offset
    }

    /// Slice the raw bytes of one tensor from the parsed file buffer.
    pub fn tensor_slice<'a>(&self, bytes: &'a [u8], name: &str) -> Result<&'a [u8], GgufError> {
        let tensor = self
            .tensor(name)
            .ok_or_else(|| GgufError::TensorNotFound(name.to_owned()))?;
        let byte_len = tensor.byte_len()?;

        let start_u64 = (self.data_offset as u64)
            .checked_add(tensor.offset)
            .ok_or(GgufError::ArithmeticOverflow)?;
        let end_u64 = start_u64
            .checked_add(byte_len as u64)
            .ok_or(GgufError::ArithmeticOverflow)?;
        let start = usize::try_from(start_u64).map_err(|_| GgufError::ArithmeticOverflow)?;
        let end = usize::try_from(end_u64).map_err(|_| GgufError::ArithmeticOverflow)?;

        bytes.get(start..end).ok_or(GgufError::UnexpectedEof)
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
    /// Q8_0 tensor element count is not a multiple of 32.
    InvalidQ8_0ElementCount(u64),
    /// Named tensor was not found in the table.
    TensorNotFound(String),
    /// Metadata arrays are nested too deeply.
    ArrayNestingTooDeep,
}

impl fmt::Display for GgufError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidMagic => write!(formatter, "invalid GGUF magic"),
            Self::UnsupportedVersion(version) => {
                write!(formatter, "unsupported GGUF version {version}")
            }
            Self::UnexpectedEof => write!(formatter, "unexpected end of GGUF file"),
            Self::InvalidUtf8 => write!(formatter, "GGUF string is not valid UTF-8"),
            Self::UnknownMetadataValueType(value_type) => {
                write!(formatter, "unknown metadata value type {value_type}")
            }
            Self::InvalidBool(byte) => write!(formatter, "invalid GGUF boolean byte {byte}"),
            Self::InvalidStringLength(length) => {
                write!(formatter, "invalid GGUF string length {length}")
            }
            Self::InvalidAlignment(alignment) => {
                write!(formatter, "invalid GGUF alignment {alignment}")
            }
            Self::TooManyTensorDimensions(count) => {
                write!(formatter, "tensor has too many dimensions: {count}")
            }
            Self::ArithmeticOverflow => write!(formatter, "GGUF size arithmetic overflowed"),
            Self::UnsupportedTensorType(ggml_type) => {
                write!(formatter, "unsupported tensor type {ggml_type}")
            }
            Self::InvalidQ8_0ElementCount(count) => {
                write!(
                    formatter,
                    "Q8_0 element count must be a multiple of 32, got {count}"
                )
            }
            Self::TensorNotFound(name) => write!(formatter, "tensor not found: {name}"),
            Self::ArrayNestingTooDeep => write!(formatter, "metadata arrays are nested too deeply"),
        }
    }
}

impl std::error::Error for GgufError {}

struct Cursor<'a> {
    bytes: &'a [u8],
    position: usize,
}

impl<'a> Cursor<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, position: 0 }
    }

    fn position(&self) -> usize {
        self.position
    }

    fn remaining(&self) -> usize {
        self.bytes.len() - self.position
    }

    fn read_exact(&mut self, length: usize) -> Result<&'a [u8], GgufError> {
        let end = self
            .position
            .checked_add(length)
            .ok_or(GgufError::UnexpectedEof)?;
        let slice = self
            .bytes
            .get(self.position..end)
            .ok_or(GgufError::UnexpectedEof)?;
        self.position = end;
        Ok(slice)
    }

    fn read_fixed<const N: usize>(&mut self) -> Result<[u8; N], GgufError> {
        let slice = self.read_exact(N)?;
        let mut output = [0_u8; N];
        output.copy_from_slice(slice);
        Ok(output)
    }

    fn read_u8(&mut self) -> Result<u8, GgufError> {
        Ok(self.read_fixed::<1>()?[0])
    }

    fn read_u16(&mut self) -> Result<u16, GgufError> {
        Ok(u16::from_le_bytes(self.read_fixed::<2>()?))
    }

    fn read_u32(&mut self) -> Result<u32, GgufError> {
        Ok(u32::from_le_bytes(self.read_fixed::<4>()?))
    }

    fn read_u64(&mut self) -> Result<u64, GgufError> {
        Ok(u64::from_le_bytes(self.read_fixed::<8>()?))
    }

    fn read_string(&mut self) -> Result<String, GgufError> {
        let length = self.read_u64()?;
        let length = usize::try_from(length).map_err(|_| GgufError::InvalidStringLength(length))?;
        let bytes = self.read_exact(length)?;
        String::from_utf8(bytes.to_vec()).map_err(|_| GgufError::InvalidUtf8)
    }
}

fn read_value(
    cursor: &mut Cursor<'_>,
    value_type: u32,
    depth: u8,
) -> Result<MetadataValue, GgufError> {
    match value_type {
        VALUE_TYPE_UINT8 => Ok(MetadataValue::Uint8(cursor.read_u8()?)),
        VALUE_TYPE_INT8 => Ok(MetadataValue::Int8(cursor.read_u8()? as i8)),
        VALUE_TYPE_UINT16 => Ok(MetadataValue::Uint16(cursor.read_u16()?)),
        VALUE_TYPE_INT16 => Ok(MetadataValue::Int16(i16::from_le_bytes(
            cursor.read_fixed::<2>()?,
        ))),
        VALUE_TYPE_UINT32 => Ok(MetadataValue::Uint32(cursor.read_u32()?)),
        VALUE_TYPE_INT32 => Ok(MetadataValue::Int32(i32::from_le_bytes(
            cursor.read_fixed::<4>()?,
        ))),
        VALUE_TYPE_FLOAT32 => Ok(MetadataValue::Float32(f32::from_le_bytes(
            cursor.read_fixed::<4>()?,
        ))),
        VALUE_TYPE_BOOL => match cursor.read_u8()? {
            0 => Ok(MetadataValue::Bool(false)),
            1 => Ok(MetadataValue::Bool(true)),
            other => Err(GgufError::InvalidBool(other)),
        },
        VALUE_TYPE_STRING => Ok(MetadataValue::String(cursor.read_string()?)),
        VALUE_TYPE_ARRAY => {
            let element_type = cursor.read_u32()?;
            let length = cursor.read_u64()?;
            if depth >= MAX_METADATA_ARRAY_DEPTH {
                return Err(GgufError::ArrayNestingTooDeep);
            }
            if length > cursor.remaining() as u64 {
                return Err(GgufError::UnexpectedEof);
            }
            let capacity =
                usize::try_from(length).map_err(|_| GgufError::InvalidStringLength(length))?;
            let mut values = Vec::with_capacity(capacity);
            for _ in 0..length {
                values.push(read_value(cursor, element_type, depth + 1)?);
            }
            Ok(MetadataValue::Array {
                element_type,
                values,
            })
        }
        VALUE_TYPE_UINT64 => Ok(MetadataValue::Uint64(cursor.read_u64()?)),
        VALUE_TYPE_INT64 => Ok(MetadataValue::Int64(i64::from_le_bytes(
            cursor.read_fixed::<8>()?,
        ))),
        VALUE_TYPE_FLOAT64 => Ok(MetadataValue::Float64(f64::from_le_bytes(
            cursor.read_fixed::<8>()?,
        ))),
        other => Err(GgufError::UnknownMetadataValueType(other)),
    }
}

fn align_up(value: u64, alignment: u64) -> Result<u64, GgufError> {
    let remainder = value % alignment;
    if remainder == 0 {
        Ok(value)
    } else {
        value
            .checked_add(alignment - remainder)
            .ok_or(GgufError::ArithmeticOverflow)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn push_string(output: &mut Vec<u8>, value: &str) {
        let length = u64::try_from(value.len()).expect("string length fits in u64");
        output.extend_from_slice(&length.to_le_bytes());
        output.extend_from_slice(value.as_bytes());
    }

    fn push_metadata_key(output: &mut Vec<u8>, key: &str, value_type: u32) {
        push_string(output, key);
        output.extend_from_slice(&value_type.to_le_bytes());
    }

    fn sample_gguf() -> (Vec<u8>, Vec<u8>) {
        let mut output = Vec::new();
        output.extend_from_slice(&GGUF_MAGIC);
        output.extend_from_slice(&3_u32.to_le_bytes());
        output.extend_from_slice(&1_u64.to_le_bytes());
        output.extend_from_slice(&3_u64.to_le_bytes());

        push_metadata_key(&mut output, ALIGNMENT_METADATA_KEY, VALUE_TYPE_UINT32);
        output.extend_from_slice(&(GGUF_DEFAULT_ALIGNMENT as u32).to_le_bytes());

        push_metadata_key(&mut output, "test.name", VALUE_TYPE_STRING);
        push_string(&mut output, "quanxi");

        push_metadata_key(&mut output, "test.tags", VALUE_TYPE_ARRAY);
        output.extend_from_slice(&VALUE_TYPE_STRING.to_le_bytes());
        output.extend_from_slice(&2_u64.to_le_bytes());
        push_string(&mut output, "a");
        push_string(&mut output, "b");

        push_string(&mut output, "weights");
        output.extend_from_slice(&2_u32.to_le_bytes());
        output.extend_from_slice(&(QK8_0 as u64).to_le_bytes());
        output.extend_from_slice(&2_u64.to_le_bytes());
        output.extend_from_slice(&GGML_TYPE_Q8_0.to_le_bytes());
        output.extend_from_slice(&0_u64.to_le_bytes());

        let alignment = GGUF_DEFAULT_ALIGNMENT as usize;
        let aligned_length = output.len().div_ceil(alignment) * alignment;
        output.resize(aligned_length, 0xaa);

        let tensor_data = vec![0x11_u8; 2 * Q8_0_BLOCK_BYTES];
        output.extend_from_slice(&tensor_data);
        (output, tensor_data)
    }

    #[test]
    fn parses_metadata_tensor_table_and_data() {
        let (bytes, tensor_data) = sample_gguf();
        let gguf = GgufFile::parse(&bytes).expect("sample GGUF parses");

        assert_eq!(gguf.version(), 3);
        assert_eq!(gguf.alignment(), GGUF_DEFAULT_ALIGNMENT);
        assert_eq!(gguf.metadata_entries().len(), 3);
        assert_eq!(
            gguf.metadata_value("test.name"),
            Some(&MetadataValue::String("quanxi".to_owned()))
        );
        assert_eq!(
            gguf.metadata_value("test.tags"),
            Some(&MetadataValue::Array {
                element_type: VALUE_TYPE_STRING,
                values: vec![
                    MetadataValue::String("a".to_owned()),
                    MetadataValue::String("b".to_owned()),
                ],
            })
        );

        assert_eq!(gguf.tensors().len(), 1);
        let tensor = gguf.tensor("weights").expect("weights tensor exists");
        assert_eq!(tensor.dimensions(), &[QK8_0 as u64, 2]);
        assert_eq!(tensor.ggml_type(), GGML_TYPE_Q8_0);
        assert_eq!(tensor.type_name(), "Q8_0");
        assert_eq!(tensor.byte_len(), Ok(tensor_data.len()));

        let slice = gguf
            .tensor_slice(&bytes, "weights")
            .expect("weights slice exists");
        assert_eq!(slice, tensor_data.as_slice());
    }

    #[test]
    fn rejects_invalid_header() {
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
    }

    #[test]
    fn rejects_missing_tensor_and_short_data() {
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
