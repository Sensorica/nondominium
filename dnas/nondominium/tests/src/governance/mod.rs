//! Governance zome Sweettest integration tests.
//!
//! Covers the NDO federation extensions added in issue #100:
//!   - Agreement: create_agreement, update_agreement, get_current_agreement
//!   - Contribution: validate_contribution, get_ndo_contributions, get_agent_contributions
//!   - NdoHardLink: create_ndo_hard_link, get_ndo_hard_links, get_ndo_hard_links_by_type
//!
//! Prerequisites (runtime — not compile-time):
//!   bun run build:happ   # builds nondominium.dna
//!
//! Run:
//!   CARGO_TARGET_DIR=target/native-tests cargo test --package nondominium_sweettest --test governance

use holochain::prelude::*;
use holochain::sweettest::await_consistency_s;
use serde::{Deserialize, Serialize};

use nondominium_sweettest::common::*;
// Shared types — imported directly, no mirror needed.
use nondominium_shared::io::governance::{
    CreateAgreementInput, CreateNdoHardLinkInput, GetNdoHardLinksByTypeInput,
    UpdateAgreementInput, ValidateContributionInput,
};
use nondominium_shared::rule_data::RuleData;
use nondominium_shared::types::{
    BeneficiaryRef, BenefitClause, BenefitType, Measure, NdoLinkType, ResourceScope, VfAction,
};

// ─── Local output types (partial views for assertion — reference entry types
//     from integrity zomes which cannot be imported in native test crates) ──────

/// Minimal Agreement fields asserted in tests.
#[derive(Debug, Serialize, Deserialize)]
struct AgreementOutput {
    pub version: u32,
    pub ndo_identity_hash: ActionHash,
}

/// Record wrapper matching `AgreementRecord` in the coordinator.
#[derive(Debug, Serialize, Deserialize)]
struct AgreementRecord {
    pub action_hash: ActionHash,
    pub entry: AgreementOutput,
}

/// Minimal Contribution fields asserted in tests.
#[derive(Debug, Serialize, Deserialize)]
struct ContributionOutput {
    pub note: String,
    pub provider: AgentPubKey,
}

/// Record wrapper matching `ContributionRecord` in the coordinator.
#[derive(Debug, Serialize, Deserialize)]
struct ContributionRecord {
    pub action_hash: ActionHash,
    pub entry: ContributionOutput,
}

/// Minimal NdoHardLink fields asserted in tests.
#[derive(Debug, Serialize, Deserialize)]
struct NdoHardLinkOutput {
    pub from_ndo_identity_hash: ActionHash,
    pub to_ndo_identity_hash: ActionHash,
}

/// Record wrapper matching `NdoHardLinkRecord` in the coordinator.
#[derive(Debug, Serialize, Deserialize)]
struct NdoHardLinkRecord {
    pub action_hash: ActionHash,
    pub entry: NdoHardLinkOutput,
}

/// Mirrors `LogEconomicEventInput` for creating a stub EconomicEvent.
#[derive(Debug, Serialize, Deserialize)]
struct LogEconomicEventInput {
    pub action: String, // VfAction variant name e.g. "Use"
    pub provider: AgentPubKey,
    pub receiver: AgentPubKey,
    pub resource_inventoried_as: ActionHash,
    pub resource_quantity: Measure,
    pub note: Option<String>,
    pub commitment_hash: Option<ActionHash>,
    pub generate_pprs: Option<bool>,
    pub ndo_identity_hash: ActionHash,
}

/// Minimal asserted fields from LogEconomicEventOutput.
#[derive(Debug, Serialize, Deserialize)]
struct LogEconomicEventOutput {
    pub event_hash: ActionHash,
}

/// Mirrors create_ndo input/output for Layer 0 setup in governance tests.
#[derive(Debug, Serialize, Deserialize)]
struct NdoInput {
    pub name: String,
    pub property_regime: String,
    pub resource_nature: String,
    pub lifecycle_stage: String,
    pub description: Option<String>,
    pub rivalry_override: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
struct NdoOutput {
    pub action_hash: ActionHash,
}

// ─── Tests ────────────────────────────────────────────────────────────────────

/// Agreement shares must total 100% (±0.01) on both create and update.
#[tokio::test(flavor = "multi_thread")]
async fn create_and_get_agreement() {
    #[derive(Debug, Serialize, Deserialize)]
    struct PersonInput {
        name: String,
        avatar_url: Option<String>,
        bio: Option<String>,
    }

    #[derive(Debug, Serialize, Deserialize)]
    struct PersonRoleInput {
        agent_pubkey: AgentPubKey,
        role_name: String,
        description: Option<String>,
    }

    let (conductors, cell_alice, cell_bob, cell_carol) = setup_three_agents().await;
    let alice = &conductors[0];
    let person = cell_alice.zome("zome_person");
    let governance = cell_alice.zome("zome_gouvernance");
    let alice_key = cell_alice.agent_pubkey();

    let _: Record = alice
        .call(
            &person,
            "create_person",
            PersonInput {
                name: "Alice".into(),
                avatar_url: None,
                bio: None,
            },
        )
        .await;
    let _: Record = alice
        .call(
            &person,
            "assign_person_role",
            PersonRoleInput {
                agent_pubkey: alice_key.clone(),
                role_name: "Accountable Agent".into(),
                description: None,
            },
        )
        .await;

    let clause = |agent: &AgentPubKey, share_percent| BenefitClause {
        receiver: BeneficiaryRef::Agent(agent.clone()),
        share_percent,
        benefit_type: BenefitType::Monetary,
        note: None,
    };
    let shares = |a, b, c| {
        vec![
            clause(alice_key, a),
            clause(cell_bob.agent_pubkey(), b),
            clause(cell_carol.agent_pubkey(), c),
        ]
    };
    let create = |id, clauses| CreateAgreementInput {
        ndo_identity_hash: ActionHash::from_raw_36(vec![id; 36]),
        clauses,
        primary_accountable: vec![alice_key.clone()],
    };
    let update = |original_action_hash, clauses| UpdateAgreementInput {
        original_action_hash,
        clauses,
        primary_accountable: vec![alice_key.clone()],
    };

    let input = create(1, shares(20.0, 30.0, 50.0));
    let ndo_hash = input.ndo_identity_hash.clone();
    let v1: ActionHash = alice.call(&governance, "create_agreement", input).await;

    // Each share is valid on its own. Only the total should fail.
    for (total, clauses) in [
        (99.9, shares(20.0, 30.0, 49.9)),
        (99.989, shares(20.0, 30.0, 49.989)),
        (100.011, shares(20.0, 30.0, 50.011)),
        (100.2, shares(20.0, 30.0, 50.2)),
        (0.0, vec![]),
    ] {
        let creation: Result<ActionHash, _> = alice
            .call_fallible(&governance, "create_agreement", create(2, clauses.clone()))
            .await;
        let revision: Result<ActionHash, _> = alice
            .call_fallible(&governance, "update_agreement", update(v1.clone(), clauses))
            .await;
        for (operation, result) in [("create", creation), ("update", revision)] {
            let Err(err) = result else {
                panic!("{operation} accepted {total}%");
            };
            assert!(
                format!("{err:?}").contains("sum of clause.share_percent"),
                "unexpected error: {err:?}"
            );
        }
    }

    // Rejected updates must leave v1 current.
    let current: Option<AgreementRecord> = alice
        .call(&governance, "get_current_agreement", ndo_hash.clone())
        .await;
    let current = current.expect("v1 agreement should exist");
    assert_eq!(current.action_hash, v1);
    assert_eq!(current.entry.version, 1);
    assert_eq!(current.entry.ndo_identity_hash, ndo_hash);

    // These decimal splits round just outside the inclusive endpoints in f64.
    let lower = shares(24.03, 39.98, 35.98); // 99.99%
    let upper = shares(24.03, 39.99, 35.99); // 100.01%
    let _: ActionHash = alice
        .call(&governance, "create_agreement", create(2, lower))
        .await;
    let v2: ActionHash = alice
        .call(&governance, "update_agreement", update(v1, upper))
        .await;
    let current: Option<AgreementRecord> = alice
        .call(&governance, "get_current_agreement", ndo_hash)
        .await;
    let current = current.expect("v2 agreement should exist");
    assert_eq!(current.action_hash, v2);
    assert_eq!(current.entry.version, 2);
}

/// Record a Work contribution for an NDO, then retrieve it by NDO hash and by
/// provider agent key, verifying both discovery paths return the contribution.
/// TODO: Requires AccountableAgent role. Test needs create_person + assign_person_role
/// setup before calling validate_contribution. See governance/role.rs assign_person_role.
#[tokio::test(flavor = "multi_thread")]
#[ignore]
async fn validate_and_get_contributions() {
    let (conductors, cell_alice, _cell_bob) = setup_two_agents().await;

    let ndo_hash = ActionHash::from_raw_36(vec![2u8; 36]);
    let alice_key = cell_alice.agent_pubkey().clone();
    let now = Timestamp::now();

    let input = ValidateContributionInput {
        provider: alice_key.clone(),
        action: VfAction::Work,
        work_log_group_dna_hash: None,
        work_log_action_hash: None,
        ndo_identity_hash: ndo_hash.clone(),
        input_of: None,
        note: "Designed the housing component".to_string(),
        effort_quantity: Some(4.5),
        fulfills: None,
        has_point_in_time: now,
    };

    let contrib_hash: ActionHash = conductors[0]
        .call(&cell_alice.zome("zome_gouvernance"), "validate_contribution", input)
        .await;

    assert_ne!(contrib_hash, ActionHash::from_raw_36(vec![0u8; 36]));

    // get_ndo_contributions should find it
    let by_ndo: Vec<ContributionRecord> = conductors[0]
        .call(
            &cell_alice.zome("zome_gouvernance"),
            "get_ndo_contributions",
            ndo_hash,
        )
        .await;

    assert_eq!(by_ndo.len(), 1, "one contribution expected for this NDO");
    assert_eq!(by_ndo[0].entry.note, "Designed the housing component");

    // get_agent_contributions should find it via provider key
    let by_provider: Vec<ContributionRecord> = conductors[0]
        .call(
            &cell_alice.zome("zome_gouvernance"),
            "get_agent_contributions",
            alice_key,
        )
        .await;

    assert_eq!(by_provider.len(), 1, "one contribution expected for this provider");
    assert_eq!(by_provider[0].action_hash, contrib_hash);
}

/// Create an NdoHardLink backed by a real EconomicEvent, then verify
/// get_ndo_hard_links and get_ndo_hard_links_by_type both find it.
#[tokio::test(flavor = "multi_thread")]
async fn create_and_get_ndo_hard_link() {
    let (conductors, cell_alice, _cell_bob) = setup_two_agents().await;

    let alice_key = cell_alice.agent_pubkey().clone();
    let to_ndo = ActionHash::from_raw_36(vec![4u8; 36]);
    let to_dna = DnaHash::from_raw_36(vec![5u8; 36]);
    let stub_resource = ActionHash::from_raw_36(vec![6u8; 36]);

    // Real Layer 0 NDO — EconomicEvent integrity requires a resolvable ndo_identity_hash
    let ndo: NdoOutput = conductors[0]
        .call(
            &cell_alice.zome("zome_resource"),
            "create_ndo",
            NdoInput {
                name: "HardLink Source NDO".to_string(),
                property_regime: "Commons".to_string(),
                resource_nature: "Physical".to_string(),
                lifecycle_stage: "Active".to_string(),
                description: None,
                rivalry_override: None,
            },
        )
        .await;
    let from_ndo = ndo.action_hash.clone();

    // Create a real EconomicEvent to use as fulfillment_hash
    let event_output: LogEconomicEventOutput = conductors[0]
        .call(
            &cell_alice.zome("zome_gouvernance"),
            "log_economic_event",
            LogEconomicEventInput {
                action: "Use".to_string(),
                provider: alice_key.clone(),
                receiver: alice_key.clone(),
                resource_inventoried_as: stub_resource,
                resource_quantity: Measure::new(1.0, "each"),
                note: Some("link fulfillment event".to_string()),
                commitment_hash: None,
                generate_pprs: Some(false),
                ndo_identity_hash: from_ndo.clone(),
            },
        )
        .await;

    let fulfillment_hash = event_output.event_hash;

    // Create the hard link
    let link_hash: ActionHash = conductors[0]
        .call(
            &cell_alice.zome("zome_gouvernance"),
            "create_ndo_hard_link",
            CreateNdoHardLinkInput {
                from_ndo_identity_hash: from_ndo.clone(),
                to_ndo_dna_hash: to_dna,
                to_ndo_identity_hash: to_ndo.clone(),
                link_type: NdoLinkType::Component,
                fulfillment_hash,
            },
        )
        .await;

    // get_ndo_hard_links should find it
    let all_links: Vec<NdoHardLinkRecord> = conductors[0]
        .call(
            &cell_alice.zome("zome_gouvernance"),
            "get_ndo_hard_links",
            from_ndo.clone(),
        )
        .await;

    assert_eq!(all_links.len(), 1, "one hard link expected");
    assert_eq!(all_links[0].action_hash, link_hash);
    assert_eq!(all_links[0].entry.from_ndo_identity_hash, from_ndo);
    assert_eq!(all_links[0].entry.to_ndo_identity_hash, to_ndo);

    // get_ndo_hard_links_by_type(Component) should also find it
    let component_links: Vec<NdoHardLinkRecord> = conductors[0]
        .call(
            &cell_alice.zome("zome_gouvernance"),
            "get_ndo_hard_links_by_type",
            GetNdoHardLinksByTypeInput {
                ndo_identity_hash: from_ndo.clone(),
                link_type: NdoLinkType::Component,
            },
        )
        .await;

    assert_eq!(component_links.len(), 1, "Component type filter should return 1 link");

    // get_ndo_hard_links_by_type(DerivedFrom) should return empty
    let derived_links: Vec<NdoHardLinkRecord> = conductors[0]
        .call(
            &cell_alice.zome("zome_gouvernance"),
            "get_ndo_hard_links_by_type",
            GetNdoHardLinksByTypeInput {
                ndo_identity_hash: from_ndo,
                link_type: NdoLinkType::DerivedFrom,
            },
        )
        .await;

    assert_eq!(derived_links.len(), 0, "DerivedFrom filter should return 0 links");
}

/// Phase B: Transfer on a Nondominium NDO is Hard-rejected at integrity.
#[tokio::test(flavor = "multi_thread")]
async fn nondominium_transfer_event_is_hard_rejected() {
    let (conductors, cell_alice, _cell_bob) = setup_two_agents().await;
    let alice_key = cell_alice.agent_pubkey().clone();
    let stub_resource = ActionHash::from_raw_36(vec![7u8; 36]);

    let ndo: NdoOutput = conductors[0]
        .call(
            &cell_alice.zome("zome_resource"),
            "create_ndo",
            NdoInput {
                name: "Uncapturable Tool".to_string(),
                property_regime: "Nondominium".to_string(),
                resource_nature: "Physical".to_string(),
                lifecycle_stage: "Active".to_string(),
                description: None,
                rivalry_override: None,
            },
        )
        .await;

    let result = conductors[0]
        .call_fallible::<_, LogEconomicEventOutput>(
            &cell_alice.zome("zome_gouvernance"),
            "log_economic_event",
            LogEconomicEventInput {
                action: "Transfer".to_string(),
                provider: alice_key.clone(),
                receiver: alice_key.clone(),
                resource_inventoried_as: stub_resource,
                resource_quantity: Measure::new(1.0, "each"),
                note: Some("should fail".to_string()),
                commitment_hash: None,
                generate_pprs: Some(false),
                ndo_identity_hash: ndo.action_hash,
            },
        )
        .await;

    assert!(
        result.is_err(),
        "Transfer on a Nondominium NDO must be Hard-rejected"
    );
}

/// Phase B: dry-run action constraints surface Soft Move warning for Digital.
#[tokio::test(flavor = "multi_thread")]
async fn check_action_constraints_soft_for_digital_move() {
    let (conductors, cell_alice, _cell_bob) = setup_two_agents().await;

    #[derive(Debug, Serialize, Deserialize)]
    struct CheckActionInput {
        pub property_regime: String,
        pub resource_nature: String,
        pub rivalry_override: Option<String>,
        pub action: String,
    }

    #[derive(Debug, Serialize, Deserialize)]
    struct ConstraintViolation {
        pub rule_id: String,
        pub message: String,
        pub severity: String,
    }

    let violations: Vec<ConstraintViolation> = conductors[0]
        .call(
            &cell_alice.zome("zome_gouvernance"),
            "check_action_constraints",
            CheckActionInput {
                property_regime: "Commons".to_string(),
                resource_nature: "Digital".to_string(),
                rivalry_override: None,
                action: "Move".to_string(),
            },
        )
        .await;

    assert!(
        violations.iter().any(|v| v.severity == "Soft"
            && v.rule_id == "no_transport_for_non_physical_nature"),
        "expected Soft transport warning, got {:?}",
        violations
    );
}

/// Phase B: evaluate_state_transition Hard-rejects Transfer on Nondominium;
/// Soft-advises Move on Digital (parallel path, no write).
#[tokio::test(flavor = "multi_thread")]
async fn evaluate_state_transition_hard_and_soft_paths() {
    let (conductors, cell_alice, _cell_bob) = setup_two_agents().await;
    let alice_key = cell_alice.agent_pubkey().clone();

    let ndo_nd: NdoOutput = conductors[0]
        .call(
            &cell_alice.zome("zome_resource"),
            "create_ndo",
            NdoInput {
                name: "Nondominium Gate NDO".to_string(),
                property_regime: "Nondominium".to_string(),
                resource_nature: "Physical".to_string(),
                lifecycle_stage: "Active".to_string(),
                description: None,
                rivalry_override: None,
            },
        )
        .await;

    let ndo_digital: NdoOutput = conductors[0]
        .call(
            &cell_alice.zome("zome_resource"),
            "create_ndo",
            NdoInput {
                name: "Digital Design NDO".to_string(),
                property_regime: "Commons".to_string(),
                resource_nature: "Digital".to_string(),
                lifecycle_stage: "Active".to_string(),
                description: None,
                rivalry_override: None,
            },
        )
        .await;

    #[derive(Debug, Clone, Serialize, Deserialize)]
    struct EconomicResourceView {
        pub quantity: Measure,
        pub custodian: AgentPubKey,
        pub current_location: Option<String>,
        pub operational_state: String,
    }

    #[derive(Debug, Serialize, Deserialize)]
    struct TransitionContext {
        pub target_location: Option<String>,
        pub quantity_change: Option<f64>,
        pub target_custodian: Option<AgentPubKey>,
        pub process_notes: Option<String>,
        pub process_context: Option<ActionHash>,
    }

    #[derive(Debug, Serialize, Deserialize)]
    struct GovernanceTransitionRequest {
        pub action: String,
        pub resource: EconomicResourceView,
        pub ndo_identity_hash: ActionHash,
        pub requesting_agent: AgentPubKey,
        pub context: TransitionContext,
    }

    #[derive(Debug, Serialize, Deserialize)]
    struct GovernanceTransitionResult {
        pub success: bool,
        pub rejection_reasons: Option<Vec<String>>,
        pub advisory_warnings: Option<Vec<String>>,
    }

    let resource = EconomicResourceView {
        quantity: Measure::new(1.0, "each"),
        custodian: alice_key.clone(),
        current_location: None,
        operational_state: "Available".to_string(),
    };
    let context = TransitionContext {
        target_location: None,
        quantity_change: None,
        target_custodian: None,
        process_notes: None,
        process_context: None,
    };

    let hard: GovernanceTransitionResult = conductors[0]
        .call(
            &cell_alice.zome("zome_gouvernance"),
            "evaluate_state_transition",
            GovernanceTransitionRequest {
                action: "Transfer".to_string(),
                resource: resource.clone(),
                ndo_identity_hash: ndo_nd.action_hash,
                requesting_agent: alice_key.clone(),
                context: TransitionContext {
                    target_location: None,
                    quantity_change: None,
                    target_custodian: None,
                    process_notes: None,
                    process_context: None,
                },
            },
        )
        .await;

    assert!(!hard.success, "Transfer on Nondominium must fail evaluation");
    assert!(
        hard
            .rejection_reasons
            .as_ref()
            .map(|r| r.iter().any(|s| s.contains("nondominium_no_unilateral_capture")))
            .unwrap_or(false),
        "expected capture-resistance rejection, got {:?}",
        hard.rejection_reasons
    );

    let soft: GovernanceTransitionResult = conductors[0]
        .call(
            &cell_alice.zome("zome_gouvernance"),
            "evaluate_state_transition",
            GovernanceTransitionRequest {
                action: "Move".to_string(),
                resource,
                ndo_identity_hash: ndo_digital.action_hash,
                requesting_agent: alice_key,
                context,
            },
        )
        .await;

    assert!(soft.success, "Move on Digital is Soft-only; must still succeed");
    assert!(
        soft
            .advisory_warnings
            .as_ref()
            .map(|w| w.iter().any(|s| s.contains("no_transport_for_non_physical_nature")))
            .unwrap_or(false),
        "expected Soft transport advisory, got {:?}",
        soft.advisory_warnings
    );
}

// ─── Layer 2 discovery (F3) ───────────────────────────────────────────────────

/// Mirrors `ProposeCommitmentInput` in the commitment coordinator.
#[derive(Debug, Serialize, Deserialize)]
struct ProposeCommitmentInput {
    pub action: String, // VfAction variant name
    pub resource_hash: Option<ActionHash>,
    pub resource_spec_hash: Option<ActionHash>,
    pub provider: AgentPubKey,
    pub receiver: AgentPubKey,
    pub resource_quantity: Option<Measure>,
    pub effort_quantity: Option<Measure>,
    pub due_date: Timestamp,
    pub note: Option<String>,
    pub ndo_identity_hash: ActionHash,
}

/// Minimal asserted fields from `ProposeCommitmentOutput`.
#[derive(Debug, Serialize, Deserialize)]
struct ProposeCommitmentOutput {
    pub commitment_hash: ActionHash,
}

/// Minimal Commitment fields asserted in tests.
#[derive(Debug, Serialize, Deserialize)]
struct CommitmentOutput {
    pub note: Option<String>,
    pub ndo_identity_hash: ActionHash,
}

/// Minimal EconomicEvent fields asserted in tests.
#[derive(Debug, Serialize, Deserialize)]
struct EconomicEventOutput {
    pub note: Option<String>,
    pub ndo_identity_hash: ActionHash,
}

/// A commitment written by an agent must be discoverable by that same agent,
/// in the same cell, in the same call sequence. This is the Layer 2 read path
/// the Activity tab depends on: without it the tab can never render what it
/// just wrote (F3, PR #132 round 1).
#[tokio::test(flavor = "multi_thread")]
async fn commitment_is_discoverable_by_its_author() {
    let (conductors, cell_alice, _cell_bob) = setup_two_agents().await;
    let alice_key = cell_alice.agent_pubkey().clone();

    let ndo: NdoOutput = conductors[0]
        .call(
            &cell_alice.zome("zome_resource"),
            "create_ndo",
            NdoInput {
                name: "Layer 2 Discovery NDO".to_string(),
                property_regime: "Commons".to_string(),
                resource_nature: "Physical".to_string(),
                lifecycle_stage: "Active".to_string(),
                description: None,
                rivalry_override: None,
            },
        )
        .await;

    let output: ProposeCommitmentOutput = conductors[0]
        .call(
            &cell_alice.zome("zome_gouvernance"),
            "propose_commitment",
            ProposeCommitmentInput {
                action: "Use".to_string(),
                resource_hash: None,
                resource_spec_hash: None,
                provider: alice_key.clone(),
                receiver: alice_key.clone(),
                resource_quantity: None,
                effort_quantity: None,
                due_date: Timestamp::now(),
                note: Some("discoverable commitment".to_string()),
                ndo_identity_hash: ndo.action_hash.clone(),
            },
        )
        .await;

    assert_ne!(output.commitment_hash, ActionHash::from_raw_36(vec![0u8; 36]));

    let commitments: Vec<CommitmentOutput> = conductors[0]
        .call(
            &cell_alice.zome("zome_gouvernance"),
            "get_all_commitments",
            (),
        )
        .await;

    assert_eq!(
        commitments.len(),
        1,
        "the author must be able to read back the commitment it just wrote"
    );
    assert_eq!(
        commitments[0].note.as_deref(),
        Some("discoverable commitment")
    );
    assert_eq!(commitments[0].ndo_identity_hash, ndo.action_hash);
}

/// Same contract as `commitment_is_discoverable_by_its_author`, for the other
/// half of the Activity tab: an economic event must be readable by its author.
#[tokio::test(flavor = "multi_thread")]
async fn economic_event_is_discoverable_by_its_author() {
    let (conductors, cell_alice, _cell_bob) = setup_two_agents().await;
    let alice_key = cell_alice.agent_pubkey().clone();
    let stub_resource = ActionHash::from_raw_36(vec![8u8; 36]);

    let ndo: NdoOutput = conductors[0]
        .call(
            &cell_alice.zome("zome_resource"),
            "create_ndo",
            NdoInput {
                name: "Layer 2 Event Discovery NDO".to_string(),
                property_regime: "Commons".to_string(),
                resource_nature: "Physical".to_string(),
                lifecycle_stage: "Active".to_string(),
                description: None,
                rivalry_override: None,
            },
        )
        .await;

    let _event: LogEconomicEventOutput = conductors[0]
        .call(
            &cell_alice.zome("zome_gouvernance"),
            "log_economic_event",
            LogEconomicEventInput {
                action: "Use".to_string(),
                provider: alice_key.clone(),
                receiver: alice_key.clone(),
                resource_inventoried_as: stub_resource,
                resource_quantity: Measure::new(1.0, "each"),
                note: Some("discoverable event".to_string()),
                commitment_hash: None,
                generate_pprs: Some(false),
                ndo_identity_hash: ndo.action_hash.clone(),
            },
        )
        .await;

    let events: Vec<EconomicEventOutput> = conductors[0]
        .call(
            &cell_alice.zome("zome_gouvernance"),
            "get_all_economic_events",
            (),
        )
        .await;

    assert_eq!(
        events.len(),
        1,
        "the author must be able to read back the economic event it just wrote"
    );
    assert_eq!(events[0].note.as_deref(), Some("discoverable event"));
    assert_eq!(events[0].ndo_identity_hash, ndo.action_hash);
}

// ─── Commitment Pool protocol (Grassroots release) ────────────────────────────
//
// Covers: get_commitments_for_ndo index + fulfill_commitment_closure atomic
// bilateral PPR flow. Both are new coordinator surfaces introduced for the
// Grassroots-style Commitment Pool experiment on this branch.

/// Mirrors fulfillment.rs `FulfillCommitmentClosureInput`.
#[derive(Debug, Serialize, Deserialize)]
struct FulfillCommitmentClosureInput {
    pub commitment_hash: ActionHash,
    pub observed_quantity: Measure,
    pub resource_state_update: Option<String>, // OperationalState variant name
    pub provider_metrics: PerformanceMetricsStub,
    pub receiver_metrics: PerformanceMetricsStub,
    pub note: Option<String>,
}

/// Mirrors `PerformanceMetrics` just enough to serialise. Keep in sync with
/// zome_gouvernance_integrity::PerformanceMetrics field order.
#[derive(Debug, Serialize, Deserialize)]
struct PerformanceMetricsStub {
    pub timeliness: f64,
    pub quality: f64,
    pub reliability: f64,
    pub communication: f64,
    pub overall_satisfaction: f64,
    pub notes: Option<String>,
}

impl PerformanceMetricsStub {
    fn good() -> Self {
        Self {
            timeliness: 0.9,
            quality: 0.9,
            reliability: 0.9,
            communication: 0.9,
            overall_satisfaction: 0.9,
            notes: None,
        }
    }
}

/// Minimal asserted fields from `FulfillCommitmentClosureOutput`.
#[derive(Debug, Serialize, Deserialize)]
struct FulfillCommitmentClosureOutput {
    pub event_hash: ActionHash,
    pub claim_hash: ActionHash,
    pub ppr: PprPairStub,
    pub resource_update_hash: Option<ActionHash>,
}

/// Mirror of IssueParticipationReceiptsOutput (only the hashes we assert on).
#[derive(Debug, Serialize, Deserialize)]
struct PprPairStub {
    pub provider_claim_hash: ActionHash,
    pub receiver_claim_hash: ActionHash,
    pub provider_claim: PprClaimStub,
    pub receiver_claim: PprClaimStub,
}

/// The part of a `PrivateParticipationClaim` the signature check needs.
#[derive(Debug, Serialize, Deserialize)]
struct PprClaimStub {
    pub bilateral_signature: CryptographicSignatureStub,
}

/// Mirror of the integrity `CryptographicSignature`.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct CryptographicSignatureStub {
    pub recipient_signature: Signature,
    pub counterparty_signature: Signature,
    pub signed_data_hash: [u8; 32],
    pub signed_at: Timestamp,
}

/// Mirror of `ValidateParticipationClaimSignatureInput`.
#[derive(Debug, Serialize, Deserialize)]
struct ValidateSignatureInputStub {
    pub signature: CryptographicSignatureStub,
    pub owner: AgentPubKey,
    pub counterparty: AgentPubKey,
}

/// Mirror of `EconomicResourceInput` (same shape as resource.rs tests).
#[derive(Debug, Serialize, Deserialize)]
struct EconomicResourceInputStub {
    pub spec_hash: ActionHash,
    pub quantity: Measure,
    pub current_location: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
struct NestedGovernanceRuleInputStub {
    pub rule_data: RuleData,
    pub enforced_by: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
struct ResourceSpecInputStub {
    pub name: String,
    pub description: String,
    pub category: String,
    pub image_url: Option<String>,
    pub tags: Vec<String>,
    pub scope: ResourceScope,
    pub ndo_identity_hash: ActionHash,
    pub governance_rules: Vec<NestedGovernanceRuleInputStub>,
}

/// Mirror of `CreateResourceSpecificationOutput`.
#[derive(Debug, Serialize, Deserialize)]
struct CreateResourceSpecificationOutputStub {
    pub spec_hash: ActionHash,
    #[serde(default)]
    pub governance_rule_hashes: Vec<ActionHash>,
}

/// Record wrapper with only an `action_hash` — matches ResourceSpecRecord /
/// EconomicResourceRecord outputs in zome_resource coordinator.
#[derive(Debug, Serialize, Deserialize)]
struct RecordHash {
    pub action_hash: ActionHash,
}

/// get_commitments_for_ndo returns only the commitments attached to the given
/// NDO identity hash — a commitment on a different NDO must not leak in.
#[tokio::test(flavor = "multi_thread")]
async fn get_commitments_for_ndo_scopes_results() {
    let (conductors, cell_alice, _cell_bob) = setup_two_agents().await;
    let alice_key = cell_alice.agent_pubkey().clone();

    let ndo_a: NdoOutput = conductors[0]
        .call(
            &cell_alice.zome("zome_resource"),
            "create_ndo",
            NdoInput {
                name: "Pool target A".to_string(),
                property_regime: "Commons".to_string(),
                resource_nature: "Physical".to_string(),
                lifecycle_stage: "Active".to_string(),
                description: None,
                rivalry_override: None,
            },
        )
        .await;

    let ndo_b: NdoOutput = conductors[0]
        .call(
            &cell_alice.zome("zome_resource"),
            "create_ndo",
            NdoInput {
                name: "Pool target B".to_string(),
                property_regime: "Commons".to_string(),
                resource_nature: "Physical".to_string(),
                lifecycle_stage: "Active".to_string(),
                description: None,
                rivalry_override: None,
            },
        )
        .await;

    let _c_a: ProposeCommitmentOutput = conductors[0]
        .call(
            &cell_alice.zome("zome_gouvernance"),
            "propose_commitment",
            ProposeCommitmentInput {
                action: "Use".to_string(),
                resource_hash: None,
                resource_spec_hash: None,
                provider: alice_key.clone(),
                receiver: alice_key.clone(),
                resource_quantity: None,
                effort_quantity: None,
                due_date: Timestamp::now(),
                note: Some("on A".to_string()),
                ndo_identity_hash: ndo_a.action_hash.clone(),
            },
        )
        .await;

    let _c_b: ProposeCommitmentOutput = conductors[0]
        .call(
            &cell_alice.zome("zome_gouvernance"),
            "propose_commitment",
            ProposeCommitmentInput {
                action: "Use".to_string(),
                resource_hash: None,
                resource_spec_hash: None,
                provider: alice_key.clone(),
                receiver: alice_key.clone(),
                resource_quantity: None,
                effort_quantity: None,
                due_date: Timestamp::now(),
                note: Some("on B".to_string()),
                ndo_identity_hash: ndo_b.action_hash.clone(),
            },
        )
        .await;

    let on_a: Vec<CommitmentOutput> = conductors[0]
        .call(
            &cell_alice.zome("zome_gouvernance"),
            "get_commitments_for_ndo",
            ndo_a.action_hash.clone(),
        )
        .await;

    assert_eq!(on_a.len(), 1, "exactly one commitment on NDO A");
    assert_eq!(on_a[0].note.as_deref(), Some("on A"));
    assert_eq!(on_a[0].ndo_identity_hash, ndo_a.action_hash);

    let on_b: Vec<CommitmentOutput> = conductors[0]
        .call(
            &cell_alice.zome("zome_gouvernance"),
            "get_commitments_for_ndo",
            ndo_b.action_hash,
        )
        .await;

    assert_eq!(on_b.len(), 1, "exactly one commitment on NDO B");
    assert_eq!(on_b[0].note.as_deref(), Some("on B"));
}

/// Happy-path atomic fulfillment: Alice proposes a commitment with Bob as
/// receiver, Bob calls fulfill_commitment_closure, which synchronously
/// countersigns via Alice (call_remote) and writes event + claim + bilateral
/// PPRs in a single commit. Verifies:
///   - the economic event is readable by its author (Bob)
///   - the claim's fulfilled_by matches the event hash (NOT the commitment
///     hash — this is the pre-existing TODO fix in fulfillment.rs)
///   - both PPR hashes are present and distinct (bilateral issuance)
#[tokio::test(flavor = "multi_thread")]
async fn fulfill_commitment_closure_happy_path() {
    let (conductors, cell_alice, cell_bob) = setup_two_agents().await;
    let alice_key = cell_alice.agent_pubkey().clone();
    let bob_key = cell_bob.agent_pubkey().clone();

    // Alice sets up an NDO + resource spec + economic resource owned by Alice
    // and transfers custody to Bob so the receiver side holds a real resource
    // for the commitment to point at.
    let ndo: NdoOutput = conductors[0]
        .call(
            &cell_alice.zome("zome_resource"),
            "create_ndo",
            NdoInput {
                name: "Pool fulfillment NDO".to_string(),
                property_regime: "Commons".to_string(),
                resource_nature: "Physical".to_string(),
                lifecycle_stage: "Active".to_string(),
                description: None,
                rivalry_override: None,
            },
        )
        .await;

    let spec: CreateResourceSpecificationOutputStub = conductors[0]
        .call(
            &cell_alice.zome("zome_resource"),
            "create_resource_specification",
            ResourceSpecInputStub {
                name: "Pool item spec".to_string(),
                description: "spec for pool fulfillment test".to_string(),
                category: "test".to_string(),
                image_url: None,
                tags: vec![],
                scope: ResourceScope::Network,
                ndo_identity_hash: ndo.action_hash.clone(),
                governance_rules: vec![],
            },
        )
        .await;

    #[derive(Debug, Serialize, Deserialize)]
    struct CreateEconomicResourceOutputStub {
        pub resource_hash: ActionHash,
    }

    let resource: CreateEconomicResourceOutputStub = conductors[0]
        .call(
            &cell_alice.zome("zome_resource"),
            "create_economic_resource",
            EconomicResourceInputStub {
                spec_hash: spec.spec_hash.clone(),
                quantity: Measure::new(1.0, "each"),
                current_location: None,
            },
        )
        .await;

    // Alice proposes a commitment: she is provider, Bob is receiver.
    let commitment: ProposeCommitmentOutput = conductors[0]
        .call(
            &cell_alice.zome("zome_gouvernance"),
            "propose_commitment",
            ProposeCommitmentInput {
                action: "Transfer".to_string(),
                resource_hash: Some(resource.resource_hash.clone()),
                resource_spec_hash: None,
                provider: alice_key.clone(),
                receiver: bob_key.clone(),
                resource_quantity: Some(Measure::new(1.0, "each")),
                effort_quantity: None,
                due_date: Timestamp::now(),
                note: Some("fulfill me".to_string()),
                ndo_identity_hash: ndo.action_hash.clone(),
            },
        )
        .await;

    // Wait for DHT consistency so Bob (the fulfillment caller) sees the
    // commitment entry Alice wrote.
    await_consistency_s(20, [&cell_alice, &cell_bob])
        .await
        .unwrap();

    // Bob fulfills — this triggers call_remote back to Alice for her
    // countersignature. If the init cap grant isn't live or the call fails
    // for any reason, this entire call errors.
    let fulfillment: FulfillCommitmentClosureOutput = conductors[1]
        .call(
            &cell_bob.zome("zome_gouvernance"),
            "fulfill_commitment_closure",
            FulfillCommitmentClosureInput {
                commitment_hash: commitment.commitment_hash.clone(),
                observed_quantity: Measure::new(1.0, "each"),
                resource_state_update: None,
                provider_metrics: PerformanceMetricsStub::good(),
                receiver_metrics: PerformanceMetricsStub::good(),
                note: Some("fulfilled in test".to_string()),
            },
        )
        .await;

    assert_ne!(fulfillment.event_hash, fulfillment.claim_hash);
    assert_ne!(
        fulfillment.ppr.provider_claim_hash,
        fulfillment.ppr.receiver_claim_hash,
        "bilateral PPR must produce two distinct claim hashes"
    );
    assert!(
        fulfillment.resource_update_hash.is_none(),
        "no resource_state_update was requested"
    );

    // Fetch all claims and confirm fulfilled_by = event_hash (the pre-fix
    // behaviour used the commitment hash itself; the closure flow now sets
    // the real event action hash).
    let claims: Vec<ClaimOutput> = conductors[1]
        .call(
            &cell_bob.zome("zome_gouvernance"),
            "get_all_claims",
            (),
        )
        .await;
    let fulfillment_claim = claims
        .into_iter()
        .find(|c| c.fulfilled_by == fulfillment.event_hash)
        .expect("claim with fulfilled_by == event_hash must exist");
    assert_eq!(fulfillment_claim.fulfills, commitment.commitment_hash);

    // Both receipts carry signatures that the PPR validator accepts: the
    // provider's receipt is owned by Alice, the receiver's by Bob.
    for (sig, owner, counterparty) in [
        (
            fulfillment.ppr.provider_claim.bilateral_signature.clone(),
            alice_key.clone(),
            bob_key.clone(),
        ),
        (
            fulfillment.ppr.receiver_claim.bilateral_signature.clone(),
            bob_key.clone(),
            alice_key.clone(),
        ),
    ] {
        let valid: bool = conductors[1]
            .call(
                &cell_bob.zome("zome_gouvernance"),
                "validate_participation_claim_signature",
                ValidateSignatureInputStub {
                    signature: sig,
                    owner,
                    counterparty,
                },
            )
            .await;
        assert!(valid, "both PPR signatures must verify");
    }

    // A fulfilled commitment cannot be fulfilled again.
    let second: Result<FulfillCommitmentClosureOutput, _> = conductors[1]
        .call_fallible(
            &cell_bob.zome("zome_gouvernance"),
            "fulfill_commitment_closure",
            FulfillCommitmentClosureInput {
                commitment_hash: commitment.commitment_hash.clone(),
                observed_quantity: Measure::new(1.0, "each"),
                resource_state_update: None,
                provider_metrics: PerformanceMetricsStub::good(),
                receiver_metrics: PerformanceMetricsStub::good(),
                note: Some("second time".to_string()),
            },
        )
        .await;
    let err = second.expect_err("a second fulfillment must be refused");
    assert!(
        format!("{err:?}").contains("already fulfilled"),
        "unexpected error: {err:?}"
    );
}

/// The commitment's author cannot initiate its fulfillment: the author
/// consented by writing it, the other party consents by initiating, and the
/// author countersigns. Alice wrote the commitment, so Alice calling the
/// closure is refused before anything reaches Bob.
#[tokio::test(flavor = "multi_thread")]
async fn fulfill_commitment_closure_refuses_the_author_as_initiator() {
    let (conductors, cell_alice, cell_bob) = setup_two_agents().await;
    let alice_key = cell_alice.agent_pubkey().clone();
    let bob_key = cell_bob.agent_pubkey().clone();

    let ndo: NdoOutput = conductors[0]
        .call(
            &cell_alice.zome("zome_resource"),
            "create_ndo",
            NdoInput {
                name: "Author initiator NDO".to_string(),
                property_regime: "Commons".to_string(),
                resource_nature: "Physical".to_string(),
                lifecycle_stage: "Active".to_string(),
                description: None,
                rivalry_override: None,
            },
        )
        .await;
    let spec: CreateResourceSpecificationOutputStub = conductors[0]
        .call(
            &cell_alice.zome("zome_resource"),
            "create_resource_specification",
            ResourceSpecInputStub {
                name: "Author initiator spec".to_string(),
                description: "spec".to_string(),
                category: "test".to_string(),
                image_url: None,
                tags: vec![],
                scope: ResourceScope::Network,
                ndo_identity_hash: ndo.action_hash.clone(),
                governance_rules: vec![],
            },
        )
        .await;

    #[derive(Debug, Serialize, Deserialize)]
    struct CreateEconomicResourceOutputStub {
        pub resource_hash: ActionHash,
    }
    let resource: CreateEconomicResourceOutputStub = conductors[0]
        .call(
            &cell_alice.zome("zome_resource"),
            "create_economic_resource",
            EconomicResourceInputStub {
                spec_hash: spec.spec_hash.clone(),
                quantity: Measure::new(1.0, "each"),
                current_location: None,
            },
        )
        .await;
    let commitment: ProposeCommitmentOutput = conductors[0]
        .call(
            &cell_alice.zome("zome_gouvernance"),
            "propose_commitment",
            ProposeCommitmentInput {
                action: "Transfer".to_string(),
                resource_hash: Some(resource.resource_hash.clone()),
                resource_spec_hash: None,
                provider: alice_key.clone(),
                receiver: bob_key.clone(),
                resource_quantity: Some(Measure::new(1.0, "each")),
                effort_quantity: None,
                due_date: Timestamp::now(),
                note: None,
                ndo_identity_hash: ndo.action_hash.clone(),
            },
        )
        .await;

    let attempt: Result<FulfillCommitmentClosureOutput, _> = conductors[0]
        .call_fallible(
            &cell_alice.zome("zome_gouvernance"),
            "fulfill_commitment_closure",
            FulfillCommitmentClosureInput {
                commitment_hash: commitment.commitment_hash.clone(),
                observed_quantity: Measure::new(1.0, "each"),
                resource_state_update: None,
                provider_metrics: PerformanceMetricsStub::good(),
                receiver_metrics: PerformanceMetricsStub::good(),
                note: None,
            },
        )
        .await;
    let err = attempt.expect_err("the author must not initiate the closure");
    assert!(
        format!("{err:?}").contains("did not author"),
        "unexpected error: {err:?}"
    );
}

/// Mirror of a Claim's asserted fields.
#[derive(Debug, Serialize, Deserialize)]
struct ClaimOutput {
    pub fulfills: ActionHash,
    pub fulfilled_by: ActionHash,
}
