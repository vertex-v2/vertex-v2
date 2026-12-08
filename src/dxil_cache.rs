#[derive(Debug, Clone, Copy)]
pub struct VertexTarget {
    pub vram_gb: u32,
    pub ram_gb: u32,
}

pub fn tier_label(t: VertexTarget) -> &'static str {
    if t.vram_gb >= 16 && t.ram_gb >= 32 {
        "HIGH_HEADROOM"
    } else if t.vram_gb >= 8 && t.ram_gb >= 16 {
        "MAINSTREAM_8GB"
    } else {
        "BELOW_MINIMUM"
    }
}
