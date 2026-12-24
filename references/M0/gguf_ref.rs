//! M0 reference: minimal GGUF reader (header, metadata, tensor directory).
//!
//! Build/run from repo root (on the `references` branch):
//!   rustc --edition 2024 -O references/M0/gguf_ref.rs -o /tmp/gguf_ref
//!   /tmp/gguf_ref models/qwen2.5-coder-1.5b-instruct-q8_0.gguf
//!   rustc --edition 2024 --test references/M0/gguf_ref.rs -o /tmp/gguf_ref_test && /tmp/gguf_ref_test

use std::env;
use std::fs::File;
use std::io::{BufReader, Read};
use std::process::ExitCode;

const GGUF_MAGIC: u32 = 0x4655_4747; // "GGUF" little-endian
const DEFAULT_ALIGNMENT: u64 = 32;

struct Reader<R> {
    inner: R,
    pos: u64,
}

impl<R: Read> Reader<R> {
    fn new(inner: R) -> Self {
        Self { inner, pos: 0 }
    }

    fn read_exact(&mut self, buf: &mut [u8]) -> Result<(), String> {
        self.inner
            .read_exact(buf)
            .map_err(|e| format!("at byte {}: cannot read {} bytes: {e}", self.pos, buf.len()))?;
        self.pos += buf.len() as u64;
        Ok(())
    }

    fn u8(&mut self) -> Result<u8, String> {
        let mut b = [0u8; 1];
        self.read_exact(&mut b)?;
        Ok(b[0])
    }

    fn u16(&mut self) -> Result<u16, String> {
        let mut b = [0u8; 2];
        self.read_exact(&mut b)?;
        Ok(u16::from_le_bytes(b))
    }

    fn u32(&mut self) -> Result<u32, String> {
        let mut b = [0u8; 4];
        self.read_exact(&mut b)?;
        Ok(u32::from_le_bytes(b))
    }

    fn u64(&mut self) -> Result<u64, String> {
        let mut b = [0u8; 8];
        self.read_exact(&mut b)?;
        Ok(u64::from_le_bytes(b))
    }

    fn i8(&mut self) -> Result<i8, String> {
        Ok(self.u8()? as i8)
    }

    fn i16(&mut self) -> Result<i16, String> {
        Ok(self.u16()? as i16)
    }

    fn i32(&mut self) -> Result<i32, String> {
        Ok(self.u32()? as i32)
    }

    fn i64(&mut self) -> Result<i64, String> {
        Ok(self.u64()? as i64)
    }

    fn f32(&mut self) -> Result<f32, String> {
        Ok(f32::from_bits(self.u32()?))
    }

    fn f64(&mut self) -> Result<f64, String> {
        Ok(f64::from_bits(self.u64()?))
    }

    /// GGUF string: u64 byte length, then UTF-8 bytes (no NUL terminator).
    fn string(&mut self) -> Result<String, String> {
        let len = self.u64()?;
        let len_usize = usize::try_from(len).map_err(|_| format!("at byte {}: string too long: {len}", self.pos))?;
        let mut buf = vec![0u8; len_usize];
        self.read_exact(&mut buf)?;
        String::from_utf8(buf).map_err(|e| format!("at byte {}: invalid utf-8 string: {e}", self.pos))
    }

    /// Read and discard the next `n` bytes without holding them in memory.
    fn skip(&mut self, n: u64) -> Result<(), String> {
        let mut remaining = n;
        let mut buf = [0u8; 8192];
        while remaining > 0 {
            let take = remaining.min(buf.len() as u64) as usize;
            self.read_exact(&mut buf[..take])?;
            remaining -= take as u64;
        }
        Ok(())
    }
}

#[allow(dead_code)]
#[derive(Debug)]
enum Value {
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
    Array { elem_type: u32, count: u64 },
}

fn parse_value<R: Read>(r: &mut Reader<R>, value_type: u32) -> Result<Value, String> {
    let value = match value_type {
        0 => Value::U8(r.u8()?),
        1 => Value::I8(r.i8()?),
        2 => Value::U16(r.u16()?),
        3 => Value::I16(r.i16()?),
        4 => Value::U32(r.u32()?),
        5 => Value::I32(r.i32()?),
        6 => Value::F32(r.f32()?),
        7 => Value::Bool(r.u8()? != 0),
        8 => Value::Str(r.string()?),
        9 => {
            let elem_type = r.u32()?;
            let count = r.u64()?;
            skip_array(r, elem_type, count)?;
            Value::Array { elem_type, count }
        }
        10 => Value::U64(r.u64()?),
        11 => Value::I64(r.i64()?),
        12 => Value::F64(r.f64()?),
        other => return Err(format!("at byte {}: unknown gguf value type {other}", r.pos)),
    };
    Ok(value)
}

fn skip_array<R: Read>(r: &mut Reader<R>, elem_type: u32, count: u64) -> Result<(), String> {
    match elem_type {
        0 | 1 | 7 => r.skip(count),
        2 | 3 => r.skip(count * 2),
        4 | 5 | 6 => r.skip(count * 4),
        8 => {
            for _ in 0..count {
                let len = r.u64()?;
                r.skip(len)?;
            }
            Ok(())
        }
        9 => {
            for _ in 0..count {
                let inner_type = r.u32()?;
                let inner_count = r.u64()?;
                skip_array(r, inner_type, inner_count)?;
            }
            Ok(())
        }
        10 | 11 | 12 => r.skip(count * 8),
        other => Err(format!("at byte {}: unknown array element type {other}", r.pos)),
    }
}

#[derive(Debug)]
struct TensorInfo {
    name: String,
    dims: Vec<u64>,
    type_id: u32,
    offset: u64,
}

struct Gguf {
    version: u32,
    metadata: Vec<(String, Value)>,
    tensors: Vec<TensorInfo>,
    data_offset: u64,
}

fn align_up(pos: u64, alignment: u64) -> u64 {
    let remainder = pos % alignment;
    if remainder == 0 { pos } else { pos + (alignment - remainder) }
}

fn parse_gguf<R: Read>(r: &mut Reader<R>) -> Result<Gguf, String> {
    let magic = r.u32()?;
    if magic != GGUF_MAGIC {
        return Err(format!("not a GGUF file: magic 0x{magic:08X}"));
    }
    let version = r.u32()?;
    if version != 3 {
        return Err(format!("unsupported GGUF version {version} (expected 3)"));
    }
    let tensor_count = r.u64()?;
    let metadata_count = r.u64()?;

    let mut metadata = Vec::with_capacity(metadata_count.min(4096) as usize);
    for _ in 0..metadata_count {
        let key = r.string()?;
        let value_type = r.u32()?;
        let value = parse_value(r, value_type).map_err(|e| format!("metadata `{key}`: {e}"))?;
        metadata.push((key, value));
    }

    let mut tensors = Vec::with_capacity(tensor_count.min(4096) as usize);
    for _ in 0..tensor_count {
        let name = r.string()?;
        let n_dims = r.u32()?;
        if n_dims > 4 {
            return Err(format!("tensor `{name}` has {n_dims} dims (max 4 expected)"));
        }
        let mut dims = Vec::with_capacity(n_dims as usize);
        for _ in 0..n_dims {
            dims.push(r.u64()?);
        }
        let type_id = r.u32()?;
        let offset = r.u64()?;
        tensors.push(TensorInfo { name, dims, type_id, offset });
    }

    let alignment = metadata
        .iter()
        .find_map(|(k, v)| (k == "general.alignment").then(|| match v {
            Value::U32(a) => Some(u64::from(*a)),
            _ => None,
        }))
        .flatten()
        .unwrap_or(DEFAULT_ALIGNMENT);
    if alignment == 0 || !alignment.is_power_of_two() {
        return Err(format!("invalid alignment {alignment}"));
    }

    let data_offset = align_up(r.pos, alignment);
    Ok(Gguf { version, metadata, tensors, data_offset })
}

fn type_name(type_id: u32) -> &'static str {
    match type_id {
        0 => "F32",
        1 => "F16",
        2 => "Q4_0",
        3 => "Q4_1",
        6 => "Q5_0",
        7 => "Q5_1",
        8 => "Q8_0",
        9 => "Q8_1",
        10 => "Q2_K",
        11 => "Q3_K",
        12 => "Q4_K",
        13 => "Q5_K",
        14 => "Q6_K",
        15 => "Q8_K",
        24 => "I8",
        25 => "I16",
        26 => "I32",
        27 => "I64",
        28 => "F64",
        29 => "IQ1_M",
        30 => "BF16",
        _ => "UNKNOWN",
    }
}

fn value_type_name(tag: u32) -> &'static str {
    match tag {
        0 => "u8",
        1 => "i8",
        2 => "u16",
        3 => "i16",
        4 => "u32",
        5 => "i32",
        6 => "f32",
        7 => "bool",
        8 => "string",
        9 => "array",
        10 => "u64",
        11 => "i64",
        12 => "f64",
        _ => "unknown",
    }
}

fn print_summary(path: &str, g: &Gguf, file_size: u64) {
    println!("file: {path}");
    println!("size: {file_size} bytes");
    println!("magic: GGUF");
    println!("version: {}", g.version);
    println!("tensors: {}", g.tensors.len());
    println!("metadata: {} entries", g.metadata.len());
    println!("data_offset: {}", g.data_offset);

    println!("\n[metadata]");
    for (key, value) in &g.metadata {
        match value {
            Value::U8(v) => println!("{key} = {v}"),
            Value::I8(v) => println!("{key} = {v}"),
            Value::U16(v) => println!("{key} = {v}"),
            Value::I16(v) => println!("{key} = {v}"),
            Value::U32(v) => println!("{key} = {v}"),
            Value::I32(v) => println!("{key} = {v}"),
            Value::F32(v) => println!("{key} = {v}"),
            Value::Bool(v) => println!("{key} = {v}"),
            Value::U64(v) => println!("{key} = {v}"),
            Value::I64(v) => println!("{key} = {v}"),
            Value::F64(v) => println!("{key} = {v}"),
            Value::Str(s) if s.len() <= 120 => println!("{key} = {s:?}"),
            Value::Str(s) => println!("{key} = <string len={} bytes>", s.len()),
            Value::Array { elem_type, count } => {
                println!("{key} = <array<{}> count={count}>", value_type_name(*elem_type))
            }
        }
    }

    println!("\n[tensors]");
    println!("{:<4} {:<46} {:<7} {:<24} {}", "idx", "name", "type", "shape", "offset");
    for (i, t) in g.tensors.iter().enumerate() {
        let shape: Vec<u64> = t.dims.iter().rev().copied().collect();
        println!(
            "{i:<4} {:<46} {:<7} {:<24} {}",
            t.name,
            type_name(t.type_id),
            format!("{shape:?}"),
            t.offset
        );
    }
}

fn main() -> ExitCode {
    let Some(path) = env::args().nth(1) else {
        eprintln!("usage: gguf_ref <model.gguf>");
        return ExitCode::from(2);
    };
    let file = match File::open(&path) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("cannot open {path}: {e}");
            return ExitCode::from(1);
        }
    };
    let file_size = file.metadata().map(|m| m.len()).unwrap_or(0);
    let mut reader = Reader::new(BufReader::new(file));
    match parse_gguf(&mut reader) {
        Ok(g) => {
            print_summary(&path, &g, file_size);
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("parse error: {e}");
            ExitCode::from(1)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn alignment_rounds_up_to_multiple() {
        assert_eq!(align_up(0, 32), 0);
        assert_eq!(align_up(1, 32), 32);
        assert_eq!(align_up(32, 32), 32);
        assert_eq!(align_up(33, 32), 64);
    }

    #[test]
    fn reader_errors_do_not_panic_and_report_offset() {
        let mut r = Reader::new(Cursor::new(vec![1u8, 2, 3]));
        assert!(r.read_exact(&mut [0u8; 4]).is_err());
        let mut ok = Reader::new(Cursor::new(vec![1u8, 0, 0, 0]));
        assert_eq!(ok.u32().unwrap(), 1);
    }

    #[test]
    fn parses_string_and_skips_bad_magic() {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&2u64.to_le_bytes());
        bytes.extend_from_slice(b"hi");
        let mut r = Reader::new(Cursor::new(bytes));
        assert_eq!(r.string().unwrap(), "hi");
        assert_eq!(r.pos, 10);

        let mut bad = Reader::new(Cursor::new(vec![0u8; 8]));
        assert!(parse_gguf(&mut bad).is_err());
    }

    #[test]
    fn parses_minimal_gguf_header_without_metadata() {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&GGUF_MAGIC.to_le_bytes());
        bytes.extend_from_slice(&3u32.to_le_bytes());
        bytes.extend_from_slice(&0u64.to_le_bytes());
        bytes.extend_from_slice(&0u64.to_le_bytes());
        let mut r = Reader::new(Cursor::new(bytes));
        let g = parse_gguf(&mut r).unwrap();
        assert_eq!(g.version, 3);
        assert_eq!(g.data_offset, 32);
        assert!(g.tensors.is_empty());
    }
}
