default: build

all: test

test: build
	cargo test
	thruput test

build:
	$(MAKE) -C ../token build
	$(MAKE) -C ../atomic_swap build
	thruput build
	@ls -l target/thruput/*.rv32a

fmt:
	cargo fmt --all

clean:
	cargo clean
