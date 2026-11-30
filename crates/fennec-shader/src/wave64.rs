use tracing::info;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WaveModel {
    NativeWave64,        // AMD RDNA2/3/4 native 64-lane waves
    EmulatedWave32Halves, // NVIDIA / Intel 32-lane wave split
}

/// Wave64 on Wave32 Adapter.
/// On hardware where WaveLaneCountMax < 64 (e.g. NVIDIA Ada/Blackwell/Ampere),
/// a 64-thread console wave is split into two consecutive hardware wave32s
/// ("halves") sharing threadgroup storage, exchanging ballot masks and scalar values.
pub struct Wave64Adapter {
    model: WaveModel,
}

impl Wave64Adapter {
    pub fn new(max_wave_lanes: u32) -> Self {
        let model = if max_wave_lanes >= 64 {
            info!("GPU adapter supports native Wave64. Emulation disabled.");
            WaveModel::NativeWave64
        } else {
            info!("GPU adapter max lane count is {} (Wave32). Enabling Wave64 halves lowering.", max_wave_lanes);
            WaveModel::EmulatedWave32Halves
        };

        Self { model }
    }

    pub fn model(&self) -> WaveModel {
        self.model
    }

    /// Emits the HLSL / DXIL preamble required for Wave64 emulation if needed.
    pub fn generate_preamble(&self) -> &'static str {
        match self.model {
            WaveModel::NativeWave64 => "[WaveSize(64)]\n",
            WaveModel::EmulatedWave32Halves => {
                r#"// Fennec Wave64-on-Wave32 lowering prelude
[WaveSize(32)]
groupshared uint s_wave_ballot_lo;
groupshared uint s_wave_ballot_hi;
groupshared uint s_wave_scalar_exchange[32];

uint2 fennec_exchange_ballot64(bool cond, uint half_idx) {
    uint b = WaveActiveBallot(cond).x;
    if (half_idx == 0) s_wave_ballot_lo = b;
    else s_wave_ballot_hi = b;
    GroupMemoryBarrierWithGroupSync();
    return uint2(s_wave_ballot_lo, s_wave_ballot_hi);
}
"#
            }
        }
    }
}
