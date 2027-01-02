# rattle-arrow

Pure-Rattle **Apache Arrow Columnar Format** in-memory arrays (`Int64`, `Float64`, `Utf8`, `Boolean`), 64-byte padded validity & value buffers, `RecordBatch` schema engine, **`ARROW1` IPC** binary container writer/reader, and vectorized null-aware kernels.

## Highlights
- **64-Byte Aligned Columnar Buffers**: Implements Apache Arrow LSB validity bitmaps, fixed-width primitive value buffers, and `i32`-offset variable-width UTF-8 buffers padded to 64-byte boundaries.
- **`ARROW1` IPC Container Codec**: Serializes and deserializes multi-batch `ARROW1` IPC files (`[ARROW1\0\0][RecordBatch messages...][Footer][footer_len: i32 LE][ARROW1]`).
- **Vectorized Compute Kernels**: Null-aware `sum_i64`, `min_max_i64`, `mean_f64`, and boolean mask filtering (`RecordBatch::filter_by_mask`).

## License
Apache-2.0
