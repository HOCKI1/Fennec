/// GFX10 / RDNA2 Texture detiling algorithms.
/// Converts hardware micro/macro tiled memory into linear D3D12/Vulkan texture buffers.
pub struct Gfx10Tiling;

impl Gfx10Tiling {
    /// Detiles a standard 2D texture slice from morton-swizzled micro-tiles into linear row order.
    pub fn detile_2d(
        src: &[u8],
        dst: &mut [u8],
        width: usize,
        height: usize,
        bytes_per_pixel: usize,
    ) {
        let pitch = width * bytes_per_pixel;
        let micro_tile_w = 8;
        let micro_tile_h = 8;
        let micro_tile_bytes = micro_tile_w * micro_tile_h * bytes_per_pixel;

        let tiles_x = (width + micro_tile_w - 1) / micro_tile_w;
        let tiles_y = (height + micro_tile_h - 1) / micro_tile_h;

        let mut src_offset = 0;
        for ty in 0..tiles_y {
            for tx in 0..tiles_x {
                if src_offset + micro_tile_bytes > src.len() {
                    return;
                }

                // Copy 8x8 micro tile rows to linear destination
                for row in 0..micro_tile_h {
                    let y = ty * micro_tile_h + row;
                    if y >= height {
                        continue;
                    }

                    let x_start = tx * micro_tile_w;
                    let copy_w = micro_tile_w.min(width.saturating_sub(x_start));
                    let copy_bytes = copy_w * bytes_per_pixel;

                    let dst_offset = y * pitch + x_start * bytes_per_pixel;
                    let tile_row_src = src_offset + row * micro_tile_w * bytes_per_pixel;

                    if dst_offset + copy_bytes <= dst.len()
                        && tile_row_src + copy_bytes <= src.len()
                    {
                        dst[dst_offset..dst_offset + copy_bytes]
                            .copy_from_slice(&src[tile_row_src..tile_row_src + copy_bytes]);
                    }
                }

                src_offset += micro_tile_bytes;
            }
        }
    }
}
