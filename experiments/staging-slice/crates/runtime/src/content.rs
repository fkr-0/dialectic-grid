use dg_domain::{District, KnowledgeDomain, Mastery, QuestDefinition, QuestResult};
use std::collections::BTreeMap;

pub const MASTERY_GRAPH: &[(KnowledgeDomain, KnowledgeDomain)] = &[
    (
        KnowledgeDomain::DrawingComposition,
        KnowledgeDomain::UrbanArt,
    ),
    (KnowledgeDomain::UrbanArt, KnowledgeDomain::NinetiesRap),
    (KnowledgeDomain::Existentialism, KnowledgeDomain::Hardboiled),
    (
        KnowledgeDomain::ComputerScience,
        KnowledgeDomain::ClassicScienceFiction,
    ),
    (
        KnowledgeDomain::Blaxploitation,
        KnowledgeDomain::NinetiesRap,
    ),
    (
        KnowledgeDomain::ClassicScienceFiction,
        KnowledgeDomain::Blaxploitation,
    ),
];

pub fn adaptive_band(mastery: Option<&Mastery>, due: bool) -> &'static str {
    match (mastery.map(|m| m.score_permille).unwrap_or(0), due) {
        (_, true) => "review",
        (0..=349, false) => "scaffolded",
        (350..=749, false) => "standard",
        _ => "transfer",
    }
}

pub fn catalog() -> BTreeMap<String, QuestDefinition> {
    let quests = [
        QuestDefinition {
            id: "code-bounded-map".into(),
            title: "The Bounded Iterator".into(),
            district: District::CompilerYard,
            domains: vec![KnowledgeDomain::ComputerScience, KnowledgeDomain::ClassicScienceFiction],
            prompt: "Explain how to transform only the first N items of an iterator without indexing, and why a bounded stream matters on a constrained relay.".into(),
            rubric_terms: vec!["take".into(), "map".into(), "iterator".into(), "bounded".into()],
            min_terms_for_pass: 2,
            base_xp: 24,
            base_resources: 3,
            unlock: Some("compiler-pass".into()),
            synthesis_note: "The challenge links iterator discipline to the finite buffers used by the federation relays.".into(),
        },
        QuestDefinition {
            id: "absurd-revolt".into(),
            title: "The Stone and the Choice".into(),
            district: District::SisypheanSteps,
            domains: vec![KnowledgeDomain::Existentialism, KnowledgeDomain::Hardboiled],
            prompt: "Interpret revolt without escape: contrast lucid acceptance with resignation, then connect it to a hardboiled protagonist choosing action without guaranteed meaning.".into(),
            rubric_terms: vec!["lucid".into(), "revolt".into(), "resignation".into(), "choice".into(), "meaning".into()],
            min_terms_for_pass: 3,
            base_xp: 28,
            base_resources: 2,
            unlock: Some("stone-token".into()),
            synthesis_note: "The district treats interpretation as applied ethics rather than quotation recall.".into(),
        },
        QuestDefinition {
            id: "wall-composition".into(),
            title: "Counterweight on Concrete".into(),
            district: District::WallOfNames,
            domains: vec![KnowledgeDomain::UrbanArt, KnowledgeDomain::DrawingComposition, KnowledgeDomain::NinetiesRap],
            prompt: "Plan a legal mural panel: state the focal mass, negative-space counterweight, value hierarchy, and how rhythmic repetition can echo a 1990s rap cadence without copying an existing work.".into(),
            rubric_terms: vec!["focal".into(), "negative".into(), "value".into(), "rhythm".into(), "contrast".into()],
            min_terms_for_pass: 3,
            base_xp: 30,
            base_resources: 4,
            unlock: Some("stencil-key".into()),
            synthesis_note: "Composition, cadence, and public-space reading share a common problem: directing attention over time.".into(),
        },
        QuestDefinition {
            id: "archive-synthesis".into(),
            title: "Archive Line Synthesis".into(),
            district: District::ArchiveLine,
            domains: vec![KnowledgeDomain::Blaxploitation, KnowledgeDomain::ClassicScienceFiction, KnowledgeDomain::NinetiesRap],
            prompt: "Compare how one blaxploitation convention, one classic-SF device, and one 1990s rap production technique can each establish a world quickly. Discuss form, power, and audience rather than naming trivia.".into(),
            rubric_terms: vec!["world".into(), "power".into(), "audience".into(), "form".into(), "rhythm".into()],
            min_terms_for_pass: 3,
            base_xp: 36,
            base_resources: 5,
            unlock: Some("archive-lens".into()),
            synthesis_note: "The capstone explicitly rewards transfer between media rather than memorized catalog facts.".into(),
        },
    ];
    quests.into_iter().map(|q| (q.id.clone(), q)).collect()
}

pub fn score(
    quest: &QuestDefinition,
    response: &str,
    confidence: u8,
    epoch: u64,
    prior: Option<&Mastery>,
    resource_rate: u32,
) -> QuestResult {
    let due = prior.is_some_and(|m| m.attempts > 0 && epoch >= m.due_epoch);
    let band = adaptive_band(prior, due);
    let lowered = response.to_ascii_lowercase();
    let matched = quest
        .rubric_terms
        .iter()
        .filter(|term| lowered.contains(term.as_str()))
        .count();
    let raw = if quest.rubric_terms.is_empty() {
        0
    } else {
        ((matched * 1000) / quest.rubric_terms.len()) as u16
    };
    let confidence = confidence.min(100);
    let pass = matched >= quest.min_terms_for_pass;
    let calibration_error = (i32::from(confidence) * 10 - i32::from(raw)).unsigned_abs() as u16;
    let mastery_delta = if pass {
        let gain = 80i16 + (raw / 8) as i16;
        gain.saturating_sub((calibration_error / 20) as i16).max(20)
    } else {
        -((confidence as i16).saturating_sub(40) / 4).max(0)
    };
    let prior_score = prior.map_or(0, |m| m.score_permille);
    let adaptive_bonus = if prior_score > 700 { 2 } else { 0 };
    let xp = if pass {
        quest.base_xp.saturating_add(adaptive_bonus) * u32::from(raw.max(500)) / 1000
    } else {
        quest.base_xp * u32::from(raw) / 3000
    };
    let resources = if pass {
        quest.base_resources.saturating_mul(resource_rate.max(1))
    } else {
        0
    };
    let interval = match raw {
        850..=1000 => 16,
        650..=849 => 8,
        400..=649 => 4,
        _ => 2,
    };
    let feedback = if pass {
        format!(
            "partial-credit score {raw}/1000; synthesis accepted. Review in {interval} epochs. Confidence calibration error: {calibration_error}/1000; next band={band}"
        )
    } else {
        format!(
            "partial-credit score {raw}/1000; strengthen the relationships in your explanation. Exact rubric terms are withheld; review in {interval} epochs; next band={band}."
        )
    };
    QuestResult {
        quest_id: quest.id.clone(),
        score_permille: raw,
        confidence,
        xp_awarded: xp,
        resources_awarded: resources,
        mastery_delta,
        unlocked: pass.then(|| quest.unlock.clone()).flatten(),
        feedback,
        next_review_epoch: epoch + interval,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn partial_credit_and_confidence_change_outcome_without_answer_dump() {
        let quest = &catalog()["absurd-revolt"];
        let result = score(
            quest,
            "Lucid revolt is a choice rather than resignation",
            90,
            5,
            None,
            1,
        );
        assert!(result.score_permille >= 600);
        assert!(result.xp_awarded > 0);
        assert!(!result.feedback.contains("meaning"));
        assert!(result.next_review_epoch > 5);
    }

    #[test]
    fn mastery_graph_connects_domains_and_adapts_band() {
        assert!(MASTERY_GRAPH.contains(&(
            KnowledgeDomain::DrawingComposition,
            KnowledgeDomain::UrbanArt
        )));
        let mut mastery = Mastery::default();
        assert_eq!(adaptive_band(Some(&mastery), false), "scaffolded");
        mastery.score_permille = 800;
        assert_eq!(adaptive_band(Some(&mastery), false), "transfer");
        assert_eq!(adaptive_band(Some(&mastery), true), "review");
    }
}
