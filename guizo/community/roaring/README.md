# rattle-roaring

Pure-Rattle compressed hybrid **Roaring Bitmaps** (`RoaringBitmap` for 32-bit integers and `RoaringTreemap` for 64-bit integers) dynamically switching 16-bit chunks between sorted `Array`, dense 65,536-bit `Bitmap`, and RLE `Runs` containers.

## Features

- **3 Hybrid 16-Bit Containers**: Automatic `Array` (`<= 4096` items) <-> `Bitmap` (`> 4096` items) transitions plus `run_optimize()` RLE compression for contiguous ranges.
- **Fast Set Algebra & Order Statistics**: `and` (intersection), `or` (union), `xor` (symmetric difference), `and_not` (difference), `intersection_len`, `rank(x)`, and `select(n)`.
- **64-Bit `RoaringTreemap` & Binary Codec**: Compact binary `to_bytes` / `from_bytes` serialization and 64-bit ID support.

## License

Apache-2.0
