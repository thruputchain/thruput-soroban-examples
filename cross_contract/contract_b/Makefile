default: build

all: test

test: build
	cargo test
	thruput test

# The RV32 test loads contract A's artifact, so build contract A first.
build:
	$(MAKE) -C ../contract_a build
	thruput build
	@ls -l target/thruput/*.rv32a

fmt:
	cargo fmt --all

clean:
	cargo clean
