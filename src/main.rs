#![no_std]
#![no_main]

use core::arch::{asm, naked_asm};
use core::fmt::Write as _;
use core::hint::black_box;
use core::panic::PanicInfo;
use core::ptr;

macro_rules! write_csr {
    ($csr:tt, $value:expr) => {
        asm!(
            concat!("csrw ", stringify!($csr), ", {0}"),
            in(reg) $value,
            options(nomem, nostack)
        );
    };
}

macro_rules! read_csr {
    ($csr:tt) => {
        unsafe {
            let value: usize;
            asm!(
                concat!("csrr {0}, ", stringify!($csr)),
                out(reg) value,
                options(nomem, nostack)
            );
            value
        }
    };
}

const N: usize = 1_000_000;

fn prsg63(mut lfsr: u64) -> u64 {
    lfsr = lfsr << 32 | (lfsr<<1 ^ lfsr<<2) >> 32;
    lfsr = lfsr << 32 | (lfsr<<1 ^ lfsr<<2) >> 32;
    lfsr
}

static mut DATA: [u64; N] = [0; N];

#[allow(static_mut_refs)]
fn benchmark() {
    let start = get_time();
    let mut data = unsafe { &mut DATA };
    let mut state = prsg63(0xACE1u64);
    for i in 0..N {
        state = prsg63(state);
        data[i] = state;
    }
    let data = black_box(&mut data);
    state = prsg63(0xACE1u64);
    for i in 0..N {
        state = prsg63(state);
        assert_eq!(data[i], state);
    }
    let duration = get_time() - start;
    let _ = writeln!(SbiConsole, "Benchmark took: {:?}", duration);
}

fn kernel_main() {
    let _ = writeln!(SbiConsole, "Hello from kernel main!");

    loop {
        let _ = writeln!(SbiConsole, ".");
        benchmark();
        delay(25000000);
    }

    // unsafe { asm!("li sp, 0xdeadbeef", "unimp") };
    // panic!("Kernel main!");
}

fn get_time() -> u64 {
    read_csr!(time) as u64
}

fn delay(ticks: u64) {
    let time = get_time();
    while get_time().wrapping_sub(time) < ticks {
        unsafe { asm!("nop") };
    }
}

extern "C" fn kernel_exception(frame: &mut ExceptionFrame) {
    let scause = read_csr!(scause);
    let stval = read_csr!(stval);
    let user_pc = read_csr!(sepc);
    panic!(
        "unexpected trap scause={:x}, stval={:x}, sepc={:x}\n{:x?}",
        scause, stval, user_pc, frame
    );
}

#[repr(C)]
#[derive(Debug)]
struct ExceptionFrame {
    ra: usize,
    gp: usize,
    tp: usize,
    t: [usize; 7],
    a: [usize; 8],
    s: [usize; 12],
    sp: usize,
}

#[unsafe(naked)]
extern "C" fn kernel_exception_entry() {
    naked_asm! {
        // Retrieve the kernel stack of the running process from sscratch.
        "csrrw sp, sscratch, sp",

        "addi sp, sp, -8 * 31",
        "sw ra,  8 * 0(sp)",
        "sw gp,  8 * 1(sp)",
        "sw tp,  8 * 2(sp)",
        "sw t0,  8 * 3(sp)",
        "sw t1,  8 * 4(sp)",
        "sw t2,  8 * 5(sp)",
        "sw t3,  8 * 6(sp)",
        "sw t4,  8 * 7(sp)",
        "sw t5,  8 * 8(sp)",
        "sw t6,  8 * 9(sp)",
        "sw a0,  8 * 10(sp)",
        "sw a1,  8 * 11(sp)",
        "sw a2,  8 * 12(sp)",
        "sw a3,  8 * 13(sp)",
        "sw a4,  8 * 14(sp)",
        "sw a5,  8 * 15(sp)",
        "sw a6,  8 * 16(sp)",
        "sw a7,  8 * 17(sp)",
        "sw s0,  8 * 18(sp)",
        "sw s1,  8 * 19(sp)",
        "sw s2,  8 * 20(sp)",
        "sw s3,  8 * 21(sp)",
        "sw s4,  8 * 22(sp)",
        "sw s5,  8 * 23(sp)",
        "sw s6,  8 * 24(sp)",
        "sw s7,  8 * 25(sp)",
        "sw s8,  8 * 26(sp)",
        "sw s9,  8 * 27(sp)",
        "sw s10, 8 * 28(sp)",
        "sw s11, 8 * 29(sp)",

        // Retrieve and save the sp at the time of exception.
        "csrr a0, sscratch",
        "sw a0,  8 * 30(sp)",

        // Reset the kernel stack.
        "addi a0, sp, 8 * 31",
        "csrw sscratch, a0",

        "mv a0, sp",
        "call {handler}",

        "lw ra,  8 * 0(sp)",
        "lw gp,  8 * 1(sp)",
        "lw tp,  8 * 2(sp)",
        "lw t0,  8 * 3(sp)",
        "lw t1,  8 * 4(sp)",
        "lw t2,  8 * 5(sp)",
        "lw t3,  8 * 6(sp)",
        "lw t4,  8 * 7(sp)",
        "lw t5,  8 * 8(sp)",
        "lw t6,  8 * 9(sp)",
        "lw a0,  8 * 10(sp)",
        "lw a1,  8 * 11(sp)",
        "lw a2,  8 * 12(sp)",
        "lw a3,  8 * 13(sp)",
        "lw a4,  8 * 14(sp)",
        "lw a5,  8 * 15(sp)",
        "lw a6,  8 * 16(sp)",
        "lw a7,  8 * 17(sp)",
        "lw s0,  8 * 18(sp)",
        "lw s1,  8 * 19(sp)",
        "lw s2,  8 * 20(sp)",
        "lw s3,  8 * 21(sp)",
        "lw s4,  8 * 22(sp)",
        "lw s5,  8 * 23(sp)",
        "lw s6,  8 * 24(sp)",
        "lw s7,  8 * 25(sp)",
        "lw s8,  8 * 26(sp)",
        "lw s9,  8 * 27(sp)",
        "lw s10, 8 * 28(sp)",
        "lw s11, 8 * 29(sp)",
        "lw sp,  8 * 30(sp)",
        "sret",
        handler = sym kernel_exception,
    }
}

#[panic_handler]
fn panic_print(info: &PanicInfo) -> ! {
    let _ = write!(SbiConsole, "\n{:-<20}\n{}", "", info);
    loop {
        unsafe { asm!("wfi") };
    }
}

struct SbiConsole;

impl core::fmt::Write for SbiConsole {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        for byte in s.bytes() {
            let res = unsafe { sbi_call(byte as usize, 0, 0, 0, 0, 0, 0, 1) };
            if res.err != 0 {
                return Err(core::fmt::Error);
            }
        }
        Ok(())
    }
}

struct SbiRet {
    err: usize,
    value: usize,
}

unsafe fn sbi_call(
    arg0: usize,
    arg1: usize,
    arg2: usize,
    arg3: usize,
    arg4: usize,
    arg5: usize,
    arg6: usize,
    arg7: usize,
) -> SbiRet {
    let mut ret = SbiRet { err: 0, value: 0 };
    unsafe {
        asm!("ecall",
            lateout("a0") ret.err,
            lateout("a1") ret.value,
            in("a0") arg0,
            in("a1") arg1,
            in("a2") arg2,
            in("a3") arg3,
            in("a4") arg4,
            in("a5") arg5,
            in("a6") arg6,
            in("a7") arg7,
        );
    }
    ret
}

fn kernel_start() -> ! {
    unsafe extern "C" {
        static mut __bss: usize;
        static mut __bss_end: usize;
    }
    // Init BSS
    unsafe {
        let bss_len = (&raw const __bss_end).addr() - (&raw const __bss).addr();
        ptr::write_bytes(&raw mut __bss, 0, bss_len);
    }
    // Set exception vector
    unsafe {
        write_csr!(stvec, kernel_exception_entry);
    }
    // Run main
    kernel_main();
    // Should not be reached
    panic!("Switched to idle process");
}

#[unsafe(no_mangle)]
#[unsafe(naked)]
#[unsafe(link_section = ".text.boot")]
pub extern "C" fn kernel_entry() {
    unsafe extern "C" {
        static __stack_top: usize;
    }
    naked_asm! {
        "la sp, {stack}",
        "j {start}",
        start = sym kernel_start,
        stack = sym __stack_top
    }
}
