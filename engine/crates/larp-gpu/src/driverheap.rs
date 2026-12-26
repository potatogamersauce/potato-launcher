// SPDX-License-Identifier: GPL-3.0-or-later
//! Finds memory NVIDIA's driver uses after it gave it back (`LARP_DRIVER_HEAP=check`, for testing;
//! written for Potato, 2026-12-26).
//!
//! The driver's frees go through the import tables of its own library. Here a block it frees is
//! filled with 0xDD and kept back, together with the calls that freed it. What still points at it
//! then fails at its first use, and the report names who had let it go. It takes gigabytes and time.

use std::collections::{BTreeMap, VecDeque};
use std::ffi::c_void;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Mutex, PoisonError};
use windows_sys::Win32::System::Diagnostics::Debug::{
    AddVectoredExceptionHandler, EXCEPTION_POINTERS, RtlCaptureStackBackTrace,
};
use windows_sys::Win32::System::Memory::{HeapAlloc, HeapSize};
use windows_sys::Win32::System::Threading::GetCurrentThreadId;

type Free = unsafe extern "system" fn(*mut c_void, u32, *const c_void) -> i32;

static REAL: AtomicUsize = AtomicUsize::new(0);
static REAL_AGAIN: AtomicUsize = AtomicUsize::new(0);
static NUMBER: AtomicU64 = AtomicU64::new(0);
const MOST: usize = 3 << 30;
const LARGEST: usize = 1 << 20;
const MARK: u8 = 0xDD;

struct Freed {
    heap: usize,
    size: usize,
    number: u64,
    thread: u32,
    calls: [usize; 32],
}

struct Kept {
    blocks: BTreeMap<usize, Freed>,
    order: VecDeque<usize>,
    bytes: usize,
}

static KEPT: Mutex<Kept> = Mutex::new(Kept { blocks: BTreeMap::new(), order: VecDeque::new(), bytes: 0 });

unsafe fn really_free(heap: usize, block: usize) -> i32 {
    // SAFETY: the function the import table had; the caller's block.
    unsafe { std::mem::transmute::<usize, Free>(REAL.load(Ordering::Acquire))(heap as *mut c_void, 0, block as *const c_void) }
}

unsafe extern "system" fn free(heap: *mut c_void, flags: u32, block: *const c_void) -> i32 {
    if block.is_null() {
        return 1;
    }
    // SAFETY: the driver's own block.
    let size = unsafe { HeapSize(heap, 0, block) };
    if size == 0 || size > LARGEST || flags & 1 != 0 {
        // SAFETY: as the driver asked.
        return unsafe { really_free(heap as usize, block as usize) };
    }
    let mut calls = [0usize; 32];
    // SAFETY: room for as many addresses as it is told; the block is `size` bytes long.
    unsafe {
        RtlCaptureStackBackTrace(1, 32, calls.as_mut_ptr().cast(), std::ptr::null_mut());
        std::ptr::write_bytes(block.cast_mut().cast::<u8>(), MARK, size);
    }
    let number = NUMBER.fetch_add(1, Ordering::Relaxed);
    // SAFETY: asks nothing of the caller.
    let thread = unsafe { GetCurrentThreadId() };
    let mut go = Vec::new();
    {
        let mut kept = KEPT.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(before) = kept.blocks.get(&(block as usize)) {
            eprintln!("driver heap: {block:p} freed twice, {}", told(before));
            return 1;
        }
        kept.blocks.insert(block as usize, Freed { heap: heap as usize, size, number, thread, calls });
        kept.order.push_back(block as usize);
        kept.bytes += size;
        while kept.bytes > MOST {
            let Some(first) = kept.order.pop_front() else { break };
            let Some(f) = kept.blocks.remove(&first) else { break };
            kept.bytes -= f.size;
            go.push((first, f));
        }
    }
    for (at, f) in go {
        // SAFETY: a block kept back, `size` bytes long.
        let whole = unsafe { std::slice::from_raw_parts(at as *const u8, f.size) };
        if let Some(i) = whole.iter().position(|&b| b != MARK) {
            eprintln!("driver heap: {at:#x} written at +{i:#x} after it was freed, {}", told(&f));
        }
        // SAFETY: kept back until now.
        unsafe { really_free(f.heap, at) };
    }
    1
}

unsafe extern "system" fn again(heap: *mut c_void, flags: u32, block: *const c_void, size: usize) -> *mut c_void {
    // SAFETY: the driver's own block; a new one takes its place as `HeapReAlloc` may do.
    unsafe {
        let old = HeapSize(heap, 0, block);
        let new = HeapAlloc(heap, flags & !0x10, size);
        if !new.is_null() {
            std::ptr::copy_nonoverlapping(block.cast::<u8>(), new.cast::<u8>(), old.min(size));
            free(heap, 0, block);
        }
        new
    }
}

/// Which module's which byte an address is.
fn place(at: usize) -> String {
    use windows_sys::Win32::System::LibraryLoader::{GetModuleFileNameW, GetModuleHandleExW};
    let (mut module, mut name) = (std::ptr::null_mut(), [0u16; 260]);
    // SAFETY: 6: by address, no reference taken; room for the name as told.
    let n = unsafe {
        if GetModuleHandleExW(6, at as *const u16, &mut module) == 0 {
            return format!("{at:#x}");
        }
        GetModuleFileNameW(module, name.as_mut_ptr(), 260) as usize
    };
    let name = String::from_utf16_lossy(&name[..n]);
    format!("{}+{:#x}", name.rsplit('\\').next().unwrap_or_default(), at - module as usize)
}

fn told(f: &Freed) -> String {
    let calls: Vec<String> = f.calls.iter().take_while(|&&c| c != 0).map(|&c| place(c)).collect();
    format!(
        "a block of {} bytes, free number {} of {}, by thread {}: {}",
        f.size,
        f.number,
        NUMBER.load(Ordering::Relaxed),
        f.thread,
        calls.join(" ")
    )
}

unsafe extern "system" fn failed(info: *mut EXCEPTION_POINTERS) -> i32 {
    static SAID: AtomicU64 = AtomicU64::new(0);
    // SAFETY: the system's own record and context.
    let (code, c) = unsafe { ((*(*info).ExceptionRecord).ExceptionCode as u32, &*(*info).ContextRecord) };
    if !matches!(code, 0xC000_0005 | 0xC000_001D | 0xC000_0409) || !place(c.Rip as usize).starts_with("nvwgf2umx") {
        return 0;
    }
    if SAID.fetch_add(1, Ordering::Relaxed) > 3 {
        return 0;
    }
    eprintln!("driver heap: exception {code:#x} at {}", place(c.Rip as usize));
    let Ok(kept) = KEPT.try_lock() else { return 0 };
    let registers = [
        ("rax", c.Rax), ("rcx", c.Rcx), ("rdx", c.Rdx), ("rbx", c.Rbx), ("rbp", c.Rbp), ("rsi", c.Rsi),
        ("rdi", c.Rdi), ("r8", c.R8), ("r9", c.R9), ("r10", c.R10), ("r11", c.R11), ("r12", c.R12),
        ("r13", c.R13), ("r14", c.R14), ("r15", c.R15),
    ];
    for (name, value) in registers {
        let value = value as usize;
        if let Some((at, f)) = kept.blocks.range(..=value).next_back()
            && value < at + f.size
        {
            eprintln!("driver heap: {name} {value:#x} is at +{:#x} of {at:#x}, {}", value - at, told(f));
        }
    }
    0
}

/// Starts it, once NVIDIA's part of Direct3D is loaded.
pub(crate) fn device_made() {
    if std::env::var("LARP_DRIVER_HEAP").as_deref() != Ok("check") {
        return;
    }
    // SAFETY: a name ending in zero; the module stays loaded with the device. The functions put in
    // the table have the imports' own signatures.
    unsafe {
        let base = windows_sys::Win32::System::LibraryLoader::GetModuleHandleW(windows_sys::w!("nvwgf2umx.dll")) as usize;
        let on = crate::background::import_put(base, c"HeapFree", &REAL, free as *const () as usize)
            && crate::background::import_put(base, c"HeapReAlloc", &REAL_AGAIN, again as *const () as usize);
        AddVectoredExceptionHandler(1, Some(failed));
        tracing::info!(on, "the driver's freed memory is kept back and marked (LARP_DRIVER_HEAP)");
    }
}
