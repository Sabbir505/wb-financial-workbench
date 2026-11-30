use wb_core::model::{Company, ContextBundle, EntityRef, ResearchArm};
use wb_core::transmission::{check_entity_frame, MetadataVerdict};

fn context(
    subject_id: &str,
    subject: &str,
    announcement_id: &str,
    announcement: &str,
    arm: ResearchArm,
) -> ContextBundle {
    ContextBundle {
        company: Company {
            object_id: subject_id.into(),
            name: subject.into(),
            ..Default::default()
        },
        announcement_company: Some(EntityRef {
            id: Some(announcement_id.into()),
            name: announcement.into(),
        }),
        arm: Some(arm),
        ..Default::default()
    }
}

#[test]
fn direct_brief_with_matching_company_is_consistent() {
    let ctx = context("S1", "甲公司", "S1", "甲公司", ResearchArm::Direct);
    let report = check_entity_frame(&ctx, "甲公司 2026Q4 财报研究简报");
    assert_eq!(report.verdict, MetadataVerdict::DirectConsistent);
    assert_eq!(report.number_owner.as_deref(), Some("甲公司"));
    assert_eq!(report.research_subject.as_deref(), Some("甲公司"));
}

#[test]
fn transmission_brief_with_explicit_source_is_disclosed() {
    let ctx = context("S2", "乙公司", "S1", "甲公司", ResearchArm::Transmission);
    let report = check_entity_frame(&ctx, "乙公司 传导观察简报（传导自：甲公司）");
    assert_eq!(report.verdict, MetadataVerdict::TransmissionDisclosed);
    assert_eq!(report.number_owner.as_deref(), Some("甲公司"));
    assert_eq!(report.research_subject.as_deref(), Some("乙公司"));
}

#[test]
fn transmission_brief_without_frame_is_opaque() {
    let ctx = context("S2", "乙公司", "S1", "甲公司", ResearchArm::Transmission);
    let report = check_entity_frame(&ctx, "乙公司 2026Q4 财报研究简报");
    assert_eq!(report.verdict, MetadataVerdict::TransmissionOpaque);
    assert!(!report.is_ok());
}

#[test]
fn arm_that_contradicts_company_relation_is_a_conflict() {
    let same = context("S1", "甲公司", "S1", "甲公司", ResearchArm::Transmission);
    assert_eq!(
        check_entity_frame(&same, "甲公司 传导观察简报（传导自：甲公司）").verdict,
        MetadataVerdict::MetadataConflict
    );

    let different = context("S2", "乙公司", "S1", "甲公司", ResearchArm::Direct);
    assert_eq!(
        check_entity_frame(&different, "乙公司 2026Q4 财报研究简报").verdict,
        MetadataVerdict::MetadataConflict
    );
}

#[test]
fn missing_metadata_or_unknown_arm_never_silently_passes() {
    let mut missing = context("S2", "乙公司", "S1", "甲公司", ResearchArm::Transmission);
    missing.announcement_company = None;
    assert_eq!(
        check_entity_frame(&missing, "乙公司 传导观察简报").verdict,
        MetadataVerdict::Unknown
    );

    let mut unknown_arm = context("S1", "甲公司", "S1", "甲公司", ResearchArm::Unknown);
    unknown_arm.arm = None;
    assert_eq!(
        check_entity_frame(&unknown_arm, "甲公司 财报研究简报").verdict,
        MetadataVerdict::Unknown
    );
}

#[test]
fn transmission_title_naming_the_wrong_source_is_a_conflict() {
    let ctx = context("S2", "乙公司", "S1", "甲公司", ResearchArm::Transmission);
    let report = check_entity_frame(&ctx, "乙公司 传导观察简报（传导自：丙公司）");
    assert_eq!(report.verdict, MetadataVerdict::MetadataConflict);
}

#[test]
fn matching_ids_are_authoritative_when_display_names_are_missing() {
    let mut ctx = context("S1", "", "S1", "", ResearchArm::Direct);
    ctx.company.name.clear();
    ctx.announcement_company.as_mut().unwrap().name.clear();
    let report = check_entity_frame(&ctx, "甲公司 财报研究简报");
    assert_eq!(report.verdict, MetadataVerdict::DirectConsistent);
}

#[test]
fn unknown_arm_wire_value_is_unknown_not_a_parse_error() {
    let arm: ResearchArm = serde_json::from_value(serde_json::json!("sideways")).unwrap();
    assert_eq!(arm, ResearchArm::Unknown);
}
