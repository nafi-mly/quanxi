# M1 Hints

Use the lowest level that unblocks you. The reference implementation is on the `references` branch; do not copy it until `verify.sh` passes. These hints contain no code.

## 1. f16 conversion

### Level 1: concept

A binary16 value has one sign bit, five exponent bits, and ten mantissa bits. Its exponent bias is 15. A binary32 value has one sign bit, eight exponent bits, and twenty-three mantissa bits, with bias 127. You move the sign bit into the f32 position, rebias normal exponents, and shift the ten mantissa bits into the f32 field. Exponent zero needs two cases: zero, and subnormal values that must be normalized by shifting the mantissa until the hidden leading bit appears while decrementing the exponent. Exponent all ones produces infinity when the mantissa is zero and NaN otherwise.

### Level 2: doc link

- https://en.wikipedia.org/wiki/Half-precision_floating-point_format
- https://doc.rust-lang.org/std/primitive.f32.html

### Level 3: pseudocode

Extract sign, exponent, and mantissa with masks. Put the sign into the top f32 bit. If the exponent is zero, return signed zero when the mantissa is zero. Otherwise repeatedly shift the mantissa left and decrement the exponent until the hidden bit reaches position ten, clear that hidden bit, rebias the exponent from 15 to 127, and assemble the f32 bits. If the exponent is all ones, produce signed infinity when the mantissa is zero, otherwise produce a quiet NaN. For normal values, rebias the exponent and shift the mantissa thirteen places into the f32 layout, then assemble the bits and convert the f32 bit pattern to a float.

## 2. Q8_0 block decoding

### Level 1: concept

Q8_0 has 32 weights per block and stores them symmetrically. The first two bytes are one little-endian fp16 scale. The next 32 bytes are signed int8 weights. Dequantization multiplies each weight by the scale. There is no zero point, so the weight zero maps to zero.

### Level 2: doc link

- https://github.com/ggml-org/ggml/blob/master/docs/gguf.md
- https://doc.rust-lang.org/std/primitive.u16.html
- https://doc.rust-lang.org/std/primitive.i8.html

### Level 3: pseudocode

Read the first two bytes as a little-endian u16, convert that half to f32 using the first puzzle, and store it as the block scale. Reinterpret each of the next 32 bytes as a signed byte and collect them into a 32-element array. Dequantization creates 32 floats by multiplying each signed weight by the block scale.

## 3. Byte cursor

### Level 1: concept

The cursor tracks a position in an immutable byte slice and never reads beyond its end. A read computes the end position with checked arithmetic, rejects it when it exceeds the slice length, slices only when valid, and then advances the position. Fixed-width integers are decoded from little-endian bytes. A GGUF string is a little-endian u64 byte length followed by that many UTF-8 bytes.

### Level 2: doc link

- https://doc.rust-lang.org/book/ch04-00-understanding-ownership.html
- https://doc.rust-lang.org/book/ch09-00-error-handling.html
- https://doc.rust-lang.org/std/primitive.slice.html

### Level 3: pseudocode

For a byte read, add the requested length to the current position with overflow checking. If the end is past the slice length, return unexpected end of file. Otherwise take the subslice from the old position to the end, set the position to the end, and return the subslice. Each integer reader delegates to the byte reader, converts its bytes to little-endian form, and returns the number. The string reader first reads eight bytes, converts them to a length, checks that the length fits in memory, reads that many bytes, and validates UTF-8.

## 4. GGUF parser

### Level 1: concept

A GGUF file starts with magic bytes, a version, a tensor count, and a metadata count. Metadata entries are a key string, a u32 value type, and a typed value. Scalars use fixed little-endian sizes; strings and arrays have their own framing; arrays carry an element type and count and then repeat the element parser. Tensor entries are a name, a u32 dimension count, that many u64 dimensions, a u32 GGML type, and a u64 offset. `general.alignment` changes the alignment of the payload; default is 32. The payload start is the current cursor position rounded up to alignment. Tensor offsets are relative to that payload start. F32 tensors use four bytes per element, F16 uses two, and Q8_0 uses 34 bytes per 32-element block.

### Level 2: doc link

- https://github.com/ggml-org/ggml/blob/master/docs/gguf.md
- https://doc.rust-lang.org/book/ch06-00-enums.html

### Level 3: pseudocode

Read and validate magic, version, and both counts. For each metadata entry, read key and type, then dispatch on the type code: fixed-size scalars read their bytes; bool reads one byte and rejects values other than zero and one; string reads its length prefix and bytes; array reads an element type and length, then recursively parses that many elements. While metadata is available, remember the last alignment value, defaulting to 32, and reject zero. For each tensor, read name, dimension count with a sanity limit, dimensions, type, and offset. Compute payload start by rounding the current cursor position up to alignment. Validate it against the buffer length. Element count is the checked product of dimensions. Byte length dispatches on type and rejects unsupported types or Q8_0 counts not divisible by 32. To slice a tensor, find its entry, compute start and end with checked arithmetic, and only return the subslice when both are within the buffer.

## 5. CPU Q8_0 matvec

### Level 1: concept

The weight matrix is row-major with rows and columns, and columns must be a nonzero multiple of 32. Each row has one Q8_0 block per 32 columns. Validate input length, output length, and total weight byte length before computing. For each row, walk its blocks; dot the 32 signed weights with the corresponding 32 input values; multiply that dot by the block scale; add the scaled dot to the row total. Accumulating in f64 keeps rounding below the 1e-3 test tolerance.

### Level 2: doc link

- https://doc.rust-lang.org/std/primitive.slice.html
- https://doc.rust-lang.org/std/primitive.f32.html

### Level 3: pseudocode

Reject zero columns or columns not divisible by 32. Check input and output lengths. Compute bytes per row as columns divided by 32, then times 34, using checked multiplication. Compute expected total weight bytes as rows times bytes per row and compare with the actual length. For each row, isolate its byte range and walk it in 34-byte chunks. For block index b, decode the scale and its 32 signed weights. Take the 32 input values starting at b times 32. Compute the dot product of signed weights and floats, multiply by the scale, and add to an f64 row accumulator. Store the row accumulator into the output slot as f32 after all blocks.
