set shell := ["bash", "-c"]

[arg("FEATURES", short="f")]
run FEATURES='':
    RUST_BACKTRACE=1 cargo run --features default,{{FEATURES}}

[arg("FEATURES", short="f")]
build FEATURES='':
    cargo build --features default,{{FEATURES}}

run-rel:
    cargo run --no-default-features --features release_default

build-rel:
    cargo build --no-default-features --features release_default