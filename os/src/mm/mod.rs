// os/src/mm/mod.rs
mod heap_allocator;
mod address;
mod page_table;
pub mod frame_allocator;
pub mod memory_set;

pub use address::{PhysAddr, VirtAddr, PhysPageNum, VirtPageNum};
pub use address::{VPNRange, StepByOne};
pub use page_table::{
    PTEFlags, PageTableEntry, PageTable,
    translated_byte_buffer,
    translated_str,
    translated_refmut,
};
pub use frame_allocator::{FrameTracker, frame_alloc};
pub use memory_set::{MemorySet, KERNEL_SPACE, MapPermission, remap_test};

pub fn init() {
    heap_allocator::init_heap();
    frame_allocator::init_frame_allocator();
    KERNEL_SPACE.exclusive_access().activate();
}