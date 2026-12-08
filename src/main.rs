mod dxil_cache;
use dxil_cache::{tier_label, VertexTarget};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut vram = 8u32;
    let mut ram = 16u32;
    let mut cache = String::from("./shader_cache");
    let mut i = 1;
    while i + 1 < args.len() {
        match args[i].as_str() {
            "--vram" => { vram = args[i + 1].parse().unwrap_or(8); i += 1; }
            "--ram" => { ram = args[i + 1].parse().unwrap_or(16); i += 1; }
            "--cache-dir" => { cache = args[i + 1].clone(); i += 1; }
            _ => {}
        }
        i += 1;
    }
    let tier = tier_label(VertexTarget { vram_gb: vram, ram_gb: ram });
    println!("gta-6-vertex-v2 | dxil=enabled | vram={}GB ram={}GB | cache={} -> {}", vram, ram, cache, tier);
}
