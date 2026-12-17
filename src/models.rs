use serde::{Deserialize, Serialize};
use sqlx::FromRow;

pub const TITLE_MAX_CHARS: usize = 160;
pub const CONTENT_MAX_CHARS: usize = 50_000;

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct Note {
    pub id: String,
    pub title: String,
    pub content: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateNote {
    pub title: String,
    #[serde(default)]
    pub content: String,
}

#[derive(Debug, Deserialize)]
pub struct UpdateNote {
    pub title: String,
    #[serde(default)]
    pub content: String,
}

#[derive(Debug, Deserialize)]
pub struct ListNotesQuery {
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

pub fn validate_note(title: &str, content: &str) -> Result<(), String> {
    let normalized_title = title.trim();
    if normalized_title.is_empty() {
        return Err("title must not be empty".to_owned());
    }
    if normalized_title.chars().count() > TITLE_MAX_CHARS {
        return Err(format!(
            "title must not exceed {TITLE_MAX_CHARS} characters"
        ));
    }
    if content.chars().count() > CONTENT_MAX_CHARS {
        return Err(format!(
            "content must not exceed {CONTENT_MAX_CHARS} characters"
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_blank_titles() {
        assert!(validate_note("  \n", "body").is_err());
    }

    #[test]
    fn accepts_valid_note() {
        assert!(validate_note("A205F Node", "Persistent note").is_ok());
    }

    #[test]
    fn enforces_title_limit_by_characters() {
        let title = "é".repeat(TITLE_MAX_CHARS + 1);
        assert!(validate_note(&title, "").is_err());
    }
}
