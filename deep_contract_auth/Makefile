default: build

all: test

test: build
	cargo test --workspace
	thruput test --workspace

build:
	thruput build -p contract-c
	thruput build -p contract-b
	thruput build -p contract-a
	@ls -l target/thruput/*.rv32a

fmt:
	cargo fmt --all

clean:
	cargo clean
