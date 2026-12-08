# gta-6-vertex-v2

Hardware profiling utilities and **DirectX 12 (DXIL)** shader-cache diagnostics for **GTA 6 Vertex V2**—a compatibility and shader-translation preset targeting mainstream **8 GB+ VRAM / 16 GB RAM** desktop configurations alongside frame-generation pacing.

  <img width="1920" height="1080" alt="image" src="https://github.com/user-attachments/assets/ac9ec57c-7991-4e28-8346-2eac4493c64d" />

<img width="739" height="415" alt="image" src="https://github.com/user-attachments/assets/24f3c78e-442c-4027-a76e-20b8c23db164" />
<img width="1200" height="675" alt="image" src="https://github.com/user-attachments/assets/547b42d4-4875-4108-a401-f994d9860968" />

> [!NOTE]
> No copyrighted game files, console executables, or third-party binaries are hosted in this repository. Only open-source Rust host checks and TOML shader-cache templates are included.

<p align="center">
<img width="1280" height="719" alt="images2" src="https://github.com/user-attachments/assets/1789f37c-0cc9-4737-97a6-7e04af464533" />
<img width="739" height="415" alt="image" src="https://github.com/user-attachments/assets/2b904174-f8a8-441c-b353-6a4f5cbf3498" />


## Vertex V2 Shader & Memory Targets

| Profile | Target Hardware | Shader Pipeline | Notes |
| --- | --- | --- | --- |
| **Mainstream** | 8 GB VRAM / 16 GB RAM | DXIL + dynamic resolution | Requires full first-run shader pre-compile |
| **High Headroom** | 16 GB VRAM / 32 GB RAM | DXIL + frame generation | Reduced asset streaming pop-in |

<p align="center">
<img width="1200" height="630" alt="images3" src="https://github.com/user-attachments/assets/169b0829-610d-44f4-b7a4-ed6a72d5c0fe" />

<img width="1200" height="630" alt="images4" src="https://github.com/user-attachments/assets/3b0bcb25-785f-4c18-b26c-5c0e9e16ba59" />

## Running the DXIL & VRAM Readiness Check (Rust)

```bash
cargo run --release -- --vram 8 --ram 16 --cache-dir ./shader_cache
```
