# CMX 安装指南

## 🚀 快速安装

```bash
# 1. 编译（如果还没有编译）
export PATH="/usr/local/cuda-12.6/bin:$PATH"
export CUDACXX="/usr/local/cuda-12.6/bin/nvcc"
cargo build --release

# 2. 安装到系统
./install.sh
```

安装完成后，可以使用以下两种方式运行：

```bash
# 方式1：使用包装脚本（推荐，自动设置环境变量）
cmx "列出当前目录"

# 方式2：手动设置环境变量
LD_LIBRARY_PATH=~/.cargo/bin/lib:$LD_LIBRARY_PATH ~/.cargo/bin/cmx-bin "列出当前目录"
```

## 📦 安装内容

- **包装脚本**: `~/.cargo/bin/cmx`（推荐使用）
- **可执行文件**: `~/.cargo/bin/cmx-bin`
- **库文件**: `~/.cargo/bin/lib/`
- **配置目录**: `~/.cmx/`
- **模型目录**: `~/.cmx/models/`

## 🗑️ 卸载

```bash
./uninstall.sh
```

## 🔧 开发模式

如果只是想快速测试而不安装，可以使用：

```bash
./run.sh "查询内容"
```

这个脚本会自动设置 LD_LIBRARY_PATH，不需要 sudo 权限。

## 📝 注意事项

- 安装需要编译 C++ 代码，需要 CUDA 环境
- 使用 `cmx` 命令可以自动设置所有必要的环境变量
- 库文件已经打包到 `~/.cargo/bin/lib/`，无需手动设置 LD_LIBRARY_PATH

## 🎯 优势

使用包装脚本的优势：

1. **全局可用** - 在任何终端都能直接使用 `cmx` 命令
2. **自动环境配置** - 包装脚本自动设置所有必要的环境变量
3. **易于管理** - 可以通过安装/卸载脚本管理
4. **版本清晰** - 跟踪安装的版本
5. **无需 sudo** - 所有文件都在用户目录下
