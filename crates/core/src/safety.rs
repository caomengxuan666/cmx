use regex::Regex;

pub struct SafetyChecker {
    dangerous_patterns: Vec<Regex>,
}

impl SafetyChecker {
    pub fn new() -> Self {
        // Dangerous command patterns
        let patterns = vec![
            // Delete root or system directory
            r"(?i)rm\s+-rf\s+/",
            r"(?i)rm\s+-rf\s+/[a-z]+",
            r"(?i)del\s+\/[a-z]+",
            // Format disk
            r"(?i)mkfs\.",
            r"(?i)format\s+[a-z]:",
            // Destructive system commands
            r"(?i)dd\s+if=/dev/zero\s+of=/dev/sd[a-z]",
            r"(?i)dd\s+if=/dev/urandom\s+of=/dev/sd[a-z]",
            // Modify critical system files
            r"(?i)echo\s+.*\s*>\s*/etc/passwd",
            r"(?i)echo\s+.*\s*>\s*/etc/shadow",
            // Kill all processes
            r"(?i)kill\s+-9\s+-1",
            r"(?i)pkill\s+-9\s+.*",
            // Shutdown/reboot
            r"(?i)shutdown\s+.*",
            r"(?i)reboot\s+.*",
            r"(?i)poweroff\s+.*",
            // Wipe data
            r"(?i)shred\s+.*",
            r"(?i)wipefs\s+.*",
        ];

        let dangerous_patterns = patterns.iter().filter_map(|p| Regex::new(p).ok()).collect();

        SafetyChecker { dangerous_patterns }
    }

    pub fn check_command(&self, command: &str) -> SafetyResult {
        // Check if matches any dangerous pattern
        for pattern in &self.dangerous_patterns {
            if pattern.is_match(command) {
                return SafetyResult {
                    is_dangerous: true,
                    risk_level: RiskLevel::Critical,
                    reason: "Command matches dangerous pattern".to_string(),
                };
            }
        }

        // Check if contains sudo and command is destructive
        if command.contains("sudo") {
            let destructive_commands = vec!["rm", "dd", "mkfs", "format", "shutdown", "reboot"];
            for cmd in destructive_commands {
                if command.contains(cmd) {
                    return SafetyResult {
                        is_dangerous: true,
                        risk_level: RiskLevel::High,
                        reason: format!("Sudo command with potential destructive action: {}", cmd),
                    };
                }
            }
        }

        // Safe by default
        SafetyResult {
            is_dangerous: false,
            risk_level: RiskLevel::Safe,
            reason: String::new(),
        }
    }
}

impl Default for SafetyChecker {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct SafetyResult {
    pub is_dangerous: bool,
    pub risk_level: RiskLevel,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum RiskLevel {
    Safe,
    Low,
    Medium,
    High,
    Critical,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dangerous_commands() {
        let checker = SafetyChecker::new();

        // Dangerous command
        assert!(checker.check_command("rm -rf /").is_dangerous);
        assert!(checker.check_command("rm -rf /home").is_dangerous);
        assert!(
            checker
                .check_command("dd if=/dev/zero of=/dev/sda")
                .is_dangerous
        );
        assert!(checker.check_command("sudo rm -rf /var/log").is_dangerous);

        // Safe command
        assert!(!checker.check_command("ls -la").is_dangerous);
        assert!(!checker.check_command("grep pattern file.txt").is_dangerous);
        assert!(!checker.check_command("cat README.md").is_dangerous);
    }
}
