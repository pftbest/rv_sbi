#!/bin/sh

qemu-system-riscv64 -machine virt \
	-bios default \
	-serial mon:stdio \
	--no-reboot -nographic \
	-kernel $@
