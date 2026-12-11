# Runs a target in every example. Each example's Makefile has these targets.
SUBDIRS := $(sort $(dir $(wildcard */Makefile)))

default: build

all: test

build test fmt clean:
	@for dir in $(SUBDIRS); do \
		$(MAKE) -C $$dir $@ || exit 1; \
	done

.PHONY: default all build test fmt clean
