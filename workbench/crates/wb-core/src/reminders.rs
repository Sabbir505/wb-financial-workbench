//! F9: persistent review reminders from the I1 webhook.
//!
//! The webhook listener already suppresses duplicates in memory. That is not a
//! reminder: a toast disappears after six seconds and a restart loses it. This
//! store writes one record per task to `{data}/reminders.json`, keeps it across
//! restarts, and is acknowledged when the reviewer opens the task.
//!
//! The payload is advisory. It never approves, rejects or edits a brief; it only
//! tells the reviewer that a new brief is waiting.

use crate::webhook::WebhookEvent;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Reminder {
    pub task_id: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub object_id: String,
    #[serde(default)]
    pub period: String,
    #[serde(default)]
    pub vault_path: String,
    #[serde(default)]
    pub received_at: String,
    #[serde(default)]
    pub acknowledged: bool,
}

pub struct ReminderStore {
    path: PathBuf,
}

impl ReminderStore {
    pub fn at(path: impl Into<PathBuf>) -> ReminderStore {
        ReminderStore { path: path.into() }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    fn read(&self) -> Vec<Reminder> {
        let Ok(text) = std::fs::read_to_string(&self.path) else {
            return Vec::new();
        };
        serde_json::from_str(&text).unwrap_or_default()
    }

    fn write(&self, items: &[Reminder]) -> std::io::Result<()> {
        if let Some(parent) = self.path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let text = serde_json::to_string_pretty(items)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
        std::fs::write(&self.path, text)
    }

    pub fn list(&self) -> Vec<Reminder> {
        self.read()
    }

    pub fn pending(&self) -> Vec<Reminder> {
        self.read()
            .into_iter()
            .filter(|r| !r.acknowledged)
            .collect()
    }

    /// Record one webhook event. Returns `false` when the task already has a
    /// reminder, which keeps the webhook's one-reminder-per-task contract even
    /// across restarts.
    pub fn record(&self, ev: &WebhookEvent, received_at: &str) -> std::io::Result<bool> {
        let mut items = self.read();
        if items.iter().any(|r| r.task_id == ev.task_id) {
            return Ok(false);
        }
        items.push(Reminder {
            task_id: ev.task_id.clone(),
            title: ev.title.clone(),
            object_id: ev.object_id.clone(),
            period: ev.period.clone(),
            vault_path: ev.vault_path.clone(),
            received_at: received_at.to_string(),
            acknowledged: false,
        });
        self.write(&items)?;
        Ok(true)
    }

    /// Mark a task's reminder as seen. Returns `false` when no record exists.
    pub fn acknowledge(&self, task_id: &str) -> std::io::Result<bool> {
        let mut items = self.read();
        let mut changed = false;
        for r in items.iter_mut().filter(|r| r.task_id == task_id) {
            if !r.acknowledged {
                r.acknowledged = true;
                changed = true;
            }
        }
        if changed {
            self.write(&items)?;
        }
        Ok(changed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_store() -> ReminderStore {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        ReminderStore::at(std::env::temp_dir().join(format!("wb-reminders-{nanos}.json")))
    }

    fn event(task_id: &str, title: &str) -> WebhookEvent {
        WebhookEvent {
            kind: "brief_ready".into(),
            task_id: task_id.into(),
            object_id: "S300806".into(),
            period: "2026Q3".into(),
            title: title.into(),
            vault_path: format!("research/2026-10/{task_id}.md"),
            emitted_at: "2026-12-03T10:00:00".into(),
        }
    }

    #[test]
    fn records_one_reminder_per_task_across_restarts() {
        let store = temp_store();
        assert!(store.record(&event("RT-1", "Sidike Q3"), "2026-12-03T10:01:00").unwrap());
        assert!(!store.record(&event("RT-1", "Sidike Q3 again"), "2026-12-03T10:02:00").unwrap());

        let reopened = ReminderStore::at(store.path());
        let pending = reopened.pending();
        assert_eq!(pending.len(), 1);
        assert_eq!(pending[0].task_id, "RT-1");
        assert_eq!(pending[0].title, "Sidike Q3");
    }

    #[test]
    fn acknowledging_removes_it_from_pending_but_keeps_the_record() {
        let store = temp_store();
        store.record(&event("RT-1", "Sidike Q3"), "2026-12-03T10:01:00").unwrap();
        store.record(&event("RT-2", "Yongguan Q3"), "2026-12-03T10:02:00").unwrap();

        assert!(store.acknowledge("RT-1").unwrap());
        assert!(!store.acknowledge("RT-1").unwrap(), "already acknowledged");
        assert!(!store.acknowledge("RT-missing").unwrap(), "no record");

        let pending = store.pending();
        assert_eq!(pending.len(), 1);
        assert_eq!(pending[0].task_id, "RT-2");
        assert_eq!(store.list().len(), 2);
    }

    #[test]
    fn an_acknowledged_task_is_not_resurrected_by_a_replay() {
        let store = temp_store();
        store.record(&event("RT-1", "Sidike Q3"), "2026-12-03T10:01:00").unwrap();
        store.acknowledge("RT-1").unwrap();
        assert!(!store.record(&event("RT-1", "Sidike Q3"), "2026-12-03T10:05:00").unwrap());
        assert!(store.pending().is_empty());
    }
}
