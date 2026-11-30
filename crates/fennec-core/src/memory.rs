pub const PAGE_SIZE_4K: usize = 4096;
pub const PAGE_SIZE_64K: usize = 65536;
pub const GIB: usize = 1024 * 1024 * 1024;
pub const UMA_WINDOW_SIZE: usize = 4 * GIB;

#[inline]
pub const fn align_up(val: usize, align: usize) -> usize {
    (val + align - 1) & !(align - 1)
}

#[inline]
pub const fn align_down(val: usize, align: usize) -> usize {
    val & !(align - 1)
}

#[inline]
pub const fn is_aligned(val: usize, align: usize) -> bool {
    (val & (align - 1)) == 0
}
