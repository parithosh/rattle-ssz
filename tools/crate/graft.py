#!/usr/bin/env python3
"""Puts tools/crate's trusted parts into the packaged crate: graft.py CRATE/src

The proved bodies stay, under names that start with `proved_`. Each edit names the text it expects and how often, so a
change to the source that would make it miss stops the packaging.
"""
import pathlib, sys

src = pathlib.Path(sys.argv[1])


def edit(name, *changes):
    path = src / name
    text = path.read_text()
    for old, new, count in changes:
        assert text.count(old) == count, f'{name} has {text.count(old)} of {old!r}, not {count}'
        text = text.replace(old, new)
    path.write_text(text)


# The proved bodies step aside for the kernels.
edit('sha256.rs',
     ('use core::simd::u32x8 as Word;', 'use crate::lane8::u32x8 as Word;', 1),
     ('pub(crate) fn pair(', 'pub(crate) fn proved_pair(', 1),
     ('pub fn pairs(', 'pub fn proved_pairs(', 1),
     ('pub(crate) fn single(', 'pub(crate) fn proved_single(', 1),
     ('pub(crate) fn digests16(', 'pub(crate) fn proved_digests16(', 1),
     ('pub(crate) const K:', 'pub(crate) mod kernels;\npub use kernels::pairs;\npub(crate) use kernels::{digests16, pair, single};\n\npub(crate) const K:', 1))
edit('lib.rs',
     ('\nfn pair(', '\nuse sha256::pair;\n\nfn proved_pair(', 1),
     ('\nmod lanes;', '\nmod lane8;\nmod lanes;\nmod errors;\npub mod io;\npub mod glue;\nmod native;', 1))
# How large a batch is worth a batch kernel depends on the processor too.
edit('packed/hash.rs',
     ('core::simd::u32x8', 'crate::lane8::u32x8', 3),
     ('if batch.len() == 1 || wide && batch.len() == 2 {', 'if batch.len() <= crate::lanes::singles() {', 1))
edit('cached/pages.rs', ('if n <= 2 {', 'if n <= crate::lanes::singles() {', 1))
for path in src.rglob('*.rs'):
    text = path.read_text()
    if 'crate::lanes::WIDE' in text: path.write_text(text.replace('crate::lanes::WIDE', 'crate::lanes::wide()'))
    assert 'core::simd' not in text.replace('`core::simd::u32x8`', ''), path
