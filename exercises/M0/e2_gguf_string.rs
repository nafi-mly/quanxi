//! M0 e2: GGUF string = u64 LE length, then that many bytes of UTF-8.
//! Copy to scratch/M0/e2_gguf_string.rs, implement, run `rustc --test` on it.

fn read_gguf_string(bytes: &[u8], offset: &mut usize) -> Result<String, String> {
    let _ = (bytes, offset);
    todo!("read u64 length at *offset, then that many UTF-8 bytes; advance *offset past the string")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_length_prefixed_string() {
        let mut b = vec![3, 0, 0, 0, 0, 0, 0, 0]; // len = 3 (u64 LE)
        b.extend_from_slice(b"abc");
        b.extend_from_slice(&[0xAA, 0xBB]);
        let mut off = 0;
        assert_eq!(read_gguf_string(&b, &mut off).as_deref(), Ok("abc"));
        assert_eq!(off, 11);
    }

    #[test]
    fn reads_empty_string_and_following() {
        let mut b = vec![0, 0, 0, 0, 0, 0, 0, 0];
        b.extend_from_slice(&[2, 0, 0, 0, 0, 0, 0, 0, b'h', b'i']);
        let mut off = 0;
        assert_eq!(read_gguf_string(&b, &mut off).as_deref(), Ok(""));
        assert_eq!(off, 8);
        assert_eq!(read_gguf_string(&b, &mut off).as_deref(), Ok("hi"));
        assert_eq!(off, 18);
    }

    #[test]
    fn rejects_truncated() {
        let mut b = vec![10, 0, 0, 0, 0, 0, 0, 0];
        b.extend_from_slice(b"abc");
        let mut off = 0;
        assert!(read_gguf_string(&b, &mut off).is_err());
        let mut b2 = vec![1, 0, 0, 0];
        let mut off = 0;
        assert!(read_gguf_string(&b2, &mut off).is_err());
    }
}
