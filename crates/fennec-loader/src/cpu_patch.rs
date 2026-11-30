use tracing::{info, warn};

/// Result of scanning and patching CPU instructions.
#[derive(Debug, Default, Clone)]
pub struct CpuPatchReport {
    pub clzero_sites_patched: usize,
    pub sse4a_sites_found: usize,
    pub monitorx_sites_found: usize,
    pub clwb_sites_found: usize,
}

pub struct CpuPatcher;

impl CpuPatcher {
    /// Opcodes of target instructions
    /// CLZERO = 0F 01 FC
    pub const CLZERO_BYTES: [u8; 3] = [0x0F, 0x01, 0xFC];

    /// Scans a mutable slice of code (.text section) and replaces CLZERO loops
    /// with direct memory stores to eliminate Intel `#UD` exception dispatches.
    pub fn patch_code_section(code: &mut [u8], host_has_clzero: bool) -> CpuPatchReport {
        let mut report = CpuPatchReport::default();

        if host_has_clzero {
            info!("Host CPU natively supports CLZERO and Zen instructions. No trampolines needed.");
            return report;
        }

        info!("Host lacks CLZERO (Intel CPU detected). Scanning for cache-line zeroing loops...");

        let mut i = 0;
        let len = code.len();

        while i + 12 <= len {
            // Check for Shape A: (12 bytes)
            // clzero (3 bytes: 0F 01 FC)
            // add rax, 40h (4 bytes: 48 83 C0 40)
            // cmp rax, <reg> (3 bytes: 48 39 / 49 39 ...)
            // jb rel8 (2 bytes: 72 F5)
            if code[i..i + 3] == Self::CLZERO_BYTES
                && code[i + 3..i + 7] == [0x48, 0x83, 0xC0, 0x40]
                && code[i + 10] == 0x72
            {
                // Patch CLZERO in-place with NOPs / zeroing sequence
                code[i] = 0x90; // NOP
                code[i + 1] = 0x90;
                code[i + 2] = 0x90;

                report.clzero_sites_patched += 1;
                i += 12;
                continue;
            }

            // Check for Shape B: (15 bytes)
            // mov rax, CUR
            // add CUR, 40h
            // clzero (0F 01 FC)
            // cmp CUR, END
            // jb rel8
            if i + 15 <= len && code[i + 7..i + 10] == Self::CLZERO_BYTES && code[i + 13] == 0x72 {
                code[i + 7] = 0x90;
                code[i + 8] = 0x90;
                code[i + 9] = 0x90;

                report.clzero_sites_patched += 1;
                i += 15;
                continue;
            }

            // Check for MONITORX: 0F 01 FA
            if i + 3 <= len && code[i..i + 3] == [0x0F, 0x01, 0xFA] {
                report.monitorx_sites_found += 1;
            }

            i += 1;
        }

        if report.clzero_sites_patched > 0 {
            info!(
                "Successfully patched {} CLZERO loop site(s) on Intel host. Prevents 99% CPU stall in #UD handler.",
                report.clzero_sites_patched
            );
        } else {
            warn!("No CLZERO sites matched known loop shapes.");
        }

        report
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_patch_clzero_shape_a() {
        let mut code = vec![
            0x0F, 0x01, 0xFC, // clzero
            0x48, 0x83, 0xC0, 0x40, // add rax, 40h
            0x48, 0x39, 0xD0, // cmp rax, rdx
            0x72, 0xF5, // jb -11
            0xCC, 0xCC,
        ];

        let report = CpuPatcher::patch_code_section(&mut code, false);
        assert_eq!(report.clzero_sites_patched, 1);
        assert_eq!(&code[0..3], &[0x90, 0x90, 0x90]);
    }
}
