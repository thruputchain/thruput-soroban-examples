default: build

all: test

test: build
	cargo test --workspace
	thruput test --workspace

build:
	thruput build -p contract-a
	thruput build -p contract-b
	@ls -l target/thruput/*.rv32a

fmt:
	cargo fmt --all

clean:
	cargo clean
