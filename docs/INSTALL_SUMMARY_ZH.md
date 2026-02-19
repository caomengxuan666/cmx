# CMX 安装文件说明

## 文件列表

### 脚本文件

1. **install.sh** - 安装脚本
   - 编译项目
   - 安装二进制文件到 `~/.local/bin/cmx`
   - 安装库文件到 `~/.local/lib/cmx/`
   - 自动配置环境变量
   - 使用方法：`./install.sh`

2. **run.sh** - 快速测试脚本（推荐用于开发）
   - 自动查找库文件
   - 自动设置 LD_LIBRARY_PATH
   - 无需手动配置环境变量
   - 使用方法：`./run.sh [命令]`
   - 示例：`./run.sh "列出文件"`

3. **run_cmx.sh** - 旧的测试脚本
   - 保留用于兼容性
   - 推荐使用 `run.sh` 替代

4. **cmx.env.sh** - 环境变量配置文件
   - 包含环境变量设置示例
   - 可以 source 到 shell 配置中
   - 使用方法：`source cmx.env.sh`

### 文档文件

1. **SETUP.md** - 详细安装和配置指南
   - 三种安装方法
   - 最佳实践
   - 常见问题解答
   - 卸载和更新说明

2. **README_ZH.md** - 中文项目文档
   - 项目概述
   - 功能说明
   - 使用示例
   - 快速开始指南

3. **INSTALL_SUMMARY.md** - 本文件
   - 安装文件说明
   - 快速参考

## 快速参考

### 开发环境（推荐）

```bash
# 编译
cargo build --release

# 使用快速测试脚本
./run.sh --help
./run.sh "列出文件"

# 创建别名（可选）
echo "alias cmx='$(pwd)/run.sh'" >> ~/.bashrc
source ~/.bashrc
```

### 生产环境（推荐）

```bash
# 运行安装脚本
./install.sh

# 重新加载配置
source ~/.bashrc

# 直接使用
cmx --version
cmx "列出文件"
```

### 手动设置环境变量

```bash
# 查找库文件
LIB_DIR=$(find target/release/build -name "libllama.so" -exec dirname {} \; | head -1)

# 设置环境变量
export LD_LIBRARY_PATH="$LIB_DIR:$LD_LIBRARY_PATH"

# 运行
./target/release/cmx --help
```

## 文件位置

安装后的文件位置：

```
~/.local/bin/cmx              # 二进制文件
~/.local/lib/cmx/libllama.so  # 库文件
~/.cmx/                       # 配置和数据目录
```

## 故障排除

### 问题：找不到 libllama.so

**解决方案：**
```bash
# 使用 run.sh（自动解决）
./run.sh "测试"

# 或运行安装脚本
./install.sh
```

### 问题：每次都要重新编译

**解决方案：**
```bash
# 运行安装脚本安装到系统
./install.sh
```

### 问题：想在任意目录使用

**解决方案：**
```bash
# 方法 1: 添加到 PATH
export PATH="$HOME/.local/bin:$PATH"

# 方法 2: 创建符号链接
sudo ln -s ~/.local/bin/cmx /usr/local/bin/cmx

# 方法 3: 使用别名
alias cmx='~/.local/bin/cmx'
```

## 验证安装

```bash
# 检查版本
cmx --version

# 查看帮助
cmx --help

# 测试命令
cmx "列出当前目录"
```

## 卸载

```bash
# 删除二进制
rm -f ~/.local/bin/cmx

# 删除库文件
rm -rf ~/.local/lib/cmx

# 删除配置
rm -rf ~/.cmx

# 从 shell 配置中移除环境变量
# 编辑 ~/.bashrc 或 ~/.zshrc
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
