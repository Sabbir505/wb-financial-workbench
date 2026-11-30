//! Advisory entity-frame verification for direct and transmission research briefs.
//!
//! Numeric Value and Binding verdicts are deliberately independent. This module
//! checks whether the brief is explicit about whose announcement owns the figures
//! when the research subject is a different company.

use crate::model::{ContextBundle, ResearchArm};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MetadataVerdict {
    DirectConsistent,
    TransmissionDisclosed,
    TransmissionOpaque,
    MetadataConflict,
    Unknown,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MetadataReport {
    pub verdict: MetadataVerdict,
    pub research_subject: Option<String>,
    pub number_owner: Option<String>,
    pub reason: &'static str,
}

impl MetadataReport {
    pub fn is_ok(&self) -> bool {
        matches!(
            self.verdict,
            MetadataVerdict::DirectConsistent | MetadataVerdict::TransmissionDisclosed
        )
    }
}

/// Check the entity frame of one brief. Structured company metadata is
/// authoritative; the title is used only to verify explicit transmission
/// disclosure, never to infer company identity.
pub fn check_entity_frame(context: &ContextBundle, brief_title: &str) -> MetadataReport {
    let subject_name = nonempty(&context.company.name);
    let subject_id = nonempty(&context.company.object_id);
    let owner = context.announcement_company.as_ref();
    let owner_name = owner.and_then(|c| nonempty(&c.name));
    let owner_id = owner.and_then(|c| c.id.as_deref()).and_then(nonempty);

    let base = MetadataReport {
        verdict: MetadataVerdict::Unknown,
        research_subject: subject_name.or(subject_id).map(str::to_string),
        number_owner: owner_name.or(owner_id).map(str::to_string),
        reason: "missing_entity_metadata",
    };
    let same = match (subject_id, owner_id) {
        (Some(a), Some(b)) => a == b,
        _ => match (subject_name, owner_name) {
            (Some(a), Some(b)) => a == b,
            _ => return base,
        },
    };
    let owner_name = owner_name.unwrap_or("");
    if (same && context.arm == Some(ResearchArm::Transmission))
        || (!same && context.arm == Some(ResearchArm::Direct))
    {
        MetadataReport {
            verdict: MetadataVerdict::MetadataConflict,
            reason: "arm_entity_conflict",
            ..base
        }
    } else if same && context.arm == Some(ResearchArm::Direct) {
        MetadataReport {
            verdict: MetadataVerdict::DirectConsistent,
            reason: "direct_match",
            ..base
        }
    } else if !same && context.arm == Some(ResearchArm::Transmission) {
        let disclosed = transmission_disclosed(brief_title, owner_name, owner_id);
        let wrong_source =
            brief_title.contains("传导观察简报") && brief_title.contains("传导自") && !disclosed;
        MetadataReport {
            verdict: if disclosed {
                MetadataVerdict::TransmissionDisclosed
            } else if wrong_source {
                MetadataVerdict::MetadataConflict
            } else {
                MetadataVerdict::TransmissionOpaque
            },
            reason: if disclosed {
                "transmission_disclosed"
            } else if wrong_source {
                "transmission_source_conflict"
            } else {
                "transmission_frame_missing"
            },
            ..base
        }
    } else {
        base
    }
}

fn transmission_disclosed(title: &str, owner_name: &str, owner_id: Option<&str>) -> bool {
    let Some((_, source)) = title.split_once("传导自") else {
        return false;
    };
    title.contains("传导观察简报")
        && (source.contains(owner_name) || owner_id.is_some_and(|id| source.contains(id)))
}

fn nonempty(value: &str) -> Option<&str> {
    let value = value.trim();
    (!value.is_empty()).then_some(value)
}
