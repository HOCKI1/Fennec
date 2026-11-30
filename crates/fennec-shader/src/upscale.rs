#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpscaleBackend {
    Fsr2,
    Fsr3,
    XeSs,
    BilinearPassThrough,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpscaleQualityMode {
    Quality,      // 1.5x scale (67% render resolution)
    Balanced,     // 1.7x scale (59% render resolution)
    Performance,  // 2.0x scale (50% render resolution)
    UltraPerformance, // 3.0x scale (33% render resolution)
}

impl UpscaleQualityMode {
    pub fn scale_factor(&self) -> f32 {
        match self {
            UpscaleQualityMode::Quality => 1.5,
            UpscaleQualityMode::Balanced => 1.7,
            UpscaleQualityMode::Performance => 2.0,
            UpscaleQualityMode::UltraPerformance => 3.0,
        }
    }

    pub fn calculate_render_resolution(&self, target_width: u32, target_height: u32) -> (u32, u32) {
        let factor = self.scale_factor();
        let render_w = ((target_width as f32 / factor).round() as u32) & !1;
        let render_h = ((target_height as f32 / factor).round() as u32) & !1;
        (render_w.max(640), render_h.max(360))
    }
}

pub struct UpscalePipeline {
    pub backend: UpscaleBackend,
    pub quality: UpscaleQualityMode,
    pub target_width: u32,
    pub target_height: u32,
    pub render_width: u32,
    pub render_height: u32,
}

impl UpscalePipeline {
    pub fn new(backend: UpscaleBackend, quality: UpscaleQualityMode, target_width: u32, target_height: u32) -> Self {
        let (render_width, render_height) = quality.calculate_render_resolution(target_width, target_height);
        Self {
            backend,
            quality,
            target_width,
            target_height,
            render_width,
            render_height,
        }
    }

    /// Returns estimated VRAM bandwidth and render target savings in MB for 4K/1440p targets.
    pub fn estimated_vram_savings_mb(&self) -> f64 {
        let full_res_pixels = (self.target_width * self.target_height) as f64;
        let scaled_res_pixels = (self.render_width * self.render_height) as f64;
        
        // Approximate 8 render targets (GBuffers + Depth + HDR + Velocity) at 16 bytes/pixel
        let bytes_per_pixel = 16.0 * 8.0;
        let full_size = (full_res_pixels * bytes_per_pixel) / (1024.0 * 1024.0);
        let scaled_size = (scaled_res_pixels * bytes_per_pixel) / (1024.0 * 1024.0);

        full_size - scaled_size
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_upscale_resolution_calculation() {
        let pipeline = UpscalePipeline::new(
            UpscaleBackend::Fsr2,
            UpscaleQualityMode::Quality,
            3840,
            2160,
        );

        assert_eq!(pipeline.render_width, 2560);
        assert_eq!(pipeline.render_height, 1440);
        assert!(pipeline.estimated_vram_savings_mb() > 500.0);
    }
}
