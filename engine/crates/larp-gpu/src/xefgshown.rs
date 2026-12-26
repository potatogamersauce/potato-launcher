// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 the Potato build's author. Added 2026-12-24 to a modified version of AMER v6.0.3
// (https://github.com/MorizBrasco/amer); see NOTICE and POTATO-CHANGES.md.
//! When the pictures of Intel's frame generation reach the screen
//! (`crate::shown`'s line, with `LARP_CARD_TIMES` only).
//!
//! Intel's swap chain ([`crate::xefg`]) makes a swap chain of the system's
//! inside itself and presents to it from a thread of its own, so the layer
//! sees neither the calls nor the queue. For the measurement the system's
//! `CreateSwapChainForHwnd` is watched while Intel's is made, and the
//! `Present` calls of the swap chain it makes are followed by a signal on
//! the queue it presents on: the card reaches it once the picture is in the
//! buffer. Without `LARP_CARD_TIMES` nothing is touched.

use std::ffi::c_void;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering::Relaxed};

use windows::Win32::Graphics::Direct3D12::{D3D12_FENCE_FLAG_NONE, ID3D12CommandQueue, ID3D12Device, ID3D12Fence};
use windows::Win32::Graphics::Dxgi::{IDXGIFactory2, IDXGISwapChain1};
use windows::core::{HRESULT, Interface};
use windows_sys::Win32::System::Memory::{PAGE_READWRITE, VirtualProtect};

type Create = unsafe extern "system" fn(
    *mut c_void,
    *mut c_void,
    *mut c_void,
    *const c_void,
    *const c_void,
    *mut c_void,
    *mut *mut c_void,
) -> HRESULT;
type Present = unsafe extern "system" fn(*mut c_void, u32, u32) -> HRESULT;
type Present1 = unsafe extern "system" fn(*mut c_void, u32, u32, *const c_void) -> HRESULT;

static CREATE: AtomicUsize = AtomicUsize::new(0);
static PRESENT: AtomicUsize = AtomicUsize::new(0);
static PRESENT1: AtomicUsize = AtomicUsize::new(0);
/// The swap chain Intel's presents to (its address).
static INNER: AtomicUsize = AtomicUsize::new(0);
static WATCHING: AtomicBool = AtomicBool::new(false);
static QUEUE: OnceLock<(ID3D12CommandQueue, ID3D12Fence)> = OnceLock::new();
static VALUE: AtomicU64 = AtomicU64::new(0);

/// Puts `new` into the table entry at `slot` and gives what stood there.
pub(crate) fn swap_entry(slot: *const c_void, new: usize) -> Option<usize> {
    let mut old = 0;
    // SAFETY: a live table entry of a system object, made writable for the
    // time of one aligned pointer store.
    unsafe {
        if VirtualProtect(slot, size_of::<usize>(), PAGE_READWRITE, &mut old) == 0 {
            return None;
        }
        let was = AtomicUsize::from_ptr(slot.cast_mut().cast()).swap(new, Relaxed);
        VirtualProtect(slot, size_of::<usize>(), old, &mut old);
        Some(was)
    }
}

/// Watches the swap chain the system makes until the guard goes.
pub(crate) fn watch(factory: &IDXGIFactory2) -> Option<Watch> {
    if !crate::cardzones::times() || CREATE.load(Relaxed) != 0 {
        return None;
    }
    let slot = std::ptr::from_ref(&factory.vtable().CreateSwapChainForHwnd).cast::<c_void>();
    WATCHING.store(true, Relaxed);
    // Kept in case a call comes in between the two stores.
    CREATE.store(factory.vtable().CreateSwapChainForHwnd as usize, Relaxed);
    let was = swap_entry(slot, create as *const () as usize)?;
    Some(Watch { slot: slot as usize, was })
}

pub(crate) struct Watch {
    slot: usize,
    was: usize,
}

impl Drop for Watch {
    fn drop(&mut self) {
        WATCHING.store(false, Relaxed);
        swap_entry(self.slot as *const c_void, self.was);
        if INNER.load(Relaxed) == 0 {
            tracing::info!("pictures shown: Intel's own swap chain was not seen; its pictures are not timed");
        }
    }
}

unsafe extern "system" fn create(
    this: *mut c_void,
    device: *mut c_void,
    hwnd: *mut c_void,
    desc: *const c_void,
    full: *const c_void,
    output: *mut c_void,
    out: *mut *mut c_void,
) -> HRESULT {
    // SAFETY: the system's function, stored before the entry was changed.
    let real: Create = unsafe { std::mem::transmute(CREATE.load(Relaxed)) };
    // SAFETY: the caller's arguments, passed on.
    let made = unsafe { real(this, device, hwnd, desc, full, output, out) };
    if made.is_ok() && WATCHING.load(Relaxed) && !out.is_null() {
        // SAFETY: the call succeeded: a swap chain is there, and `device` is the queue it presents on.
        unsafe { made_inner(*out, device) };
    }
    made
}

/// # Safety
/// `chain` is a live `IDXGISwapChain1`, `queue` a live COM object.
unsafe fn made_inner(chain: *mut c_void, queue: *mut c_void) {
    // SAFETY: the caller's.
    let (Some(chain), Some(object)) =
        (unsafe { IDXGISwapChain1::from_raw_borrowed(&chain) }, unsafe { windows::core::IUnknown::from_raw_borrowed(&queue) })
    else {
        return;
    };
    let Ok(queue) = object.cast::<ID3D12CommandQueue>() else { return };
    let mut device: Option<ID3D12Device> = None;
    // SAFETY: plain calls on live objects.
    let Some(fence) = unsafe { queue.GetDevice(&mut device) }
        .ok()
        .and(device)
        .and_then(|d| unsafe { d.CreateFence::<ID3D12Fence>(0, D3D12_FENCE_FLAG_NONE) }.ok())
    else {
        return;
    };
    if QUEUE.set((queue, fence)).is_err() {
        return;
    }
    INNER.store(chain.as_raw() as usize, Relaxed);
    let table = chain.vtable();
    PRESENT.store(table.base__.Present as usize, Relaxed);
    PRESENT1.store(table.Present1 as usize, Relaxed);
    swap_entry(std::ptr::from_ref(&table.base__.Present).cast(), present as *const () as usize);
    swap_entry(std::ptr::from_ref(&table.Present1).cast(), present1 as *const () as usize);
    tracing::info!("pictures shown: Intel's own swap chain is timed (LARP_CARD_TIMES)");
}

/// A picture was presented to the swap chain at `chain`.
fn presented(chain: *mut c_void) {
    if chain as usize != INNER.load(Relaxed) {
        return;
    }
    let Some((queue, fence)) = QUEUE.get() else { return };
    let value = VALUE.fetch_add(1, Relaxed) + 1;
    // SAFETY: a live queue and a fence of ours.
    if unsafe { queue.Signal(fence, value) }.is_ok() {
        // Which of the two is the generated one is not known here: by turns.
        crate::shown::sent(fence, value, value % 2 == 1, false);
    }
}

unsafe extern "system" fn present(this: *mut c_void, interval: u32, flags: u32) -> HRESULT {
    // SAFETY: the system's function, stored before the entry was changed; the caller's arguments.
    let real: Present = unsafe { std::mem::transmute(PRESENT.load(Relaxed)) };
    let done = unsafe { real(this, interval, flags) };
    presented(this);
    done
}

unsafe extern "system" fn present1(this: *mut c_void, interval: u32, flags: u32, with: *const c_void) -> HRESULT {
    // SAFETY: as in [`present`].
    let real: Present1 = unsafe { std::mem::transmute(PRESENT1.load(Relaxed)) };
    let done = unsafe { real(this, interval, flags, with) };
    presented(this);
    done
}
