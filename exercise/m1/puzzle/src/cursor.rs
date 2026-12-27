//! Puzzle 3: a bounds-checked byte cursor for GGUF parsing.

/// Errors returned by the byte cursor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CursorError {
    /// Fewer bytes remain than the read requires.
    UnexpectedEof,
    /// String length does not fit in memory.
    InvalidStringLength(u64),
    /// String bytes are not valid UTF-8.
    InvalidUtf8,
}

/// A forward-only cursor over a byte slice.
#[derive(Debug, Clone)]
pub struct Cursor<'a> {
    bytes: &'a [u8],
    position: usize,
}

impl<'a> Cursor<'a> {
    /// Create a cursor at the start of a byte slice.
    pub fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, position: 0 }
    }

    /// Current byte offset from the start of the slice.
    pub fn position(&self) -> usize {
        self.position
    }

    /// Number of unread bytes left.
    pub fn remaining(&self) -> usize {
        self.bytes.len() - self.position
    }

    /// Read exactly the requested number of bytes.
    pub fn read_bytes(&mut self, _length: usize) -> Result<&'a [u8], CursorError> {
        todo!("bounds-check and advance the cursor")
    }

    /// Read one unsigned byte.
    pub fn read_u8(&mut self) -> Result<u8, CursorError> {
        todo!("read one byte")
    }

    /// Read a little-endian u32.
    pub fn read_u32(&mut self) -> Result<u32, CursorError> {
        todo!("read four little-endian bytes")
    }

    /// Read a little-endian u64.
    pub fn read_u64(&mut self) -> Result<u64, CursorError> {
        todo!("read eight little-endian bytes")
    }

    /// Read a u64 length-prefixed UTF-8 string.
    pub fn read_string(&mut self) -> Result<String, CursorError> {
        todo!("read a length-prefixed string")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_integers_and_slices_in_order() {
        let mut bytes = Vec::new();
        bytes.push(0x2a);
        bytes.extend_from_slice(&1_u32.to_le_bytes());
        bytes.extend_from_slice(&5_u64.to_le_bytes());
        bytes.extend_from_slice(&[0xaa, 0xbb, 0xcc]);

        let mut cursor = Cursor::new(&bytes);
        assert_eq!(cursor.position(), 0);
        assert_eq!(cursor.remaining(), bytes.len());
        assert_eq!(cursor.read_u8(), Ok(0x2a));
        assert_eq!(cursor.read_u32(), Ok(1));
        assert_eq!(cursor.read_u64(), Ok(5));
        assert_eq!(cursor.read_bytes(3), Ok(&[0xaa, 0xbb, 0xcc][..]));
        assert_eq!(cursor.position(), bytes.len());
        assert_eq!(cursor.remaining(), 0);
    }

    #[test]
    fn reports_unexpected_eof() {
        let mut empty = Cursor::new(&[]);
        assert_eq!(empty.read_u8(), Err(CursorError::UnexpectedEof));
        assert_eq!(empty.read_u32(), Err(CursorError::UnexpectedEof));
        assert_eq!(empty.read_u64(), Err(CursorError::UnexpectedEof));
        assert_eq!(empty.read_bytes(1), Err(CursorError::UnexpectedEof));

        let bytes = [1_u8, 2_u8];
        let mut short = Cursor::new(&bytes);
        assert_eq!(short.read_bytes(3), Err(CursorError::UnexpectedEof));
    }

    #[test]
    fn reads_and_validates_strings() {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&3_u64.to_le_bytes());
        bytes.extend_from_slice(b"abc");

        let mut cursor = Cursor::new(&bytes);
        assert_eq!(cursor.read_string(), Ok("abc".to_owned()));
        assert_eq!(cursor.remaining(), 0);

        let mut invalid_utf8 = Vec::new();
        invalid_utf8.extend_from_slice(&1_u64.to_le_bytes());
        invalid_utf8.push(0xff);
        let mut invalid = Cursor::new(&invalid_utf8);
        assert_eq!(invalid.read_string(), Err(CursorError::InvalidUtf8));

        let truncated = 10_u64.to_le_bytes();
        let mut short = Cursor::new(&truncated);
        assert_eq!(short.read_string(), Err(CursorError::UnexpectedEof));
    }
}
