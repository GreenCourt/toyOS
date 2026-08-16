.PHONY: run build bootloader kernel clean fmt clippy

build: kernel bootloader
run: build
	./scripts/qemu

bootloader:
	cd bootloader && cargo build

kernel:
	cd kernel && cargo build

clean:
	cd bootloader && cargo clean
	cd kernel && cargo clean

fmt:
	cd bootloader && cargo fmt
	cd kernel && cargo fmt

clippy:
	cd bootloader && cargo clippy
	cd kernel && cargo clippy
