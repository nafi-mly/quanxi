//! M0 e1: bounds-checked little-endian reads from a byte slice.
//! Copy to scratch/M0/e1_read_le.rs, implement, run `rustc --test` on it.

fn read_u32_le(bytes: &[u8], offset: usize) -> Result<u32, String> {
    let _ = (bytes, offset);
    todo!("read 4 bytes at offset as little-endian u32; Err on out-of-bounds")
}

fn read_u64_le(bytes: &[u8], offset: usize) -> Result<u64, String> {
    let _ = (bytes, offset);
    todo!("read 8 bytes at offset as little-endian u64; Err on out-of-bounds")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_le_values() {
        let b = [0x47, 0x47, 0x55, 0x46, 0x03, 0x00, 0x00, 0x00];
        assert_eq!(read_u32_le(&b, 0), Ok(0x4655_4747));
        assert_eq!(read_u32_le(&b, 4), Ok(3));
        assert_eq!(read_u64_le(&b, 0), Ok(0x0000_0003_4655_4747));
    }

    #[test]
    fn rejects_out_of_bounds() {
        let b = [1, 2, 3];
        assert!(read_u32_le(&b, 0).is_err());
        assert!(read_u64_le(&b, 0).is_err());
        assert!(read_u32_le(&b, 1).is_err());
    }
}
