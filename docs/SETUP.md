# CMX Installation and Configuration Guide

## Quick Start

### Method 1: Use Quick Test Script (Recommended for Development)

```bash
# 1. Build the project
cargo build --release

# 2. Run using run.sh script (auto-sets library path)
./run.sh --help

# 3. Or create an alias
echo "alias cmx='$(pwd)/run.sh'" >> ~/.bashrc
source ~/.bashrc
```

### Method 2: Use Installation Script (Recommended for Production)

```bash
# Run installation script
./install.sh

# Reload shell configuration
source ~/.bashrc  # or source ~/.zshrc

# Verify installation
cmx --version
```

### Method 3: Manually Set Environment Variables

```bash
# Add to ~/.bashrc or ~/.zshrc
export CMX_LIB_DIR="$HOME/.local/lib/cmx"
export LD_LIBRARY_PATH="$CMX_LIB_DIR:$LD_LIBRARY_PATH"

# Reload
source ~/.bashrc
```

## Best Practices

### Development Environment

**Recommended to use run.sh script:**

```bash
# Advantages:
# 1. Automatically finds library files
# 2. No need to manually set environment variables
# 3. Easy to test different versions

./run.sh "list files"
./run.sh --help
./run.sh serve --port 8080
```

### Production Environment

**Recommended to use installation script:**

```bash
# 1. Install to system
./install.sh

# 2. Use directly (no path needed)
cmx "list files"
cmx serve --port 8080

# 3. Set as system service (optional)
sudo cp systemd/cmx.service /etc/systemd/system/
sudo systemctl enable cmx
sudo systemctl start cmx
```

### Environment Variables

| Variable | Purpose | Example |
|----------|---------|---------|
| `LD_LIBRARY_PATH` | Dynamic library search path | `export LD_LIBRARY_PATH="$HOME/.local/lib/cmx:$LD_LIBRARY_PATH"` |
| `CMX_LIB_DIR` | CMX library directory | `export CMX_LIB_DIR="$HOME/.local/lib/cmx"` |
| `CMX_MODEL_PATH` | Model file path | `export CMX_MODEL_PATH="$HOME/.cmx/models/model.gguf"` |

## Common Issues

### 1. libllama.so not found

**Error message:**
```
error while loading shared libraries: libllama.so: cannot open shared object file
```

**Solution:**
```bash
# Method 1: Use run.sh
./run.sh "test"

# Method 2: Set environment variables
export LD_LIBRARY_PATH="$(find target/release/build -name 'libllama.so' -exec dirname {} \; | head -1):$LD_LIBRARY_PATH"

# Method 3: Run installation script
./install.sh
```

### 2. Need to reset environment variables every time

**Solution:**
```bash
# Add to shell configuration file
echo 'export LD_LIBRARY_PATH="$HOME/.local/lib/cmx:$LD_LIBRARY_PATH"' >> ~/.bashrc
source ~/.bashrc
```

### 3. Want to use from different directories

**Solution:**
```bash
# Method 1: Use absolute path
/home/cmx/codespace/cmx/run.sh "test"

# Method 2: Add to PATH
export PATH="$HOME/.local/bin:$PATH"
cmx "test"

# Method 3: Create symbolic link
sudo ln -s /home/cmx/codespace/cmx/run.sh /usr/local/bin/cmx
```

## Directory Structure

```
~/.cmx/                      # CMX configuration directory
├── config.toml              # Configuration file
├── prompt.txt               # Custom prompt
├── models/                  # Model files
│   └── qwen-*.gguf
└── sessions/                # Session data
    └── *.json

~/.local/                    # Local installation directory
├── bin/
│   └── cmx                  # Binary file
└── lib/
    └── cmx/
        └── libllama.so      # Dynamic library
```

## Uninstall

```bash
# Delete binary
rm -f ~/.local/bin/cmx

# Delete library files
rm -rf ~/.local/lib/cmx

# Delete configuration and data
rm -rf ~/.cmx

# Remove environment variables from shell configuration
# Edit ~/.bashrc or ~/.zshrc, remove CMX-related lines
```

## Update

```bash
# Pull latest code
git pull

# Rebuild
cargo build --release

# Reinstall
./install.sh
```