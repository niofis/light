# rustup target add wasm32-unknown-unknown
# RUSTFLAGS="-C target-feature=+simd128" cargo build --target wasm32-unknown-unknown --release
RUSTFLAGS="-C target-feature=+simd128"  cargo build --release

cp /Users/niofis/projects/light/target/wasm32-unknown-unknown/release/ilios_wasm.wasm /Users/niofis/projects/eccentricdevelopments/pages/light-scene-loader/light_wasm.wasm
