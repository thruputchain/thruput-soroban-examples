default: build

all: test

test: build
	cargo test
	thruput test
	cargo check --manifest-path=fuzz/Cargo.toml

# Coverage-guided fuzzing with libFuzzer. Needs `cargo install cargo-fuzz`.
# The project's release profile is for the RV32 guest (LTO, stripped,
# panic=abort). A fuzz target is a host program, so these variables change
# that profile for the fuzz build only.
FUZZ_TARGET ?= fuzz_target_2
FUZZ_TIME ?= 60
.PHONY: fuzz
fuzz:
	CARGO_PROFILE_RELEASE_LTO=false \
	CARGO_PROFILE_RELEASE_STRIP=false \
	CARGO_PROFILE_RELEASE_PANIC=unwind \
	cargo fuzz run $(FUZZ_TARGET) -- -max_total_time=$(FUZZ_TIME)

build:
	$(MAKE) -C ../token build
	thruput build
	@ls -l target/thruput/*.rv32a

fmt:
	cargo fmt --all

clean:
	cargo clean
