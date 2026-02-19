use dirs::home_dir;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionMessage {
    pub role: String, // "user" or "assistant"
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Session {
    pub name: String,
    pub messages: Vec<SessionMessage>,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

pub struct SessionManager {
    sessions_dir: PathBuf,
}

impl SessionManager {
    pub fn new() -> anyhow::Result<Self> {
        let home = home_dir().ok_or_else(|| anyhow::anyhow!("Failed to get home directory"))?;
        let sessions_dir = home.join(".cmx").join("sessions");

        // Create directory
        fs::create_dir_all(&sessions_dir)?;

        Ok(SessionManager { sessions_dir })
    }

    pub fn load_session(&self, name: &str) -> anyhow::Result<Option<Session>> {
        let session_file = self.sessions_dir.join(format!("{}.json", name));

        if !session_file.exists() {
            return Ok(None);
        }

        let content = fs::read_to_string(&session_file)?;
        let session: Session = serde_json::from_str(&content)?;

        Ok(Some(session))
    }

    pub fn save_session(&self, session: &Session) -> anyhow::Result<()> {
        let session_file = self.sessions_dir.join(format!("{}.json", session.name));

        let content = serde_json::to_string_pretty(session)?;
        fs::write(&session_file, content)?;

        Ok(())
    }

    pub fn list_sessions(&self) -> anyhow::Result<Vec<String>> {
        let mut sessions = Vec::new();

        for entry in fs::read_dir(&self.sessions_dir)? {
            let entry = entry?;
            let path = entry.path();

            if path.extension().map_or(false, |ext| ext == "json") {
                if let Some(name) = path.file_stem().and_then(|s| s.to_str()) {
                    sessions.push(name.to_string());
                }
            }
        }

        sessions.sort();
        Ok(sessions)
    }

    pub fn delete_session(&self, name: &str) -> anyhow::Result<()> {
        let session_file = self.sessions_dir.join(format!("{}.json", name));

        if session_file.exists() {
            fs::remove_file(session_file)?;
        }

        Ok(())
    }

    pub fn create_session(name: &str) -> Session {
        let now = chrono::Utc::now();

        Session {
            name: name.to_string(),
            messages: Vec::new(),
            created_at: now,
            updated_at: now,
        }
    }
}

impl Default for SessionManager {
    fn default() -> Self {
        Self::new().expect("Failed to create session manager")
    }
}

impl Session {
    pub fn add_message(&mut self, role: &str, content: &str) {
        self.messages.push(SessionMessage {
            role: role.to_string(),
            content: content.to_string(),
        });
        self.updated_at = chrono::Utc::now();
    }

    pub fn get_history(&self) -> String {
        self.messages
            .iter()
            .map(|msg| format!("[{}]: {}", msg.role, msg.content))
            .collect::<Vec<_>>()
            .join("\n")
    }
}
