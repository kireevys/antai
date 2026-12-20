run:
    cargo run --locked -p antai_game

play:
    ./target/release/antai_game{{if os() == 'windows' { '.exe' } else { '' }}}

dev:
    cargo run --locked -p antai_game --features dev

[env('NO_COLOR', 'true')]
web:
    trunk serve --locked --open

sim *args:
    cargo run --locked -p antai_sim -- {{args}}

check:
    cargo check --locked --workspace --all-features
    cargo check --locked -p antai_game --target wasm32-unknown-unknown --all-features

test:
    cargo test --locked --workspace --all-features

lint:
    cargo clippy --locked --workspace --all-targets --all-features -- -D warnings -D clippy::style -D clippy::perf -D clippy::dbg_macro

fmt:
    cargo fmt --all

build:
    cargo build --locked --release -p antai_game -p antai_sim

[env('NO_COLOR', 'true')]
build-web:
    trunk build --locked --release
