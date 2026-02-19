# CMX Installation Guide

## 🚀 Quick Installation

```bash
# 1. Build (if not already built)
export PATH="/usr/local/cuda-12.6/bin:$PATH"
export CUDACXX="/usr/local/cuda-12.6/bin/nvcc"
cargo build --release

# 2. Install to system
./install.sh
```

After installation, you can run it in two ways:

```bash
# Method 1: Use wrapper script (recommended, auto-sets environment variables)
cmx "list current directory"

# Method 2: Manually set environment variables
LD_LIBRARY_PATH=~/.cargo/bin/lib:$LD_LIBRARY_PATH ~/.cargo/bin/cmx-bin "list current directory"
```

## 📦 Installation Contents

- **Wrapper Script**: `~/.cargo/bin/cmx` (recommended)
- **Executable**: `~/.cargo/bin/cmx-bin`
- **Library Files**: `~/.cargo/bin/lib/`
- **Config Directory**: `~/.cmx/`
- **Model Directory**: `~/.cmx/models/`

## 🗑️ Uninstall

```bash
./uninstall.sh
```

## 🔧 Development Mode

If you just want to quickly test without installing:

```bash
./run.sh "query content"
```

This script automatically sets LD_LIBRARY_PATH, no sudo required.

## 📝 Notes

- Installation requires compiling C++ code, CUDA environment needed
- Using `cmx` automatically sets all necessary environment variables
- Library files are packaged in `~/.cargo/bin/lib/`, no need to manually set LD_LIBRARY_PATH

## 🎯 Advantages

Advantages of using the wrapper script:

1. **Globally Available** - Use `cmx` command from any terminal
2. **Auto Environment Setup** - Wrapper script sets all necessary environment variables
3. **Easy Management** - Easy to install/uninstall
4. **Clear Versioning** - Tracks installed versions
5. **No Sudo Required** - All files are in user directory