//! Puzzle 1: IEEE 754 binary16 to f32 conversion.

/// Convert IEEE 754 binary16 bits to an f32.
pub fn f16_to_f32(_bits: u16) -> f32 {
    todo!("decode a half-precision value into f32")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_zeros_and_normal_values() {
        assert_eq!(f16_to_f32(0x0000), 0.0);
        assert_eq!(f16_to_f32(0x8000).to_bits(), (-0.0_f32).to_bits());
        assert_eq!(f16_to_f32(0x3c00), 1.0);
        assert_eq!(f16_to_f32(0x4000), 2.0);
        assert_eq!(f16_to_f32(0xbc00), -1.0);
        assert_eq!(f16_to_f32(0x3800), 0.5);
        assert_eq!(f16_to_f32(0x7bff), 65504.0);
    }

    #[test]
    fn decodes_subnormal_and_special_values() {
        assert_eq!(f16_to_f32(0x0001), 2.0_f32.powi(-24));
        assert_eq!(f16_to_f32(0x0400), 2.0_f32.powi(-14));
        assert!(f16_to_f32(0x7c00).is_infinite());
        assert!(f16_to_f32(0x7c00).is_sign_positive());
        assert!(f16_to_f32(0xfc00).is_infinite());
        assert!(f16_to_f32(0xfc00).is_sign_negative());
        assert!(f16_to_f32(0x7e00).is_nan());
    }
}
