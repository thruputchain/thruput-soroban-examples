default: build

all: test

test: build
	cargo test
	thruput test

# The RV32 tests load the pause contract's artifact, so build it first.
build:
	$(MAKE) -C ../pause build
	thruput build
	@ls -l target/thruput/*.rv32a

fmt:
	cargo fmt --all

clean:
	cargo clean
