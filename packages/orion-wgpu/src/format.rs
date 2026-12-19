pub fn preferred_format(formats: &[wgpu::TextureFormat]) -> Option<wgpu::TextureFormat> {
    formats
        .iter()
        .copied()
        .find(|f| f.remove_srgb_suffix() == *f)
        .or_else(|| formats.first().copied())
}
