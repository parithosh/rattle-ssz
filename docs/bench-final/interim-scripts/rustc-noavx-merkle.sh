#!/usr/bin/env bash
# RUSTC_WRAPPER: compile only libssz's hashing crate without AVX, the rest for the native CPU.
rustc=$1; shift
case " $* " in *" --crate-name libssz_merkle "*|*" --crate-name sha2 "*) exec "$rustc" "$@" -C target-feature=-avx;; *) exec "$rustc" "$@";; esac
