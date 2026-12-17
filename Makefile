.PHONY: fmt lint test check build run clean

fmt:
	cargo fmt --all -- --check

lint:
	cargo clippy --all-targets --all-features -- -D warnings

test:
	cargo test --all-targets

check: fmt lint test

build:
	cargo build --release

run:
	cargo run

clean:
	cargo clean
