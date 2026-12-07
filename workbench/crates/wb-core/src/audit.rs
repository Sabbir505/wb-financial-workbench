//! F7: local-first review audit trail. Every review action is appended to a JSONL
//! log next to the app data (survives research-service outages) and can be exported
//! as a pretty JSON array. The log is hash-chained: each record stores the SHA-256
//! of the previous record's hash followed by its own canonical JSON, so an edit or
//! deletion after the fact is detectable with `AuditLog::verify_chain`.

use crate::model::{ReviewReceipt, ReviewRequest, Verdict};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::io::Write;
use std::path::{Path, PathBuf};
use thiserror::Error;

/// The predecessor of the first record. Sixty-four zero characters make the
/// genesis value the same width as a SHA-256 hex digest.
pub const GENESIS_HASH: &str = "0000000000000000000000000000000000000000000000000000000000000000";

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AuditRecord {
    /// Wall-clock time of the WB-side action (ISO, local time).
    pub ts: String,
    pub task_id: String,
    pub object_name: String,
    pub period: String,
    /// 通过 / 驳回 / 修改后通过
    pub verdict: String,
    pub reviewer: String,
    pub comment: String,
    /// True when the reviewer submitted revised sections.
    pub revised: bool,
    /// Receipt returned by the research service (I3), kept verbatim.
    pub receipt: serde_json::Value,
    pub review_id: String,
    pub status_after: String,
    pub trace_id: String,
    /// Guardrail violation tokens (e.g. ["1652"]) observed at review time.
    /// Empty for records written before this field existed.
    #[serde(default)]
    pub guardrail_tokens: Vec<String>,
    /// The INFERENCE draft the reviewer saw (v1), for error-taxonomy analytics.
    #[serde(default)]
    pub original_inference: Option<String>,
    /// The revised INFERENCE the reviewer submitted (修改后通过 only).
    #[serde(default)]
    pub revised_inference: Option<String>,
    /// One-based position in the chain. Zero for records written before chaining.
    #[serde(default)]
    pub seq: u64,
    /// SHA-256 hex of the preceding record; GENESIS_HASH for the first one.
    #[serde(default)]
    pub prev_hash: String,
    /// SHA-256 hex of prev_hash + "\n" + this record's canonical JSON without `hash`.
    #[serde(default)]
    pub hash: String,
}

/// Compact JSON with object keys sorted at every level. serde_json's map type is
/// BTreeMap in some crate graphs and IndexMap when `preserve_order` is enabled by
/// another dependency, so `Value::to_string()` alone is not canonical. Sorting
/// explicitly keeps a record's hash identical in wb-core, wb-app and the examples.
fn canonical_json(value: &serde_json::Value) -> String {
    match value {
        serde_json::Value::Object(map) => {
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort();
            let mut out = String::from("{");
            for (i, key) in keys.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                out.push_str(&serde_json::to_string(key).expect("key serializes"));
                out.push(':');
                out.push_str(&canonical_json(&map[*key]));
            }
            out.push('}');
            out
        }
        serde_json::Value::Array(items) => {
            let parts: Vec<String> = items.iter().map(canonical_json).collect();
            format!("[{}]", parts.join(","))
        }
        other => serde_json::to_string(other).expect("value serializes"),
    }
}

impl AuditRecord {
    /// Canonical bytes covered by `hash`: prev_hash, a newline, then this record
    /// as compact JSON with sorted keys and the `hash` field removed.
    fn chain_bytes(&self) -> Vec<u8> {
        let mut value = serde_json::to_value(self).expect("audit record serializes");
        if let Some(obj) = value.as_object_mut() {
            obj.remove("hash");
        }
        let mut bytes = self.prev_hash.as_bytes().to_vec();
        bytes.push(b'\n');
        bytes.extend_from_slice(canonical_json(&value).as_bytes());
        bytes
    }
}

fn hash_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(64);
    for b in digest.iter() {
        out.push_str(&format!("{:02x}", b));
    }
    out
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ChainError {
    #[error("audit log could not be read: {0}")]
    Io(String),
    #[error("record {index} has no hash (written before the chain existed)")]
    Legacy { index: usize },
    #[error("record {index}: expected seq {expected}, found {found}")]
    SeqMismatch {
        index: usize,
        expected: u64,
        found: u64,
    },
    #[error("record {index}: prev_hash {found} does not match {expected}")]
    BrokenLink {
        index: usize,
        expected: String,
        found: String,
    },
    #[error("record {index}: hash {found} does not match {expected}")]
    HashMismatch {
        index: usize,
        expected: String,
        found: String,
    },
}

pub struct AuditLog {
    path: PathBuf,
}

impl AuditLog {
    pub fn at(path: impl Into<PathBuf>) -> AuditLog {
        AuditLog { path: path.into() }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Append a record with its chain fields filled in. Returns the record as
    /// written, so callers can report the hash together with the receipt.
    pub fn append(&self, record: &AuditRecord) -> std::io::Result<AuditRecord> {
        if let Some(parent) = self.path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let mut records = self.list();
        if !records.is_empty() && records.iter().all(|r| r.seq == 0 && r.hash.is_empty()) {
            self.rewrite_all(&records)?;
            records = self.list();
        }
        let last = records.last();
        let seq = last.map(|r| r.seq + 1).unwrap_or(1);
        let prev_hash = last
            .map(|r| r.hash.clone())
            .unwrap_or_else(|| GENESIS_HASH.to_string());
        let mut chained = record.clone();
        chained.seq = seq;
        chained.prev_hash = prev_hash;
        chained.hash = String::new();
        chained.hash = hash_hex(&chained.chain_bytes());

        let mut line = serde_json::to_string(&chained).expect("audit record serializes");
        line.push('\n');
        let mut f = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)?;
        f.write_all(line.as_bytes())?;
        Ok(chained)
    }

    /// Give every pre-chain record a sequence number and a hash, then replace
    /// the file. Only called when all existing records are legacy records.
    fn rewrite_all(&self, records: &[AuditRecord]) -> std::io::Result<()> {
        let mut prev = GENESIS_HASH.to_string();
        let mut text = String::new();
        for (i, r) in records.iter().enumerate() {
            let mut c = r.clone();
            c.seq = (i + 1) as u64;
            c.prev_hash = prev.clone();
            c.hash = String::new();
            c.hash = hash_hex(&c.chain_bytes());
            text.push_str(&serde_json::to_string(&c).expect("audit record serializes"));
            text.push('\n');
            prev = c.hash.clone();
        }
        std::fs::write(&self.path, text)
    }

    pub fn list(&self) -> Vec<AuditRecord> {
        let Ok(text) = std::fs::read_to_string(&self.path) else {
            return Vec::new();
        };
        text.lines()
            .filter_map(|l| serde_json::from_str(l).ok())
            .collect()
    }

    /// Walk the whole log and check sequence, links and content hashes.
    /// Returns the 1-based position of the first problem, if any.
    pub fn verify_chain(&self) -> Result<(), ChainError> {
        let text = std::fs::read_to_string(&self.path)
            .map_err(|e| ChainError::Io(e.to_string()))?;
        let records: Vec<AuditRecord> = text
            .lines()
            .filter_map(|l| serde_json::from_str(l).ok())
            .collect();
        let mut prev = GENESIS_HASH.to_string();
        for (i, r) in records.iter().enumerate() {
            let index = i + 1;
            if r.hash.is_empty() {
                return Err(ChainError::Legacy { index });
            }
            if r.seq != index as u64 {
                return Err(ChainError::SeqMismatch {
                    index,
                    expected: index as u64,
                    found: r.seq,
                });
            }
            if r.prev_hash != prev {
                return Err(ChainError::BrokenLink {
                    index,
                    expected: prev.clone(),
                    found: r.prev_hash.clone(),
                });
            }
            let expected = hash_hex(&r.chain_bytes());
            if expected != r.hash {
                return Err(ChainError::HashMismatch {
                    index,
                    expected,
                    found: r.hash.clone(),
                });
            }
            prev = r.hash.clone();
        }
        Ok(())
    }

    /// Local-first review record: built from the request + the I3 receipt,
    /// appended before anything else happens (survives service outages).
    pub fn record_review(
        &self,
        req: &ReviewRequest,
        object_name: &str,
        period: &str,
        receipt: &ReviewReceipt,
    ) -> std::io::Result<AuditRecord> {
        self.record_review_ex(req, object_name, period, receipt, &[], None, None)
    }

    /// Same, but also captures the review-assist context for analytics:
    /// guardrail tokens shown to the reviewer, the original draft and (for
    /// 修改后通过) the submitted revision.
    pub fn record_review_ex(
        &self,
        req: &ReviewRequest,
        object_name: &str,
        period: &str,
        receipt: &ReviewReceipt,
        guardrail_tokens: &[String],
        original_inference: Option<String>,
        revised_inference: Option<String>,
    ) -> std::io::Result<AuditRecord> {
        let record = AuditRecord {
            ts: chrono::Local::now().format("%Y-%m-%dT%H:%M:%S").to_string(),
            task_id: req.task_id.clone(),
            object_name: object_name.to_string(),
            period: period.to_string(),
            verdict: req.verdict.as_str().to_string(),
            reviewer: req.reviewer.clone(),
            comment: req.comment.clone().unwrap_or_default(),
            revised: req.verdict == Verdict::ApproveAsRevised,
            receipt: serde_json::to_value(receipt).unwrap_or_default(),
            review_id: receipt.review_id.clone(),
            status_after: receipt.status.clone(),
            trace_id: receipt.trace_id.clone().unwrap_or_default(),
            guardrail_tokens: guardrail_tokens.to_vec(),
            original_inference,
            revised_inference,
            seq: 0,
            prev_hash: String::new(),
            hash: String::new(),
        };
        self.append(&record)
    }

    /// Export as a pretty-printed JSON array (to any writable path).
    pub fn export_json(&self, dest: &Path) -> std::io::Result<usize> {
        let records = self.list();
        let json = serde_json::to_string_pretty(&records).expect("audit list serializes");
        if let Some(parent) = dest.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(dest, json)?;
        Ok(records.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(task: &str, verdict: &str) -> AuditRecord {
        AuditRecord {
            ts: "2026-11-02T09:30:00".into(),
            task_id: task.into(),
            object_name: "斯迪克".into(),
            period: "2026Q4".into(),
            verdict: verdict.into(),
            reviewer: "张研".into(),
            comment: "ok".into(),
            revised: verdict == "修改后通过",
            receipt: serde_json::json!({"ok": true, "review_id": "RV-20261102-0001"}),
            review_id: "RV-20261102-0001".into(),
            status_after: "SUCCEEDED".into(),
            trace_id: "PR-EV-1".into(),
            guardrail_tokens: Vec::new(),
            original_inference: None,
            revised_inference: None,
            seq: 0,
            prev_hash: String::new(),
            hash: String::new(),
        }
    }

    #[test]
    fn append_list_export_roundtrip() {
        let tmp = tempfile::tempdir().unwrap();
        let log = AuditLog::at(tmp.path().join("reviews.jsonl"));
        assert!(log.list().is_empty());
        log.append(&record("T1", "通过")).unwrap();
        log.append(&record("T2", "修改后通过")).unwrap();
        let list = log.list();
        assert_eq!(list.len(), 2);
        assert_eq!(list[1].verdict, "修改后通过");
        assert!(list[1].revised);
        assert!(log.verify_chain().is_ok());

        let dest = tmp.path().join("export").join("reviews.json");
        let n = log.export_json(&dest).unwrap();
        assert_eq!(n, 2);
        let text = std::fs::read_to_string(&dest).unwrap();
        let parsed: Vec<AuditRecord> = serde_json::from_str(&text).unwrap();
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0].task_id, "T1");
        assert_eq!(parsed[0].hash.len(), 64);
    }

    #[test]
    fn hash_is_canonical_across_serde_json_feature_sets() {
        let mut r = record("T1", "通过");
        r.seq = 1;
        r.prev_hash = GENESIS_HASH.to_string();
        assert_eq!(
            hash_hex(&r.chain_bytes()),
            "68d44af701b68f7dd16d4a1cfe1276dc004bc07f714f89a7385b20de2906e69e"
        );
    }

    #[test]
    fn chain_links_every_record_to_its_predecessor() {
        let tmp = tempfile::tempdir().unwrap();
        let log = AuditLog::at(tmp.path().join("reviews.jsonl"));
        let a = log.append(&record("T1", "通过")).unwrap();
        let b = log.append(&record("T2", "驳回")).unwrap();
        let c = log.append(&record("T3", "修改后通过")).unwrap();
        assert_eq!((a.seq, b.seq, c.seq), (1, 2, 3));
        assert_eq!(a.prev_hash, GENESIS_HASH);
        assert_eq!(b.prev_hash, a.hash);
        assert_eq!(c.prev_hash, b.hash);
        assert_eq!(a.hash.len(), 64);
        assert!(log.verify_chain().is_ok());
    }

    #[test]
    fn editing_a_record_breaks_the_chain() {
        let tmp = tempfile::tempdir().unwrap();
        let log = AuditLog::at(tmp.path().join("reviews.jsonl"));
        log.append(&record("T1", "通过")).unwrap();
        log.append(&record("T2", "通过")).unwrap();
        let path = log.path().to_path_buf();
        let text = std::fs::read_to_string(&path).unwrap();
        let tampered = text.replacen("\"comment\":\"ok\"", "\"comment\":\"edited\"", 1);
        assert_ne!(text, tampered);
        std::fs::write(&path, tampered).unwrap();
        let err = log.verify_chain().unwrap_err();
        assert!(matches!(err, ChainError::HashMismatch { index: 1, .. }));
        assert!(err.to_string().contains("does not match"));
    }

    #[test]
    fn deleting_a_record_breaks_the_chain() {
        let tmp = tempfile::tempdir().unwrap();
        let log = AuditLog::at(tmp.path().join("reviews.jsonl"));
        log.append(&record("T1", "通过")).unwrap();
        log.append(&record("T2", "通过")).unwrap();
        log.append(&record("T3", "通过")).unwrap();
        let path = log.path().to_path_buf();
        let text = std::fs::read_to_string(&path).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        std::fs::write(&path, format!("{}\n{}\n", lines[1], lines[2])).unwrap();
        assert_eq!(
            log.verify_chain(),
            Err(ChainError::SeqMismatch {
                index: 1,
                expected: 1,
                found: 2
            })
        );
    }

    #[test]
    fn legacy_log_is_migrated_on_next_append() {
        let tmp = tempfile::tempdir().unwrap();
        let log = AuditLog::at(tmp.path().join("reviews.jsonl"));
        let mut legacy = record("T0", "通过");
        legacy.hash.clear();
        legacy.prev_hash.clear();
        legacy.seq = 0;
        let mut line = serde_json::to_string(&legacy).unwrap();
        line.push('\n');
        std::fs::write(log.path(), line).unwrap();
        assert_eq!(
            log.verify_chain(),
            Err(ChainError::Legacy { index: 1 })
        );
        let new = log.append(&record("T1", "通过")).unwrap();
        assert_eq!(new.seq, 2);
        assert!(log.verify_chain().is_ok());
    }
}
