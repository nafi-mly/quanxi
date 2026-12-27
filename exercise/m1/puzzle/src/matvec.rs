//! Puzzle 5: scalar CPU Q8_0 matvec.

use std::fmt;

use crate::q8_0::QK8_0;

/// Errors returned by Q8_0 matvec validation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MatvecError {
    /// Columns must be a nonzero multiple of 32.
    InvalidColumns(usize),
    /// Dimension arithmetic overflowed.
    DimensionsOverflow,
    /// Input vector has the wrong length.
    InputLength {
        /// Required number of input values.
        expected: usize,
        /// Actual number of input values.
        actual: usize,
    },
    /// Output vector has the wrong length.
    OutputLength {
        /// Required number of output values.
        expected: usize,
        /// Actual number of output values.
        actual: usize,
    },
    /// Weight buffer has the wrong byte length.
    WeightLength {
        /// Required number of bytes.
        expected: usize,
        /// Actual number of bytes.
        actual: usize,
    },
}

impl fmt::Display for MatvecError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidColumns(columns) => {
                write!(
                    formatter,
                    "columns must be a nonzero multiple of {QK8_0}, got {columns}"
                )
            }
            Self::DimensionsOverflow => write!(formatter, "matvec dimensions overflowed"),
            Self::InputLength { expected, actual } => {
                write!(formatter, "input length must be {expected}, got {actual}")
            }
            Self::OutputLength { expected, actual } => {
                write!(formatter, "output length must be {expected}, got {actual}")
            }
            Self::WeightLength { expected, actual } => {
                write!(
                    formatter,
                    "weight length must be {expected} bytes, got {actual}"
                )
            }
        }
    }
}

impl std::error::Error for MatvecError {}

/// Multiply a row-major Q8_0 matrix by an f32 vector on the CPU.
pub fn matvec_q8_0(
    _weights: &[u8],
    _rows: usize,
    _columns: usize,
    _input: &[f32],
    _output: &mut [f32],
) -> Result<(), MatvecError> {
    todo!("validate shapes and compute each output row in blocks of 32")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::q8_0::Q8_0_BLOCK_BYTES;

    fn push_block(weights: &mut Vec<u8>, scale_bits: u16, quantized: &[i8; QK8_0]) {
        weights.extend_from_slice(&scale_bits.to_le_bytes());
        for &value in quantized {
            weights.push(value as u8);
        }
    }

    fn pattern(function: impl Fn(usize) -> i32) -> [i8; QK8_0] {
        std::array::from_fn(|index| function(index) as i8)
    }

    #[test]
    fn computes_one_simple_row() {
        let mut weights = Vec::new();
        push_block(&mut weights, 0x3800, &[1_i8; QK8_0]);

        let input = [2.0_f32; QK8_0];
        let mut output = [0.0_f32; 1];

        assert_eq!(matvec_q8_0(&weights, 1, QK8_0, &input, &mut output), Ok(()));
        assert_eq!(output[0], 32.0);
    }

    #[test]
    fn matches_known_multi_block_outputs() {
        let mut weights = Vec::new();
        push_block(&mut weights, 0x3800, &pattern(|k| k as i32 - 16));
        push_block(&mut weights, 0x3400, &pattern(|k| 15 - k as i32));
        push_block(&mut weights, 0x3c00, &pattern(|k| (k as i32 * 3) % 17 - 8));
        push_block(&mut weights, 0xb800, &pattern(|k| (k as i32 * 5) % 13 - 6));

        let input: Vec<f32> = (0..64)
            .map(|index| (index as f32 - 31.5) * 0.03125)
            .collect();
        let mut output = [0.0_f32; 2];

        assert_eq!(matvec_q8_0(&weights, 2, 64, &input, &mut output), Ok(()));
        assert!((output[0] - 23.3125).abs() < 1e-3, "got {}", output[0]);
        assert!((output[1] - 7.5625).abs() < 1e-3, "got {}", output[1]);
    }

    #[test]
    fn rejects_invalid_shapes() {
        let mut output = [0.0_f32; 1];

        assert_eq!(
            matvec_q8_0(&[], 1, 0, &[], &mut output),
            Err(MatvecError::InvalidColumns(0))
        );
        assert_eq!(
            matvec_q8_0(&[], 1, 31, &[0.0; 31], &mut output),
            Err(MatvecError::InvalidColumns(31))
        );
        assert_eq!(
            matvec_q8_0(&[0; Q8_0_BLOCK_BYTES], 1, QK8_0, &[], &mut output),
            Err(MatvecError::InputLength {
                expected: QK8_0,
                actual: 0,
            })
        );
        assert_eq!(
            matvec_q8_0(&[0; Q8_0_BLOCK_BYTES], 1, QK8_0, &[0.0; QK8_0], &mut []),
            Err(MatvecError::OutputLength {
                expected: 1,
                actual: 0,
            })
        );
        assert_eq!(
            matvec_q8_0(&[], 1, QK8_0, &[0.0; QK8_0], &mut output),
            Err(MatvecError::WeightLength {
                expected: Q8_0_BLOCK_BYTES,
                actual: 0,
            })
        );
    }
}
