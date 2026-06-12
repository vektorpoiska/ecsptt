set shell := ["bash", "-c"]


run:
    RUST_BACKTRACE=1 cargo run

build:
    cargo build

run-rel:
    cargo run --no-default-features --features release_default

build-rel:
    cargo build --no-default-features --features release_default