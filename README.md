Test application for rv64

```bash
cargo build --release
llvm-objcopy -O binary target/riscv64gc-unknown-none-elf/release/rv_sbi rv_sbi.bin
```
