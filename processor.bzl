"""The `processor` and the `logic` of the crate, its tests and the programs above it.

`--define=processor=avx512` runs the machine code of the `asm fn`s written for AVX-512, on a processor with
x86-64-v4, VBMI2, VNNI and VPOPCNTDQ. Without it their portable Rattle bodies run, on any x86-64-v3 processor.
Both are proved against the same contracts in every build.
"""

PROCESSOR = select({
    "//:avx512": "x86-64-v4+vbmi2+vnni+vpopcntdq",
    "//conditions:default": "",
})

# What `cfg(feature = ...)` finds: with "avx512", trees with a full level hash through the wide kernel.
FEATURES = select({
    "//:avx512": ["avx512"],
    "//conditions:default": [],
})

# The logic of Rattle's thread pool, `compiler/pool`: the default and more libraries. A crate and those above it share one.
LOGIC = "@rattle//compiler:front_logic"
