//! Persistent, single-threaded WASM simulation storage, separate from all Apps
//! and journal snapshots. Native/device and browser share the same host owner.
use core::{mem::MaybeUninit, ptr};
use stardust_blackjack::{app::App, simulation_runtime::HostStorage};
#[path = "../../../firmware/src/simulation_host.rs"]
mod shared;
static mut STORAGE: MaybeUninit<HostStorage> = MaybeUninit::uninit();
static mut HOST: MaybeUninit<shared::Host> = MaybeUninit::uninit();
static mut READY: bool = false;

fn host() -> &'static mut shared::Host {
    // SAFETY: sequential non-reentrant ABI, no callbacks/imports/threads. The
    // storage is never moved; no other owner touches its separately held fields.
    unsafe {
        if !READY {
            let owner =
                shared::Host::from_storage(ptr::addr_of_mut!(STORAGE).cast::<HostStorage>());
            ptr::addr_of_mut!(HOST).write(MaybeUninit::new(owner));
            READY = true;
        }
        &mut *ptr::addr_of_mut!(HOST).cast::<shared::Host>()
    }
}
pub fn service(app: &mut App, now: u32, budget: u32) {
    host().service(app, now, budget);
}
pub fn render(app: &mut App) {
    host().render(app);
}
pub fn reset() {
    host().reset();
}
