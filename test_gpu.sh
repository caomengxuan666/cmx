#!/bin/bash
# GPU acceleration test script

echo "======================================"
echo "CMX GPU Acceleration Test"
echo "======================================"
echo ""

# Test 1: Check CUDA installation
echo "[1/4] Checking CUDA installation..."
if command -v nvcc &> /dev/null; then
    echo "✓ nvcc installed"
    nvcc --version | head -2
else
    echo "✗ nvcc not installed"
    echo "  Please run: ./install_cuda.sh"
fi
echo ""

# Test 2: Check GPU driver
echo "[2/4] Checking GPU driver..."
if command -v nvidia-smi &> /dev/null; then
    echo "✓ NVIDIA driver installed"
    nvidia-smi --query-gpu=name,driver_version,cuda_version --format=csv,noheader
else
    echo "✗ NVIDIA driver not installed"
fi
echo ""

# Test 3: Check if GPU acceleration is enabled
echo "[3/4] Checking GPU acceleration status..."
OUTPUT=$(timeout 8 ./run.sh "test" 2>&1)
if echo "$OUTPUT" | grep -q "GGML_CUDA"; then
    echo "✓ CUDA support compiled"
    if echo "$OUTPUT" | grep -q "assigned to device CUDA"; then
        echo "✓ GPU acceleration enabled"
        echo "$OUTPUT" | grep "layer.*assigned to device CUDA" | wc -l | xargs echo "  Layers:"
    else
        echo "✗ GPU acceleration not enabled (all layers on CPU)"
        echo "  Please rebuild: cargo clean && cargo build --release"
    fi
else
    echo "✗ CUDA support not compiled"
    echo "  Please rebuild: cargo clean && cargo build --release"
fi
echo ""

# Test 4: Performance test
echo "[4/4] Performance test..."
echo "  Generating command: 'list current directory files'"
START=$(date +%s)
OUTPUT=$(timeout 15 ./run.sh "list current directory files" 2>&1)
END=$(date +%s)
DURATION=$((END - START))

if echo "$OUTPUT" | grep -q "\"command\""; then
    echo "✓ Generation successful"
    echo "  Elapsed: ${DURATION}s"
    if [ $DURATION -lt 5 ]; then
        echo "  Performance: Excellent (GPU acceleration)"
    elif [ $DURATION -lt 10 ]; then
        echo "  Performance: Good"
    else
        echo "  Performance: Average (possibly using CPU)"
    fi
else
    echo "✗ Generation failed or timeout"
fi
echo ""

echo "======================================"
echo "Test completed"
echo "======================================"