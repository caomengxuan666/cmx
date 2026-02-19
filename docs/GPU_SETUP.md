# GPU Acceleration Setup Guide

## Current Status

Your system detected:
- GPU: NVIDIA GeForce GTX 1060 6GB
- NVIDIA Driver: Installed (535.288.01, CUDA 12.2)
- CUDA Toolkit: Not detected

## Methods to Enable GPU Acceleration

### Method 1: Install CUDA Toolkit (Recommended)

```bash
# Ubuntu/Debian
wget https://developer.download.nvidia.com/compute/cuda/repos/ubuntu2204/x86_64/cuda-ubuntu2204.pin
sudo mv cuda-ubuntu2204.pin /etc/apt/preferences.d/cuda-repository-pin-600
wget https://developer.download.nvidia.com/compute/cuda/12.2.2/local_installers/cuda-repo-ubuntu2204-12-2-local_12.2.2-535.104.05-1_amd64.deb
sudo dpkg -i cuda-repo-ubuntu2204-12-2-local_12.2.2-535.104.05-1_amd64.deb
sudo cp /var/cuda-repo-ubuntu2204-12-2-local/cuda-*-keyring.gpg /usr/share/keyrings/
sudo apt-get update
sudo apt-get -y install cuda-toolkit-12-2

# Set environment variables
echo 'export PATH=/usr/local/cuda-12.2/bin:$PATH' >> ~/.bashrc
echo 'export LD_LIBRARY_PATH=/usr/local/cuda-12.2/lib64:$LD_LIBRARY_PATH' >> ~/.bashrc
source ~/.bashrc
```

Rebuild after installation:
```bash
cargo clean
cargo build --release
```

### Method 2: Use Pre-compiled CUDA Libraries

If you don't want to install the full CUDA Toolkit, you can:

1. Download pre-compiled CUDA version from llama.cpp GitHub Releases
2. Replace llama libraries in `target/release/build/`
3. Rebuild

### Method 3: Continue Using CPU (Current Mode)

CPU mode works fine, just slower (about 3-5x slower than GPU).

## Verify GPU is Enabled

Run the following command and check the output:

```bash
timeout 5 ./run.sh "test" 2>&1 | head -20
```

If you see output like this, GPU is enabled:
```
load_tensors: layer   0 assigned to device CUDA, is_swa = 0
load_tensors: layer   1 assigned to device CUDA, is_swa = 0
...
```

If all layers show `assigned to device CPU`, GPU is not enabled.

## Performance Comparison

- CPU Mode: ~5-10 tokens/second
- GPU Mode: ~30-50 tokens/second (GTX 1060)
- High-end GPU (RTX 4090): ~200+ tokens/second

## Troubleshooting

### Problem: Compile error - CUDA not found

**Solution**: Ensure CUDA Toolkit is installed and environment variables are set

### Problem: Runtime error "CUDA out of memory"

**Solution**: Reduce the number of offloaded layers
Modify `max_layers` value in `crates/core/src/gpu.rs`

### Problem: GPU detected but not used

**Solution**: Check if CUDA is enabled during llama.cpp compilation
Check CMake output for `LLAMA_CUBLAS ON`