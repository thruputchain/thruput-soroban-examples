default: build

all: test

test: build
	cargo test
	thruput test

# The RV32 tests load the deployed contract's artifact, so build it first.
build:
	$(MAKE) -C ../contract build
	thruput build
	@ls -l target/thruput/*.rv32a

fmt:
	cargo fmt --all

clean:
	cargo clean
