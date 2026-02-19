#!/bin/bash
# Development test script - quickly run uninstalled CMX
# For production, use: ./install.sh then run cmx command directly

# Get script directory
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

# Find library files
LIB_FILE=$(find "$SCRIPT_DIR/target/release/build" -name "libllama.so" 2>/dev/null | head -1)

if [ -z "$LIB_FILE" ]; then
    echo "❌ Error: libllama.so not found, please run: cargo build --release"
    exit 1
fi

LIB_DIR=$(dirname "$LIB_FILE")

# Set CUDA environment variables (if installed)
if [ -d "/usr/local/cuda-12.6" ]; then
    export PATH="/usr/local/cuda-12.6/bin:$PATH"
    export LD_LIBRARY_PATH="/usr/local/cuda-12.6/lib64:$LD_LIBRARY_PATH"
    export CUDA_HOME="/usr/local/cuda-12.6"
elif [ -d "/usr/local/cuda" ]; then
    export PATH="/usr/local/cuda/bin:$PATH"
    export LD_LIBRARY_PATH="/usr/local/cuda/lib64:$LD_LIBRARY_PATH"
    export CUDA_HOME="/usr/local/cuda"
fi

# Set library path
export LD_LIBRARY_PATH="$LIB_DIR:$LD_LIBRARY_PATH"

# Run program (logs already filtered at C++ level)
exec "$SCRIPT_DIR/target/release/cmx" "$@"
