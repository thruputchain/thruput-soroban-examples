default: build

all: test

test: build
	cargo test --workspace
	thruput test --workspace

build:
	thruput build -p deployer-test-contract
	thruput build -p deployer

fmt:
	cargo fmt --all

clean:
	cargo clean
