//! Scalar CPU reference matvec for Q8_0 weights.

use std::fmt;

use crate::backends::common::gpu_types::q8_0::{Q8_0_BLOCK_BYTES, Q8_0Block, QK8_0};

/// Errors returned by Q8_0 matvec validation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MatvecError {
    /// Columns must be a nonzero multiple of [`QK8_0`].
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
///
/// The matrix has `rows` rows and `columns` columns. Weights are stored as
/// consecutive Q8_0 blocks along each row, with `columns` a multiple of 32.
pub fn matvec_q8_0(
    weights: &[u8],
    rows: usize,
    columns: usize,
    input: &[f32],
    output: &mut [f32],
) -> Result<(), MatvecError> {
    if columns == 0 || !columns.is_multiple_of(QK8_0) {
        return Err(MatvecError::InvalidColumns(columns));
    }
    if input.len() != columns {
        return Err(MatvecError::InputLength {
            expected: columns,
            actual: input.len(),
        });
    }
    if output.len() != rows {
        return Err(MatvecError::OutputLength {
            expected: rows,
            actual: output.len(),
        });
    }

    let row_bytes = (columns / QK8_0)
        .checked_mul(Q8_0_BLOCK_BYTES)
        .ok_or(MatvecError::DimensionsOverflow)?;
    let expected_weight_len = rows
        .checked_mul(row_bytes)
        .ok_or(MatvecError::DimensionsOverflow)?;
    if weights.len() != expected_weight_len {
        return Err(MatvecError::WeightLength {
            expected: expected_weight_len,
            actual: weights.len(),
        });
    }

    for (row, output_value) in output.iter_mut().enumerate() {
        let row_start = row * row_bytes;
        let row_slice = &weights[row_start..row_start + row_bytes];
        let mut total = 0.0_f64;

        for (block_index, block_bytes) in row_slice
            .as_chunks::<Q8_0_BLOCK_BYTES>()
            .0
            .iter()
            .enumerate()
        {
            let block = Q8_0Block::from_le_bytes(block_bytes);

            let input_start = block_index * QK8_0;
            let input_block = &input[input_start..input_start + QK8_0];
            let mut dot = 0.0_f64;
            for (&weight, &value) in block.weights.iter().zip(input_block) {
                dot += f64::from(weight) * f64::from(value);
            }
            total += f64::from(block.scale) * dot;
        }

        *output_value = total as f32;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dequantized_reference(
        weights: &[u8],
        rows: usize,
        columns: usize,
        input: &[f32],
    ) -> Vec<f32> {
        let blocks_per_row = columns / QK8_0;
        let row_bytes = blocks_per_row * Q8_0_BLOCK_BYTES;

        (0..rows)
            .map(|row| {
                let mut sum = 0.0_f64;
                for block_index in 0..blocks_per_row {
                    let start = row * row_bytes + block_index * Q8_0_BLOCK_BYTES;
                    let mut block_bytes = [0_u8; Q8_0_BLOCK_BYTES];
                    block_bytes.copy_from_slice(&weights[start..start + Q8_0_BLOCK_BYTES]);
                    let block = Q8_0Block::from_le_bytes(&block_bytes);
                    let values = block.dequantize();
                    let input_start = block_index * QK8_0;
                    for index in 0..QK8_0 {
                        sum += f64::from(values[index]) * f64::from(input[input_start + index]);
                    }
                }
                sum as f32
            })
            .collect()
    }

    #[test]
    fn matches_dequantized_reference() {
        let rows = 3;
        let columns = 64;
        let scales = [
            [0x3800_u16, 0x3400_u16],
            [0x3c00_u16, 0x3000_u16],
            [0x3400_u16, 0x3800_u16],
        ];
        let mut weights = Vec::new();

        for row_scales in scales {
            for scale in row_scales {
                weights.extend_from_slice(&scale.to_le_bytes());
                for index in 0..QK8_0 {
                    let raw = (index as i32 * 7 + i32::from(scale as u8) % 13) % 51 - 25;
                    weights.push(raw as i8 as u8);
                }
            }
        }

        let input: Vec<f32> = (0..columns)
            .map(|index| (index as f32 - 31.5) * 0.03125)
            .collect();
        let mut output = vec![0.0_f32; rows];

        let result = matvec_q8_0(&weights, rows, columns, &input, &mut output);
        assert!(result.is_ok());

        let reference = dequantized_reference(&weights, rows, columns, &input);
        for (got, expected) in output.iter().zip(reference) {
            assert!(
                (got - expected).abs() < 1e-3,
                "got {got}, expected {expected}"
            );
        }
    }

    #[test]
    fn produces_exact_simple_result() {
        let mut weights = Vec::new();
        weights.extend_from_slice(&0x3800_u16.to_le_bytes());
        weights.extend_from_slice(&[1_u8; QK8_0]);

        let input = vec![2.0_f32; QK8_0];
        let mut output = [0.0_f32; 1];

        let result = matvec_q8_0(&weights, 1, QK8_0, &input, &mut output);
        assert!(result.is_ok());
        assert_eq!(output[0], 32.0);
    }

    #[test]
    fn rejects_invalid_shapes() {
        let mut output = [0.0_f32; 1];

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
