//! Q8_0 block layout shared by CPU and GPU backends.

/// Number of quantized weights in one Q8_0 block.
pub const QK8_0: usize = 32;

/// Number of bytes used by the Q8_0 scale.
pub const Q8_0_SCALE_BYTES: usize = 2;

/// Total bytes in one Q8_0 block: one fp16 scale followed by 32 int8 weights.
pub const Q8_0_BLOCK_BYTES: usize = Q8_0_SCALE_BYTES + QK8_0;

const F16_SIGN_MASK: u16 = 0x8000;
const F16_EXPONENT_MASK: u16 = 0x7c00;
const F16_MANTISSA_MASK: u16 = 0x03ff;
const F16_EXPONENT_INF_NAN: u16 = 0x1f;
const F16_EXPONENT_BIAS: i32 = 15;
const F16_MANTISSA_BITS: u32 = 10;
const F32_EXPONENT_BIAS: i32 = 127;
const F32_SIGN_SHIFT: u32 = 16;
const F32_EXPONENT_SHIFT: u32 = 23;
const F32_MANTISSA_SHIFT: u32 = 13;
const F32_INFINITY_BITS: u32 = 0x7f80_0000;
const F32_QUIET_NAN_BITS: u32 = 0x7fc0_0000;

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
    pub fn from_le_bytes(bytes: &[u8; Q8_0_BLOCK_BYTES]) -> Self {
        let scale_bits = u16::from_le_bytes([bytes[0], bytes[1]]);
        let mut weights = [0_i8; QK8_0];
        for (dst, src) in weights.iter_mut().zip(&bytes[Q8_0_SCALE_BYTES..]) {
            *dst = *src as i8;
        }
        Self {
            scale: f16_to_f32(scale_bits),
            weights,
        }
    }

    /// Dequantize the block into 32 f32 values.
    pub fn dequantize(&self) -> [f32; QK8_0] {
        self.weights.map(|weight| self.scale * f32::from(weight))
    }
}

/// Convert IEEE 754 binary16 bits to an f32.
pub fn f16_to_f32(bits: u16) -> f32 {
    let sign = u32::from(bits & F16_SIGN_MASK) << F32_SIGN_SHIFT;
    let exponent = (bits & F16_EXPONENT_MASK) >> F16_MANTISSA_BITS;
    let mantissa = u32::from(bits & F16_MANTISSA_MASK);

    let f32_bits = if exponent == 0 {
        if mantissa == 0 {
            sign
        } else {
            let mut normalized = mantissa;
            let mut unbiased_exponent = 1 - F16_EXPONENT_BIAS;
            while normalized & (1 << F16_MANTISSA_BITS) == 0 {
                normalized <<= 1;
                unbiased_exponent -= 1;
            }
            normalized &= u32::from(F16_MANTISSA_MASK);
            let f32_exponent = (unbiased_exponent + F32_EXPONENT_BIAS) as u32;
            sign | (f32_exponent << F32_EXPONENT_SHIFT) | (normalized << F32_MANTISSA_SHIFT)
        }
    } else if exponent == F16_EXPONENT_INF_NAN {
        if mantissa == 0 {
            sign | F32_INFINITY_BITS
        } else {
            sign | F32_QUIET_NAN_BITS | (mantissa << F32_MANTISSA_SHIFT)
        }
    } else {
        let f32_exponent = (i32::from(exponent) - F16_EXPONENT_BIAS + F32_EXPONENT_BIAS) as u32;
        sign | (f32_exponent << F32_EXPONENT_SHIFT) | (mantissa << F32_MANTISSA_SHIFT)
    };

    f32::from_bits(f32_bits)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_half_precision_values() {
        assert_eq!(f16_to_f32(0x0000), 0.0);
        assert_eq!(f16_to_f32(0x8000), -0.0);
        assert_eq!(f16_to_f32(0x3c00), 1.0);
        assert_eq!(f16_to_f32(0x4000), 2.0);
        assert_eq!(f16_to_f32(0xbc00), -1.0);
        assert_eq!(f16_to_f32(0x3800), 0.5);
        assert_eq!(f16_to_f32(0x0001), 2.0_f32.powi(-24));
        assert_eq!(f16_to_f32(0x0400), 2.0_f32.powi(-14));
        assert!(f16_to_f32(0x7c00).is_infinite());
        assert!(f16_to_f32(0x7e00).is_nan());
    }

    #[test]
    fn decodes_and_dequantizes_q8_0_block() {
        let mut bytes = [0_u8; Q8_0_BLOCK_BYTES];
        bytes[..Q8_0_SCALE_BYTES].copy_from_slice(&0x3800_u16.to_le_bytes());
        for (index, byte) in bytes[Q8_0_SCALE_BYTES..].iter_mut().enumerate() {
            *byte = (index as i8 - 16) as u8;
        }

        let block = Q8_0Block::from_le_bytes(&bytes);
        assert_eq!(block.scale, 0.5);
        assert_eq!(block.weights[0], -16);
        assert_eq!(block.weights[31], 15);

        let values = block.dequantize();
        assert_eq!(values[0], -8.0);
        assert_eq!(values[31], 7.5);
    }
}
