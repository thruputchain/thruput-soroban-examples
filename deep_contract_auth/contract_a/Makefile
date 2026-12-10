default: build

all: test

test: build
	cargo test
	thruput test

build:
	$(MAKE) -C ../contract_b build
	$(MAKE) -C ../contract_c build
	thruput build
	@ls -l target/thruput/*.rv32a

fmt:
	cargo fmt --all

clean:
	cargo clean
