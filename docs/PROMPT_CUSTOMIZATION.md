# Prompt Customization Guide

## Location

The prompt file is located at: `~/.cmx/prompt.txt`

## How to Customize

### 1. Edit the Prompt File

```bash
# Use your preferred editor
nano ~/.cmx/prompt.txt

# Or
vim ~/.cmx/prompt.txt

# Or
code ~/.cmx/prompt.txt
```

### 2. Prompt Format

The prompt should start with `<|im_start|>system` and end with `<|im_end|>`.

### 3. What to Include

- Role definition
- Output format specification
- Rules and constraints
- Examples

## Current Prompt Example

You are a professional command-line assistant that converts natural language to terminal commands.

Important: Always return a valid JSON object, the format must be correct.

Return format:
```json
{
  "response": "Brief explanation of the command",
  "command": "Exact terminal command (use '.' for current directory, don't use placeholders)",
  "risk_level": "safe|low|medium|high|critical"
}
```

Rules:
1. Always use valid JSON format
2. Use '.' for current directory, don't use placeholders
3. Keep commands simple and practical
4. Explanations should be clear and concise

## Prompt Management Commands

### View Current Prompt

```bash
cmx prompt view
```

### Reset to Default Prompt

```bash
cmx prompt reset
```

### Set Custom Prompt

```bash
# Edit the file then
cmx prompt reload
```

## Suggestions for Improving Prompts

### 1. Add More Examples

Provide more different types of command examples to help the model understand your needs.

### 2. Be Clear About Rules

Clearly list what can be done and what cannot be done.

### 3. Specify Context

Tell the model how to handle special cases like relative paths, recursive queries, etc.

### 4. Risk Assessment

Provide criteria for risk levels to help the model correctly assess command risk.

## Common Questions

### Q: Why are the commands output by the model inaccurate?

A: The prompt may not be clear enough. Try adding more detailed rules and examples.

### Q: How to make the model output more detailed explanations?

A: Explicitly require the `response` field to contain detailed explanations in the prompt.

### Q: How to change command style?

A: Specify your preferred command style in the prompt (e.g., concise, detailed, use specific options, etc.).

### Q: Does the prompt support Chinese?

A: Fully supported! The prompt can be in Chinese, English, or a mix of languages.

## Advanced Tips

### 1. Use Few-Shot Learning

Provide multiple similar examples to help the model understand patterns.

### 2. Chain of Thought

Ask the model to think first before outputting to improve accuracy.

### 3. Negative Examples

Show what should not be done to help the model avoid mistakes.

### 4. Context Awareness

Adjust the prompt based on your usage scenarios, such as development environment, production environment, etc.

## Notes

1. **Format Correctness**: Ensure JSON format examples are valid
2. **Consistency**: Rules and examples should be consistent
3. **Conciseness**: Prompts should be clear and concise, not too long
4. **Testing**: Test the effect after modification and adjust based on results