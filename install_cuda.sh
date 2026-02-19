#!/bin/bash
# CUDA Toolkit installation script for Ubuntu 24.04

set -e

echo "======================================"
echo "CUDA Toolkit Installation Script"
echo "System: Ubuntu 24.04"
echo "======================================"

# Check if already installed
if command -v nvcc &> /dev/null; then
    echo "✓ CUDA Toolkit already installed"
    nvcc --version
    echo ""
    echo "If you need to reinstall, please uninstall first:"
    echo "  sudo apt-get remove cuda-toolkit*"
    exit 0
fi

# Check CUDA repository
if [ ! -f /etc/apt/sources.list.d/cuda-ubuntu2404-x86_64.list ]; then
    echo "[1/4] Configuring CUDA repository..."
    cd /tmp
    wget https://developer.download.nvidia.com/compute/cuda/repos/ubuntu2404/x86_64/cuda-keyring_1.1-1_all.deb -O cuda-keyring.deb
    sudo dpkg -i cuda-keyring.deb
    sudo apt-get update
else
    echo "[1/4] CUDA repository configured"
fi

# Search available versions
echo "[2/4] Checking available CUDA versions..."
apt-cache search cuda-toolkit | grep -E "^cuda-toolkit-12-[0-9]" | sort -t '-' -k3 -n | head -5

# Install latest CUDA 12.x version (compatible with driver)
echo ""
echo "[3/4] Installing CUDA Toolkit 12.6 (recommended)..."
sudo apt-get install -y cuda-toolkit-12-6

# Configure environment variables
echo "[4/4] Configuring environment variables..."

CUDA_PATH="/usr/local/cuda-12.6"
if [ ! -d "$CUDA_PATH" ]; then
    CUDA_PATH="/usr/local/cuda"
fi

# Check if already configured
if grep -q "cuda" ~/.zshrc; then
    echo "Environment variables already configured, skipping"
else
    echo "" >> ~/.zshrc
    echo "# CUDA Toolkit" >> ~/.zshrc
    echo "export PATH=$CUDA_PATH/bin:\$PATH" >> ~/.zshrc
    echo "export LD_LIBRARY_PATH=$CUDA_PATH/lib64:\$LD_LIBRARY_PATH" >> ~/.zshrc
    echo "export CUDA_HOME=$CUDA_PATH" >> ~/.zshrc
    echo "Environment variables added to ~/.zshrc"
fi

# Take effect immediately
export PATH=$CUDA_PATH/bin:$PATH
export LD_LIBRARY_PATH=$CUDA_PATH/lib64:$LD_LIBRARY_PATH
export CUDA_HOME=$CUDA_PATH

echo ""
echo "======================================"
echo "✓ CUDA Toolkit installation complete!"
echo "======================================"
echo ""
echo "Verify installation:"
nvcc --version
echo ""
echo "Rebuild CMX to enable GPU:"
echo "  cd ~/codespace/cmx"
echo "  cargo clean"
echo "  cargo build --release"
echo ""
echo "Then run:"
echo "  source ~/.zshrc"
echo ""