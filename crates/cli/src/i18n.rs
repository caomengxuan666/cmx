use std::collections::HashMap;

/// Internationalization support for CMX
pub struct I18n {
    lang: String,
    translations: HashMap<String, HashMap<String, String>>,
}

impl I18n {
    pub fn new(lang: String) -> Self {
        let mut i18n = I18n {
            lang,
            translations: HashMap::new(),
        };

        i18n.load_translations();
        i18n
    }

    fn load_translations(&mut self) {
        // Chinese translations
        let mut zh = HashMap::new();
        zh.insert("gpu_hardware".to_string(), "GPU硬件".to_string());
        zh.insert("gpu_mode".to_string(), "当前模式".to_string());
        zh.insert("model_loading".to_string(), "模型加载".to_string());
        zh.insert("model_loaded".to_string(), "模型已加载".to_string());
        zh.insert("command_suggestions".to_string(), "命令建议".to_string());
        zh.insert("generating_suggestions".to_string(), "生成 {} 个命令建议...".to_string());
        zh.insert("suggestion_collected".to_string(), "生成建议 {}/{} (已收集: {})...".to_string());
        zh.insert("suggestions_failed".to_string(), "⚠️  无法生成任何建议".to_string());
        zh.insert("insufficient_suggestions".to_string(), "⚠️  只生成了 {} 个不同的命令建议（要求 {} 个）".to_string());
        zh.insert("select_command".to_string(), "请选择一个命令".to_string());
        zh.insert("selected".to_string(), "✅ 你选择了:".to_string());
        zh.insert("confirm_execution".to_string(), "是否执行此命令? (y/n)".to_string());
        zh.insert("executing".to_string(), "执行命令...".to_string());
        zh.insert("execution_complete".to_string(), "✅ 执行完成".to_string());
        zh.insert("execution_failed".to_string(), "❌ 执行失败: {}".to_string());
        zh.insert("skipped".to_string(), "已跳过".to_string());
        zh.insert("selection_failed".to_string(), "❌ 选择失败".to_string());
        zh.insert("talk_mode_prompt".to_string(), "cmx> ".to_string());
        zh.insert("talk_mode_title".to_string(), "进入对话模式。输入 'exit' 或 'quit' 退出。".to_string());
        zh.insert("talk_mode_hint1".to_string(), "提示: 支持中文输入，使用上下键查看历史记录".to_string());
        zh.insert("talk_mode_hint2".to_string(), "提示: 修改提示词后输入 '.reload' 重新加载提示词".to_string());
        zh.insert("talk_mode_stream_hint".to_string(), "提示: 流式输出已启用".to_string());
        zh.insert("talk_mode_exit".to_string(), "退出对话模式".to_string());
        zh.insert("error_no_query".to_string(), "No query provided. Use --help for usage information.".to_string());
        zh.insert("error_generation_failed".to_string(), "❌ 生成失败，请重试".to_string());
        zh.insert("error_parse_failed".to_string(), "❌ 无法解析结果，原始输出:".to_string());
        zh.insert("command_risk".to_string(), "⚠️  风险等级".to_string());
        zh.insert("command_safe".to_string(), "✅ SAFE".to_string());
        zh.insert("command_risky".to_string(), "🟠 HIGH".to_string());
        zh.insert("command_very_risky".to_string(), "🔴 VERY HIGH".to_string());

        self.translations.insert("zh".to_string(), zh);

        // English translations
        let mut en = HashMap::new();
        en.insert("gpu_hardware".to_string(), "GPU Hardware".to_string());
        en.insert("gpu_mode".to_string(), "Current Mode".to_string());
        en.insert("model_loading".to_string(), "Model Loading".to_string());
        en.insert("model_loaded".to_string(), "Model Loaded".to_string());
        en.insert("command_suggestions".to_string(), "Command Suggestions".to_string());
        en.insert("generating_suggestions".to_string(), "Generating {} command suggestions...".to_string());
        en.insert("suggestion_collected".to_string(), "Generated suggestion {}/{} (collected: {})...".to_string());
        en.insert("suggestions_failed".to_string(), "⚠️  Unable to generate any suggestions".to_string());
        en.insert("insufficient_suggestions".to_string(), "⚠️  Only generated {} distinct suggestions (required {})".to_string());
        en.insert("select_command".to_string(), "Select a command".to_string());
        en.insert("selected".to_string(), "✅ You selected:".to_string());
        en.insert("confirm_execution".to_string(), "Execute this command? (y/n)".to_string());
        en.insert("executing".to_string(), "Executing...".to_string());
        en.insert("execution_complete".to_string(), "✅ Execution complete".to_string());
        en.insert("execution_failed".to_string(), "❌ Execution failed: {}".to_string());
        en.insert("skipped".to_string(), "Skipped".to_string());
        en.insert("selection_failed".to_string(), "❌ Selection failed".to_string());
        en.insert("talk_mode_prompt".to_string(), "cmx> ".to_string());
        en.insert("talk_mode_title".to_string(), "Enter talk mode. Type 'exit' or 'quit' to exit.".to_string());
        en.insert("talk_mode_hint1".to_string(), "Hint: Chinese input supported, use up/down arrows for history".to_string());
        en.insert("talk_mode_hint2".to_string(), "Hint: Reload prompt after editing by typing '.reload'".to_string());
        en.insert("talk_mode_stream_hint".to_string(), "Hint: Stream output enabled".to_string());
        en.insert("talk_mode_exit".to_string(), "Exiting talk mode".to_string());
        en.insert("error_no_query".to_string(), "No query provided. Use --help for usage information.".to_string());
        en.insert("error_generation_failed".to_string(), "❌ Generation failed, please try again".to_string());
        en.insert("error_parse_failed".to_string(), "❌ Unable to parse result, original output:".to_string());
        en.insert("command_risk".to_string(), "⚠️  Risk Level".to_string());
        en.insert("command_safe".to_string(), "✅ SAFE".to_string());
        en.insert("command_risky".to_string(), "🟠 HIGH".to_string());
        en.insert("command_very_risky".to_string(), "🔴 VERY HIGH".to_string());

        self.translations.insert("en".to_string(), en);
    }

    pub fn t(&self, key: &str) -> String {
        let lang = if self.lang == "zh" { "zh" } else { "en" };
        
        if let Some(translations) = self.translations.get(lang) {
            if let Some(text) = translations.get(key) {
                return text.clone();
            }
        }
        
        // Fallback to key if translation not found
        key.to_string()
    }

    pub fn t_format(&self, key: &str, args: &[&str]) -> String {
        let text = self.t(key);
        let mut result = text;
        
        for (i, arg) in args.iter().enumerate() {
            result = result.replace(&format!("{{{}}}", i), arg);
        }
        
        result
    }
}

// Global i18n instance
lazy_static::lazy_static! {
    static ref I18N_INSTANCE: std::sync::Mutex<Option<I18n>> = std::sync::Mutex::new(None);
}

pub fn init_i18n(lang: String) {
    *I18N_INSTANCE.lock().unwrap() = Some(I18n::new(lang));
}

pub fn t(key: &str) -> String {
    I18N_INSTANCE.lock().unwrap()
        .as_ref()
        .map(|i18n| i18n.t(key))
        .unwrap_or_else(|| key.to_string())
}

pub fn t_format(key: &str, args: &[&str]) -> String {
    I18N_INSTANCE.lock().unwrap()
        .as_ref()
        .map(|i18n| i18n.t_format(key, args))
        .unwrap_or_else(|| key.to_string())
}