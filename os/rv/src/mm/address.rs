#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct PhysAddr(pub usize);     // byte address in RAM
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct VirtAddr(pub usize);     // byte address a program uses
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct PhysPageNum(pub usize);  // PhysAddr >> 12
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct VirtPageNum(pub usize);  // VirtAddr >> 12

// remember that the format of virtual address
// 38        30 29       21 20       12 11                 0
// [  VPN[2]  ][  VPN[1]  ][  VPN[0]  ][    page offset    ]
impl VirtPageNum {
    pub fn split_vpns(&self) -> [usize; 3] {
        let vpn0 = self.0 & ((1 << 9) - 1);
        let vpn1 = (self.0 >> 9) & ((1 << 9) - 1);
        let vpn2 = (self.0 >> 18) & ((1 << 9) - 1);
        return vec![vpn0, vpn1, vpn2]
    }
}