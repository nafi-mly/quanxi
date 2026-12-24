//! M0 e3: scalar GGUF KV value dispatch by gguf_type tag.
//! Tags and sizes are in llama.cpp/ggml/include/gguf.h + gguf.cpp (GGUF_TYPE_SIZE).
//! Copy to scratch/M0/e3_kv_value.rs, implement, run `rustc --test` on it.

#[derive(Debug, PartialEq)]
enum GgufValue {
    U8(u8),
    I8(i8),
    U16(u16),
    I16(i16),
    U32(u32),
    I32(i32),
    F32(f32),
    Bool(bool),
    Str(String),
    U64(u64),
    I64(i64),
    F64(f64),
    Other(u32),
}

fn parse_kv_value(tag: u32, bytes: &[u8], offset: &mut usize) -> Result<GgufValue, String> {
    let _ = (tag, bytes, offset);
    todo!("match on tag; for scalars decode little-endian from *offset and advance it; tag 8 is a GGUF string; tag 9 (array) may return Other(9) for now; unknown tag -> Err")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_scalars() {
        let mut off = 0;
        assert_eq!(parse_kv_value(0, &[7], &mut off).unwrap(), GgufValue::U8(7));
        assert_eq!(off, 1);
        assert_eq!(parse_kv_value(4, &[0x10, 0, 0, 0], &mut off).unwrap(), GgufValue::U32(16));
        assert_eq!(off, 5);
        assert_eq!(parse_kv_value(5, &[0xFB, 0xFF, 0xFF, 0xFF], &mut off).unwrap(), GgufValue::I32(-5));
        assert_eq!(off, 9);
        assert_eq!(parse_kv_value(7, &[1], &mut off).unwrap(), GgufValue::Bool(true));
        assert_eq!(off, 10);
        assert_eq!(parse_kv_value(10, &[9, 0, 0, 0, 0, 0, 0, 0], &mut off).unwrap(), GgufValue::U64(9));
        assert_eq!(off, 18);
    }

    #[test]
    fn parses_f32_and_string() {
        let mut off = 0;
        let v = parse_kv_value(6, &[0x00, 0x00, 0x80, 0x3F], &mut off).unwrap();
        assert_eq!(v, GgufValue::F32(1.0));
        let mut b = vec![2, 0, 0, 0, 0, 0, 0, 0];
        b.extend_from_slice(b"ok");
        assert_eq!(parse_kv_value(8, &b, &mut off).unwrap(), GgufValue::Str("ok".to_string()));
        assert_eq!(off, 14);
    }

    #[test]
    fn rejects_unknown_tag_and_truncation() {
        let mut off = 0;
        assert!(parse_kv_value(99, &[], &mut off).is_err());
        let mut off = 0;
        assert!(parse_kv_value(6, &[0, 0], &mut off).is_err());
    }
}
