default: build

all: test

test: build
	cargo test
	thruput test

build:
	$(MAKE) -C ../token build
	$(MAKE) -C ../atomic_swap build
	thruput build

fmt:
	cargo fmt --all

clean:
	cargo clean
