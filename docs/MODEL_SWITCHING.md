# Model Switching Guide

## Available Models

### Qwen2.5 Coder Series

- ❌ 0.5B - Poor reasoning, often gives wrong answers
- ✅ 1.5B - Good reasoning, accurate commands, fast load (~0.6s), recommended for daily use
- ✅ 3B - Strong reasoning, very accurate commands, slower load (~1s+), recommended for complex tasks

## How to Switch Models

### Method 1: Modify Configuration File (Recommended)

```bash
# Edit configuration file
nano ~/.cmx/config.toml

# Modify the model line
model = "path/to/your/model.gguf"
```

### Method 2: Use Commands

```bash
# View available models
cmx models list

# Set model
cmx models set qwen2.5-coder-1.5b-instruct-q4_k_m.gguf
```

## Performance Comparison

| Model | Size | Load Time | Reasoning Quality | Recommended Scenarios |
|-------|------|-----------|-------------------|----------------------|
| 0.5B | 469MB | ~0.4s | ⭐⭐ | Testing |
| 1.5B | 1.1GB | ~0.6s | ⭐⭐⭐⭐ | Daily use |
| 3B | 2.0GB | ~1s+ | ⭐⭐⭐⭐⭐ | Complex tasks |

## Test Results

### 0.5B Model

Query: "recursively find the largest file"
Output: `ls -a` ❌ Completely wrong

### 1.5B Model

Query: "recursively find the largest file"
Output: `find . -type f -exec du -h {} + | sort -rh | head -n 1` ✅ Correct

## Recommended Configuration

### Daily Use

```toml
model_name = "qwen2.5-coder-1.5b-instruct-q4_k_m.gguf"
```

### Complex Tasks

```toml
model_name = "qwen2.5-coder-3b-instruct-q4_k_m.gguf"
```

## Notes

1. **GPU Memory**: 3B models need more GPU memory
2. **Load Time**: Larger models take longer to load
3. **Inference Speed**: 1.5B and 3B have similar speed on GPU
4. **Accuracy**: 1.5B is already accurate enough, 3B provides limited improvement

## Current Configuration

```bash
# View current model
cmx models list

# Current: qwen2.5-coder-1.5b-instruct-q4_k_m.gguf
```