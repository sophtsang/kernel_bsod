
use super::address::*;
use bitflags::bitflags;
use alloc::vec::Vec;
// one page table per process
// Sv39 is three-level page table: 

// page table entry has flags:
//  7             0
// [D A G U X W R V]
// with bitflags can do sstuff like .contains(D) for checking dirty
// .clear() removes all flags
// if R, W, or X is set to 1, then we have a leaf node
bitflags! { 
    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    pub struct PTEFlags: u8 { // 1 bit per flag -> total 1 byte
        const V = 1 << 0; // valid
        const R = 1 << 1; // read
        const W = 1 << 2; // write
        const X = 1 << 3; // can execute page
        const U = 1 << 4; // user mode
        const G = 1 << 5; // global
        const A = 1 << 6; // has pte been accessed before
        const D = 1 << 7; // dirty bit
    }
}
// page table entry
// 4 KiB pages
// a page table page in Sv39 contains 2^9 page table entries, 8 bytes each = 64 bits
//  63 62 61 60       54 53     28 27     19 18     10 9    8 7 6 5 4 3 2 1 0
// [N][PBMT][ Reserved ][ PPN[2] ][ PPN[1] ][ PPN[0] ][ RSW ][D A G U X W R V]
// bit 63: N is reserved for use by the Svnapot extension
// bit 62-61: reserved fo use by the Svpbmt extension
// bit 60-54: reserved for future standard use
// if reserved, then zeroed out
#[repr(C)]
#[derive(Copy, Clone)]
pub struct PageTableEntry(pub usize); // usize = 64 bits i hope

impl PageTableEntry {
    pub fn new(ppn: PhysPageNum, flags: PTEFlags) -> Self {
        Self(ppn.0 << 10 | flags.bits() as usize)
    }

    pub fn ppn(&self) -> PhysPageNum {
        // get bits 53-10, cut off lowest 10 bits, then bit mask
        PhysPageNum(self.0 >> 10 & ((1 << 44) - 1))
    }

    pub fn flags(&self) -> PTEFlags {
        // truncates after bit 8
        PTEFlags::from_bits_truncate(self.0 as u8)
    }

    pub fn is_valid(&self) -> bool {
        self.flags().contains(PTEFlags::V)
    }
}

// 2^39 virtual mem or 39-bits of virtual-address space, divided into pages
// virtual address is partitioned as: 27-bit VPN
// 38        30 29       21 20       12 11                 0
// [  VPN[2]  ][  VPN[1]  ][  VPN[0]  ][    page offset    ]
// instruction fetch addresses and load and store effective addresses are 64 bits
// and must have bits 63-39 equal to bit 38 of virtual address
// 
// physical address is partitioned as: 44-bit PPN
// 55          30 29         21 20         12 11           0
// [   PPN[2]   ][   PPN[1]   ][   PPN[0]   ][ page offset ]
// virtual and physical address both have 12-bit offset
// page table is exactly the size of a page and must be aligned to a
// page boundary
// physical page number of the root page table is stored in the satp
// register's PPN field

// translate VPN to PPN via 3-level page table
// this is actually modeled by a 3-level tree
pub struct PageTable {
    root_ppn: PhysPageNum,
    // frames: Vec<FrameTracker>
}

impl PageTable {
    pub fn new() {
        todo!("idk")
    }

    #[extern C]
    unsafe fn token() {
        // get satp
        todo!("idk")
    }

    pub fn map(vpn: VirtPageNum, ppn: PhysPageNum, flags: PTEFlags)  {
        todo!("idk")
    }

    // when a new process is spawned, it is the OS' responsibility to 
    // build a new process address space via map and also construct PCB
    pub fn walk(vpn: VirtPageNum, create: bool) {
        // walk down page table tree
        let vpns = vpn.split_vpns(); // [VPN[0], VPN[1], VPN[2]]
        todo!("Idk")
    }
}