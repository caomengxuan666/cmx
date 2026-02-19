#!/bin/bash
# CMX installation script - install executable and library files to system directory

set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

echo "🔧 Installing CMX..."

# Check if already compiled
if [ ! -f "$SCRIPT_DIR/target/release/cmx" ]; then
    echo "📦 Building..."
    cd "$SCRIPT_DIR"
    cargo build --release
fi

# Install executable file as cmx-bin
echo "📥 Installing executable to ~/.cargo/bin/cmx-bin..."
cp -v "$SCRIPT_DIR/target/release/cmx" ~/.cargo/bin/cmx-bin
chmod +x ~/.cargo/bin/cmx-bin

# Copy library files next to executable
echo "📚 Installing library files to ~/.cargo/bin/lib..."

# Find all required library files
LIB_DIR="$SCRIPT_DIR/target/release/build/cmx-core-*/out/lib"
BIN_DIR="$SCRIPT_DIR/target/release/build/cmx-core-*/out/build/bin"

# Create lib directory
mkdir -p ~/.cargo/bin/lib

# Copy library files
for dir in $LIB_DIR; do
    if [ -d "$dir" ]; then
        cp -v "$dir"/*.so ~/.cargo/bin/lib/ 2>/dev/null || true
    fi
done

for dir in $BIN_DIR; do
    if [ -d "$dir" ]; then
        cp -v "$dir"/*.so ~/.cargo/bin/lib/ 2>/dev/null || true
    fi
done

# Create wrapper script as cmx
echo "📝 Creating wrapper script ~/.cargo/bin/cmx..."
cat > ~/.cargo/bin/cmx << 'EOF'
#!/bin/bash
# CMX wrapper script - sets up environment variables and calls cmx-bin

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
export LD_LIBRARY_PATH="$SCRIPT_DIR/lib:$LD_LIBRARY_PATH"

exec "$SCRIPT_DIR/cmx-bin" "$@"
EOF

chmod +x ~/.cargo/bin/cmx

# Create configuration directory
mkdir -p ~/.cmx/models

echo ""
echo "✅ Installation complete!"
echo ""
echo "📝 Usage:"
echo "  cmx \"list current directory\""
echo "  cmx --choose \"list current directory\""
echo "  cmx talk"
echo ""
echo "📂 Wrapper script: ~/.cargo/bin/cmx"
echo "📂 Executable: ~/.cargo/bin/cmx-bin"
echo "📂 Library files: ~/.cargo/bin/lib/"
echo "📂 Config file: ~/.cmx/config.toml"
echo "📂 Model files: ~/.cmx/models/"
echo ""
echo "🎉 You can now use the cmx command!"
