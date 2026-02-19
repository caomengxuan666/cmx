# CMX 安装和配置指南

## 快速开始

### 方法 1: 使用快速测试脚本（推荐用于开发）

```bash
# 1. 编译项目
cargo build --release

# 2. 使用 run.sh 脚本运行（自动设置库路径）
./run.sh --help

# 3. 或者创建别名
echo "alias cmx='$(pwd)/run.sh'" >> ~/.bashrc
source ~/.bashrc
```

### 方法 2: 使用安装脚本（推荐用于生产）

```bash
# 运行安装脚本
./install.sh

# 重新加载 shell 配置
source ~/.bashrc  # 或 source ~/.zshrc

# 验证安装
cmx --version
```

### 方法 3: 手动设置环境变量

```bash
# 添加到 ~/.bashrc 或 ~/.zshrc
export CMX_LIB_DIR="$HOME/.local/lib/cmx"
export LD_LIBRARY_PATH="$CMX_LIB_DIR:$LD_LIBRARY_PATH"

# 重新加载
source ~/.bashrc
```

## 最佳实践

### 开发环境

**推荐使用 run.sh 脚本：**

```bash
# 优点：
# 1. 自动查找库文件
# 2. 无需手动设置环境变量
# 3. 方便测试不同版本

./run.sh "列出文件"
./run.sh --help
./run.sh serve --port 8080
```

### 生产环境

**推荐使用安装脚本：**

```bash
# 1. 安装到系统
./install.sh

# 2. 直接使用（无需路径）
cmx "列出文件"
cmx serve --port 8080

# 3. 设置为系统服务（可选）
sudo cp systemd/cmx.service /etc/systemd/system/
sudo systemctl enable cmx
sudo systemctl start cmx
```

### 环境变量说明

| 变量 | 用途 | 示例 |
|------|------|------|
| `LD_LIBRARY_PATH` | 动态库搜索路径 | `export LD_LIBRARY_PATH="$HOME/.local/lib/cmx:$LD_LIBRARY_PATH"` |
| `CMX_LIB_DIR` | CMX 库文件目录 | `export CMX_LIB_DIR="$HOME/.local/lib/cmx"` |
| `CMX_MODEL_PATH` | 模型文件路径 | `export CMX_MODEL_PATH="$HOME/.cmx/models/model.gguf"` |

## 常见问题

### 1. 找不到 libllama.so

**错误信息：**
```
error while loading shared libraries: libllama.so: cannot open shared object file
```

**解决方案：**
```bash
# 方法 1: 使用 run.sh
./run.sh "测试"

# 方法 2: 设置环境变量
export LD_LIBRARY_PATH="$(find target/release/build -name 'libllama.so' -exec dirname {} \; | head -1):$LD_LIBRARY_PATH"

# 方法 3: 运行安装脚本
./install.sh
```

### 2. 每次都要重新设置环境变量

**解决方案：**
```bash
# 添加到 shell 配置文件
echo 'export LD_LIBRARY_PATH="$HOME/.local/lib/cmx:$LD_LIBRARY_PATH"' >> ~/.bashrc
source ~/.bashrc
```

### 3. 想要在不同目录使用

**解决方案：**
```bash
# 方法 1: 使用绝对路径
/home/cmx/codespace/cmx/run.sh "测试"

# 方法 2: 添加到 PATH
export PATH="$HOME/.local/bin:$PATH"
cmx "测试"

# 方法 3: 创建符号链接
sudo ln -s /home/cmx/codespace/cmx/run.sh /usr/local/bin/cmx
```

## 目录结构

```
~/.cmx/                      # CMX 配置目录
├── config.toml              # 配置文件
├── prompt.txt               # 自定义提示词
├── models/                  # 模型文件
│   └── qwen-*.gguf
└── sessions/                # 会话数据
    └── *.json

~/.local/                    # 本地安装目录
├── bin/
│   └── cmx                  # 二进制文件
└── lib/
    └── cmx/
        └── libllama.so      # 动态库
```

## 卸载

```bash
# 删除二进制文件
rm -f ~/.local/bin/cmx

# 删除库文件
rm -rf ~/.local/lib/cmx

# 删除配置和数据
rm -rf ~/.cmx

# 从 shell 配置中移除环境变量
# 编辑 ~/.bashrc 或 ~/.zshrc，删除 CMX 相关的行
```

## 更新

```bash
# 拉取最新代码
git pull

# 重新编译
cargo build --release

# 重新安装
./install.sh
```
