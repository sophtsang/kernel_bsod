use super::address::*;
use alloc::vec::Vec;

static FRAME_ALLOCATOR: SpinLock<FrameAllocator>

// pages are always 4 KiB in Sv39
pub struct FrameAllocator {
    current: usize,
    end: usize,
    recycled: Vec<PhysPageNum>
}

impl FrameAllocator {
    pub const fn new() -> Self {
        Self {
            current: 0, end: 0, recycled: Vec::new()
        }
    }

    pub fn init(&mut self, start: usize, end: usize) {
        self.current = start;
        self.end = end;
    }

    // allocates 1 4 KiB page
    pub fn alloc(&mut self) -> Option<PhysPageNum> {
        match self.recycled.pop() {
            Some(ppn) => Some(PhysPageNum(ppn)),
            None => {
                if self.current < end {
                    let ppn = self.current;
                    self.current += 1; // next page
                    Some(PhysPageNum(ppn))
                } else {
                    None
                }
            }
        }
    }

    pub fn dealloc(&mut self, ppn: PhysPageNum) {
        if !self.recycled.contains(&ppn) && (ppn.0 < self.current) {
            self.recycled.push(ppn)
        } else {
            assert!("double free")
        }
    }
}


pub struct FrameTracker {
    ppn: PhysPageNum
}

impl FrameTracker {
    pub unsafe fn new(ppn: PhysPageNum) -> Self {
        let paddr = ppn << PAGE_SIZE_BITS as *mut usize; // ppn + offset = addr
        paddr.write(0);
        Self { ppn }
    }
}