"""Only the AVX-512 build may call the verified AVX-512 machine code."""

PROCESSOR = select({
    "//:avx512": "x86-64-v4+vbmi2+vnni+vpopcntdq",
    "//conditions:default": "",
})
