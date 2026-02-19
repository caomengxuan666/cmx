# 模型切换指南

## 可用模型

### Qwen2.5 Coder 系列
- **0.5B** (469MB) - `qwen2.5-coder-0.5b-instruct-q4_k_m.gguf`
  - ❌ 推理能力差，经常给出错误答案
  - ✅ 加载快（~0.4秒）
  - ⚠️  只适合测试

- **1.5B** (1.1GB) - `qwen2.5-coder-1.5b-instruct-q4_k_m.gguf`
  - ✅ 推理能力良好
  - ✅ 命令准确
  - ✅ 加载较快（~0.6秒）
  - 🎯 **推荐日常使用**

- **3B** (2.0GB) - `qwen2.5-coder-3b-instruct-q4_k_m.gguf`
  - ✅ 推理能力强
  - ✅ 命令非常准确
  - ⚠️  加载较慢（~1秒+）
  - 🎯 **推荐复杂任务**

## 如何切换模型

### 方法 1: 修改配置文件（推荐）
```bash
# 编辑配置文件
nano ~/.cmx/config.toml

# 修改 model 行
model = "qwen2.5-coder-1.5b-instruct-q4_k_m.gguf"
```

### 方法 2: 使用命令
```bash
# 查看可用模型
./run.sh model list

# 设置模型
./run.sh model set qwen2.5-coder-1.5b-instruct-q4_k_m.gguf
```

## 性能对比

| 模型 | 大小 | 加载时间 | 推理质量 | 推荐场景 |
|------|------|----------|----------|----------|
| 0.5B | 469MB | ~0.4s | ⭐⭐ | 测试 |
| 1.5B | 1.1GB | ~0.6s | ⭐⭐⭐⭐ | 日常使用 |
| 3B | 2.0GB | ~1s+ | ⭐⭐⭐⭐⭐ | 复杂任务 |

## 测试结果

### 0.5B 模型
```
查询: "递归查询最大的文件"
输出: ls -a  ❌ 完全错误
```

### 1.5B 模型
```
查询: "递归查询最大的文件"
输出: find . -type f -exec du -h {} + | sort -rh | head -n 1  ✅ 正确
```

## 推荐配置

### 日常使用
```toml
model_name = "qwen2.5-coder-1.5b-instruct-q4_k_m.gguf"
```

### 复杂任务
```toml
model_name = "qwen2.5-coder-3b-instruct-q4_k_m.gguf"
```

## 注意事项

1. **GPU 内存**: 3B 模型需要更多 GPU 内存
2. **加载时间**: 更大的模型加载时间更长
3. **推理速度**: 1.5B 和 3B 在 GPU 上速度差异不大
4. **准确性**: 1.5B 已经足够准确，3B 提升有限

## 当前配置

```bash
# 查看当前模型
cat ~/.cmx/config.toml | grep model

# 当前: qwen2.5-coder-1.5b-instruct-q4_k_m.gguf
```
