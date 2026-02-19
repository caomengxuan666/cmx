# GPU 加速配置指南

## 当前状态

你的系统检测到：
- GPU: NVIDIA GeForce GTX 1060 6GB
- NVIDIA 驱动: 已安装 (535.288.01, CUDA 12.2)
- CUDA Toolkit: 未检测到

## 启用 GPU 加速的方法

### 方法 1: 安装 CUDA Toolkit（推荐）

```bash
# Ubuntu/Debian
wget https://developer.download.nvidia.com/compute/cuda/repos/ubuntu2204/x86_64/cuda-ubuntu2204.pin
sudo mv cuda-ubuntu2204.pin /etc/apt/preferences.d/cuda-repository-pin-600
wget https://developer.download.nvidia.com/compute/cuda/12.2.2/local_installers/cuda-repo-ubuntu2204-12-2-local_12.2.2-535.104.05-1_amd64.deb
sudo dpkg -i cuda-repo-ubuntu2204-12-2-local_12.2.2-535.104.05-1_amd64.deb
sudo cp /var/cuda-repo-ubuntu2204-12-2-local/cuda-*-keyring.gpg /usr/share/keyrings/
sudo apt-get update
sudo apt-get -y install cuda-toolkit-12-2

# 设置环境变量
echo 'export PATH=/usr/local/cuda-12.2/bin:$PATH' >> ~/.bashrc
echo 'export LD_LIBRARY_PATH=/usr/local/cuda-12.2/lib64:$LD_LIBRARY_PATH' >> ~/.bashrc
source ~/.bashrc
```

安装后重新编译：
```bash
cargo clean
cargo build --release
```

### 方法 2: 使用预编译的 CUDA 库

如果你不想安装完整的 CUDA Toolkit，可以：

1. 从 llama.cpp GitHub Releases 下载预编译的 CUDA 版本
2. 替换 `target/release/build/` 中的 llama 库
3. 重新编译

### 方法 3: 继续使用 CPU（当前模式）

CPU 模式已经可以正常工作，只是速度会慢一些（约 3-5 倍）。

## 验证 GPU 是否启用

运行以下命令查看输出：

```bash
timeout 5 ./run.sh "测试" 2>&1 | head -20
```

如果看到类似以下输出，说明 GPU 已启用：
```
load_tensors: layer   0 assigned to device CUDA, is_swa = 0
load_tensors: layer   1 assigned to device CUDA, is_swa = 0
...
```

如果所有层都显示 `assigned to device CPU`，说明 GPU 未启用。

## 性能对比

- CPU 模式: 约 5-10 tokens/秒
- GPU 模式: 约 30-50 tokens/秒（GTX 1060）
- 高端 GPU (RTX 4090): 约 200+ tokens/秒

## 故障排除

### 问题: 编译时提示找不到 CUDA

**解决方案**: 确保 CUDA Toolkit 已安装并设置好环境变量

### 问题: 运行时提示 "CUDA out of memory"

**解决方案**: 减少模型层 offload 数量
在 `crates/core/src/gpu.rs` 中修改 `max_layers` 值

### 问题: GPU 检测到但未使用

**解决方案**: 检查 llama.cpp 编译时是否启用了 CUDA
查看 CMake 输出中是否有 `LLAMA_CUBLAS ON`