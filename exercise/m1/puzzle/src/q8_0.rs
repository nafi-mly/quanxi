//! Puzzle 2: Q8_0 block decoding and dequantization.

/// Number of quantized weights in one Q8_0 block.
pub const QK8_0: usize = 32;

/// Bytes used by the fp16 scale in a Q8_0 block.
pub const Q8_0_SCALE_BYTES: usize = 2;

/// Total bytes in one Q8_0 block.
pub const Q8_0_BLOCK_BYTES: usize = Q8_0_SCALE_BYTES + QK8_0;

/// A decoded Q8_0 block: one fp16 scale and 32 signed 8-bit weights.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Q8_0Block {
    /// Dequantized block scale.
    pub scale: f32,
    /// Signed 8-bit quantized weights.
    pub weights: [i8; QK8_0],
}

impl Q8_0Block {
    /// Decode one Q8_0 block from its little-endian byte layout.
    pub fn from_le_bytes(_bytes: &[u8; Q8_0_BLOCK_BYTES]) -> Self {
        todo!("decode the fp16 scale and 32 signed weights")
    }

    /// Dequantize the block into 32 f32 values.
    pub fn dequantize(&self) -> [f32; QK8_0] {
        todo!("multiply each quantized weight by the block scale")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_and_dequantizes_a_block() {
        let mut bytes = [0_u8; Q8_0_BLOCK_BYTES];
        bytes[..Q8_0_SCALE_BYTES].copy_from_slice(&0x3800_u16.to_le_bytes());
        for (index, byte) in bytes[Q8_0_SCALE_BYTES..].iter_mut().enumerate() {
            *byte = (index as i8 - 16) as u8;
        }

        let block = Q8_0Block::from_le_bytes(&bytes);
        assert_eq!(block.scale, 0.5);
        assert_eq!(block.weights[0], -16);
        assert_eq!(block.weights[16], 0);
        assert_eq!(block.weights[31], 15);

        let values = block.dequantize();
        assert_eq!(values[0], -8.0);
        assert_eq!(values[16], 0.0);
        assert_eq!(values[31], 7.5);
    }
}
