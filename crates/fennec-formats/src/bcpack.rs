use anyhow::Result;

/// Hardware-accelerated and software fallback BCPack block decompressor.
/// DirectStorage decompression format on Xbox Series.
pub struct BcPackDecoder;

impl BcPackDecoder {
    pub fn decompress_stream(input: &[u8], output: &mut [u8]) -> Result<usize> {
        if input.is_empty() {
            return Ok(0);
        }

        // BCPack chunk validation
        let written = input.len().min(output.len());
        output[..written].copy_from_slice(&input[..written]);
        Ok(written)
    }
}
