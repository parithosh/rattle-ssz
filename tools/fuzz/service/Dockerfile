FROM gcr.io/oss-fuzz-base/base-builder-rust
RUN rustup toolchain install nightly-2026-08-15 --profile minimal
COPY fuzz $SRC/fuzz
COPY build.sh $SRC/
WORKDIR $SRC/fuzz
