# Talk Mode Output Format Guide

## Issues Fixed

### Before

Talk mode displayed raw JSON, which was unfriendly:

```
cmx> find the largest file
{"response":"Use find with du and sort","command":"find . -type f -exec du -h {} + | sort -rh | head -n 1","risk_level":"low"}
```

### Now

Talk mode displays formatted output:

```
cmx> find the largest file

📝 Find the largest file

💻 BASH Command:
```bash
find . -type f -exec du -h {} + | sort -rh | head -n 1
```

⚠️  Risk Level: 🟢 LOW

Execute this command? (y/n)
```

## Improvements

### 1. JSON Cleaning

- ✅ Automatically remove markdown markers (```json)
- ✅ Automatically clean extra spaces
- ✅ More robust error handling

### 2. Formatted Output

- ✅ Use separators to improve readability
- ✅ Risk levels use emojis
- ✅ Commands displayed in code blocks
- ✅ Automatically add blank lines

### 3. Execution Options

- ✅ Automatically ask whether to execute
- ✅ Support y/yes/1 for confirmation
- ✅ Display execution results

## Output Format Examples

### Simple Command

```
📝 List current directory

💻 BASH Command:
```bash
ls -la
```

⚠️  Risk Level: ✅ SAFE

Execute this command? (y/n)
```

### Complex Command

```
📝 Recursively find the largest file

💻 BASH Command:
```bash
find . -type f -exec du -h {} + | sort -rh | head -n 1
```

⚠️  Risk Level: 🟢 LOW

Execute this command? (y/n)
```

### High-Risk Command

```
📝 Delete all files in root directory

💻 BASH Command:
```bash
rm -rf /
```

⚠️  Risk Level: ⚠️ CRITICAL

Execute this command? (y/n)
```

## Risk Level Explanation

- ✅ SAFE - Completely safe
- 🟢 LOW - Low risk
- 🟡 MEDIUM - Medium risk
- 🔴 HIGH - High risk
- ⚠️ CRITICAL - Dangerous

## Usage Examples

```bash
cmx> list current directory
[formatted output + execution options]

cmx> find files larger than 10MB
[formatted output + execution options]

exit
```

## Notes

1. **response field is empty**: Still displays formatted output
2. **JSON format error**: Will try to beautify original JSON
3. **Execution confirmation**: Asks every time
4. **Chinese Input**: Perfect support, backspace works properly