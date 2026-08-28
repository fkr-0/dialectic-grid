mod campaign {
    pub use dialectic_grid::campaign::*;
}
mod knowledge {
    pub use dialectic_grid::knowledge::*;
}
mod mastery {
    pub use dialectic_grid::mastery::*;
}
mod world {
    pub use dialectic_grid::world::*;
}

#[allow(dead_code)]
#[path = "../src/campaign_content.rs"]
mod campaign_content;

use std::collections::{BTreeSet, VecDeque};

use campaign_content::*;
use dialectic_grid::knowledge::QuestId;
use dialectic_grid::mastery::{PKC_AUTHENTICATED_EXCHANGE, PKC_IDENTITY_TRUST};
use dialectic_grid::world::{Coord, World};

fn route_exists(world: &World, start: Coord, goal: Coord) -> bool {
    if !world.is_passable(start) || !world.is_passable(goal) {
        return false;
    }
    let mut queue = VecDeque::from([start]);
    let mut seen = BTreeSet::from([start]);
    while let Some(coord) = queue.pop_front() {
        if coord == goal {
            return true;
        }
        for next in [
            coord.offset(0, -1),
            coord.offset(-1, 0),
            coord.offset(1, 0),
            coord.offset(0, 1),
        ] {
            if world.is_passable(next) && seen.insert(next) {
                queue.push_back(next);
            }
        }
    }
    false
}

#[test]
fn authored_content_is_bounded_unique_and_spatially_reachable() {
    validate_act_one_content().expect("canonical Act-I content validates");

    let world = World::starter();
    for site in ACT_ONE_SITES {
        assert!(
            world.is_passable(site.coord),
            "{} must be passable",
            site.id.key()
        );
        assert!(route_exists(&world, PHASE_ONE_HARBOR_CELL, site.coord));
    }
    for actor in NAMED_ACTORS {
        assert!(
            world.is_passable(actor.location.coord()),
            "{} must be reachable",
            actor.id.key()
        );
        assert!(route_exists(
            &world,
            PHASE_ONE_HARBOR_CELL,
            actor.location.coord()
        ));
    }
}

#[test]
fn useful_contracts_keep_signature_consent_and_refusal_consequences_distinct() {
    for contract in VOLUNTARY_CONTRACTS {
        assert!(contract.refusal.preserves_unrelated_civic_access());
        assert!(contract.signature_meaning.contains("does not"));
        assert!(!contract.contest_path.is_empty());
    }

    let night_pass = contract_definition(ActOneContractId::NightLoopPass);
    assert_eq!(night_pass.consent_model, ConsentModel::VoluntaryService);
    assert_eq!(
        night_pass.refusal,
        RefusalConsequence::ServiceNotGrantedOnly
    );
    let mutual = contract_definition(ActOneContractId::MutualAppealCompact);
    assert_eq!(mutual.consent_model, ConsentModel::CollectiveCounterCompact);
}

#[test]
fn registry_argument_has_one_structured_scope_challenge_and_wrong_answers_do_not_advance() {
    assert_eq!(REGISTRY_DIALOGUE.speaker, NamedActorId::MiraVoss);
    assert_eq!(REGISTRY_DIALOGUE.evidence.len(), 3);

    let correct = dialogue_choice(DialogueChoiceId::SeparateCredentialFromEligibility);
    assert!(correct.advances);
    for wrong in [
        DialogueChoiceId::DenyRecordAuthenticity,
        DialogueChoiceId::RejectEveryContract,
    ] {
        assert!(!dialogue_choice(wrong).advances);
    }
}

#[test]
fn act_one_gate_reuses_existing_rsa_elgamal_and_mastery_authority() {
    assert_eq!(
        ACT_ONE_KNOWLEDGE_GATE,
        [
            KnowledgeRequirement::QuestComplete(QuestId::RsaWorkshop),
            KnowledgeRequirement::QuestComplete(QuestId::ElGamalRelay),
            KnowledgeRequirement::MasteryAtLeast(PKC_IDENTITY_TRUST, 6_000),
            KnowledgeRequirement::MasteryAtLeast(PKC_AUTHENTICATED_EXCHANGE, 6_000),
        ]
    );
}

#[test]
fn branch_packages_are_persistable_distinct_and_not_one_global_score() {
    let harbor = branch_definition(ActOneBranchId::HarborPublicLedger);
    let charter = branch_definition(ActOneBranchId::CharterCounterCompact);
    assert_ne!(harbor.location, charter.location);
    assert_ne!(harbor.contract, charter.contract);
    assert_ne!(harbor.unlock, charter.unlock);
    assert_ne!(harbor.effects, charter.effects);

    // Harbor grants more social/learning resources, while Charter grants more
    // cipher-parts and Meshwright capacity. Neither reward profile dominates.
    assert!(harbor.reward.xp > charter.reward.xp);
    assert!(harbor.reward.insight > charter.reward.insight);
    assert!(harbor.reward.trust_marks > charter.reward.trust_marks);
    assert!(charter.reward.cipher_parts > harbor.reward.cipher_parts);

    let harbor_charter_effect = harbor
        .effects
        .iter()
        .find(|effect| effect.tendency == CivicTendencyId::CharterLeague)
        .unwrap();
    let charter_harbor_effect = charter
        .effects
        .iter()
        .find(|effect| effect.tendency == CivicTendencyId::HarborMutual)
        .unwrap();
    assert!(harbor_charter_effect.trust_delta < 0);
    assert!(charter_harbor_effect.trust_delta < 0);
}

#[test]
fn named_people_encode_real_disagreements_instead_of_philosophy_labels() {
    assert_eq!(NAMED_ACTORS.len(), 4);
    let unique_names: BTreeSet<&str> = NAMED_ACTORS.iter().map(|actor| actor.name).collect();
    assert_eq!(unique_names.len(), NAMED_ACTORS.len());
    for actor in NAMED_ACTORS {
        assert!(!actor.motivation.is_empty());
        assert!(!actor.disagreement.is_empty());
        for label in ["Sartre", "Camus", "Marx", "Rand", "Schmitt"] {
            assert!(!actor.name.contains(label));
        }
    }
}
