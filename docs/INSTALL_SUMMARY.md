# CMX Installation Files Summary

## File List

### Script Files

1. **install.sh** - Installation script
   - Compiles the project
   - Installs binary to `~/.local/bin/cmx`
   - Installs library files to `~/.local/lib/cmx/`
   - Automatically configures environment variables
   - Usage: `./install.sh`

2. **run.sh** - Quick test script (recommended for development)
   - Automatically finds library files
   - Automatically sets LD_LIBRARY_PATH
   - No need to manually configure environment variables
   - Usage: `./run.sh [command]`
   - Example: `./run.sh "list files"`

3. **run_cmx.sh** - Old test script
   - Kept for compatibility
   - Recommended to use `run.sh` instead

4. **cmx.env.sh** - Environment variable configuration file
   - Contains environment variable setup examples
   - Can be sourced into shell configuration
   - Usage: `source cmx.env.sh`

### Documentation Files

1. **SETUP.md** - Detailed installation and configuration guide
   - Three installation methods
   - Best practices
   - Common Q&A
   - Uninstall and update instructions

2. **README_ZH.md** - Chinese project documentation
   - Project overview
   - Feature description
   - Usage examples
   - Quick start guide

3. **INSTALL_SUMMARY.md** - This file
   - Installation file description
   - Quick reference

## Quick Reference

### Development Environment (Recommended)

```bash
# Build
cargo build --release

# Use quick test script
./run.sh "list files"

# Create alias (optional)
echo "alias cmx='$(pwd)/run.sh'" >> ~/.bashrc
```

### Production Environment (Recommended)

```bash
# Run installation script
./install.sh

# Reload configuration
source ~/.bashrc

# Use directly
cmx "list files"
```

### Manual Environment Variable Setup

```bash
# Find library files
export LD_LIBRARY_PATH="$(find target/release/build -name 'libllama.so' -exec dirname {} \; | head -1):$LD_LIBRARY_PATH"

# Set environment variables
export CMX_LIB_DIR="$HOME/.local/lib/cmx"
export LD_LIBRARY_PATH="$CMX_LIB_DIR:$LD_LIBRARY_PATH"

# Run
./target/release/cmx "list files"
```

## File Locations

After installation, files are located at:

```
~/.local/bin/cmx              # Binary file
~/.local/lib/cmx/libllama.so  # Library file
~/.cmx/                       # Configuration and data directory
```

## Troubleshooting

### Problem: Cannot find libllama.so

**Solution:**
```bash
# Use run.sh (automatically solves it)
./run.sh "test"

# Or run installation script
./install.sh
```

### Problem: Need to rebuild every time

**Solution:**
```bash
# Run installation script to install to system
./install.sh
```

### Problem: Want to use from any directory

**Solution:**
```bash
# Method 1: Add to PATH
export PATH="$HOME/.local/bin:$PATH"
cmx "test"

# Method 2: Create symbolic link
sudo ln -s /home/cmx/codespace/cmx/run.sh /usr/local/bin/cmx

# Method 3: Use alias
echo "alias cmx='$(pwd)/run.sh'" >> ~/.bashrc
```

## Verify Installation

```bash
# Check version
cmx --version

# View help
cmx --help

# Test command
cmx "list current directory"
```

## Uninstall

```bash
# Delete binary
rm -f ~/.local/bin/cmx

# Delete library files
rm -rf ~/.local/lib/cmx

# Delete configuration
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