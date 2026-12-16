use std::str::FromStr;

use hdi::prelude::*;
// VfAction, NdoLinkType, BeneficiaryRef, BenefitType, BenefitClause are defined in
// nondominium_shared::types so coordinator zomes and Sweettest test crates can import
// them directly without WASM-crate dependency constraints.
pub use nondominium_shared::types::{
  BeneficiaryRef, BenefitClause, BenefitRecipient, BenefitType, LegalStewardRef, LifecycleStage,
  Measure, NdoLinkType, PropertyRegime, ResourceNature, Rivalry, SettlementDestination, VfAction,
};

pub mod ppr;
pub use ppr::*;

#[hdk_entry_helper]
#[derive(Clone, PartialEq)]
pub struct ValidationReceipt {
  pub validator: AgentPubKey,
  pub validated_item: ActionHash, // Link to the item being validated (Resource, Event, etc.)
  pub validation_type: String, // e.g., "resource_approval", "process_validation", "identity_verification"
  pub approved: bool,
  pub notes: Option<String>,
  pub validated_at: Timestamp,
}

#[hdk_entry_helper]
#[derive(Clone, PartialEq)]
pub struct EconomicEvent {
  pub action: VfAction,
  pub provider: AgentPubKey,
  pub receiver: AgentPubKey,
  pub resource_inventoried_as: ActionHash, // Link to the EconomicResource
  pub affects: ActionHash,                 // Link to the EconomicResource that is affected
  /// ValueFlows `resourceQuantity` as a shared `Measure`. Replaces the previous
  /// flattened `resource_quantity: f64` so Intent / Commitment / Event / Claim
  /// all carry the same `{ numerical_value, has_unit }` shape.
  pub resource_quantity: Measure,
  pub event_time: Timestamp,
  pub note: Option<String>,
  /// Direct pointer to Layer 0 for action-constraint evaluation.
  pub ndo_identity_hash: ActionHash,
}

#[hdk_entry_helper]
#[derive(Clone, PartialEq)]
pub struct Commitment {
  pub action: VfAction,
  pub provider: AgentPubKey,
  pub receiver: AgentPubKey,
  pub resource_inventoried_as: Option<ActionHash>, // Link to specific resource if applicable
  pub resource_conforms_to: Option<ActionHash>,    // Link to ResourceSpecification if general
  pub input_of: Option<ActionHash>,                // Optional link to a Process
  /// ValueFlows `resourceQuantity` — how much of the resource the commitment
  /// promises to flow. Optional for commitments whose quantity is implied by
  /// context (e.g. "repair this machine"), present when the flow is countable.
  pub resource_quantity: Option<Measure>,
  /// ValueFlows `effortQuantity` — the labour or time component of the
  /// commitment (e.g. 4 h of mechanic time). Optional and independent of
  /// `resource_quantity`.
  pub effort_quantity: Option<Measure>,
  pub due_date: Timestamp,
  pub note: Option<String>,
  pub committed_at: Timestamp,
  /// Direct pointer to Layer 0 for action-constraint evaluation.
  pub ndo_identity_hash: ActionHash,
}

#[hdk_entry_helper]
#[derive(Clone, PartialEq)]
pub struct Claim {
  pub fulfills: ActionHash,     // Link to the Commitment
  pub fulfilled_by: ActionHash, // Link to the resulting EconomicEvent
  pub claimed_at: Timestamp,
  pub note: Option<String>,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize, SerializedBytes)]
pub enum ResourceValidationStatus {
  Pending,
  Approved,
  Rejected,
}

impl FromStr for ResourceValidationStatus {
  type Err = String;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    match s {
      "pending" => Ok(Self::Pending),
      "approved" => Ok(Self::Approved),
      "rejected" => Ok(Self::Rejected),
      _ => Err(format!("Invalid status type: {}", s)),
    }
  }
}

#[hdk_entry_helper]
#[derive(Clone, PartialEq)]
pub struct ResourceValidation {
  pub resource: ActionHash, // Link to the EconomicResource being validated
  pub validation_scheme: String, // e.g., "2-of-3", "simple_majority"
  pub required_validators: u32,
  pub current_validators: u32,
  pub status: ResourceValidationStatus,
  pub created_at: Timestamp,
  pub updated_at: Timestamp,
}

/// Permanent validated structural link between two NDOs.
/// Created only on EconomicEvent fulfillment. Immutable and undeletable (OVN license).
#[hdk_entry_helper]
#[derive(Clone, PartialEq)]
pub struct NdoHardLink {
  pub from_ndo_identity_hash: ActionHash,
  pub to_ndo_dna_hash: DnaHash,
  pub to_ndo_identity_hash: ActionHash,
  pub link_type: NdoLinkType,
  // EconomicEvent backing this link. REQUIRED for lineage/composition links
  // (Component/DerivedFrom/Supersedes); None for dependency links created at
  // NDO-create time (ProtocolDependency/FirstLayerDependency — REQ-OVN-L-08,
  // REQ-OVN-PROTO-03). Enforced by `link_type.requires_fulfillment()`.
  pub fulfillment_hash: Option<ActionHash>,
  pub created_by: AgentPubKey, // must equal action.author
  pub created_at: Timestamp,
}

/// Peer-validated work contribution on an NDO. VF: vf:EconomicEvent (Work/Modify).
#[hdk_entry_helper]
#[derive(Clone, PartialEq)]
pub struct Contribution {
  pub provider: AgentPubKey,
  pub action: VfAction,
  pub work_log_group_dna_hash: Option<DnaHash>,
  pub work_log_action_hash: Option<ActionHash>,
  pub ndo_identity_hash: ActionHash,
  pub input_of: Option<ActionHash>, // Process ActionHash
  pub note: String,
  pub effort_quantity: Option<f64>, // hours [0.0, 10000.0]
  pub validated_by: Vec<AgentPubKey>, // min 1 AccountableAgent
  pub fulfills: Option<ActionHash>,
  pub has_point_in_time: Timestamp,
  pub validated_at: Timestamp,
}

/// Benefit redistribution agreement. Versioned, AccountableAgent-controlled.
/// VF: vf:Agreement
#[hdk_entry_helper]
#[derive(Clone, PartialEq)]
pub struct Agreement {
  pub ndo_identity_hash: ActionHash,
  pub version: u32, // monotonic, must equal previous.version + 1 on update
  pub clauses: Vec<BenefitClause>,
  pub primary_accountable: Vec<AgentPubKey>,
  pub created_by: AgentPubKey,
  pub created_at: Timestamp,
}

// BenefitClause, BeneficiaryRef, BenefitType are re-exported from nondominium_shared::types
// (see the `pub use` at the top of this file).

// ─── OVN License software-module entries (REQ-OVN-L-06/07, REQ-OVN-PROTO-05) ──

/// Commons Stewardship Grant (REQ-OVN-L-06). Signed when an improvement is accepted
/// into a covered NDO (Commons / Nondominium). It records *stewardship standing*,
/// NOT private copyright co-ownership — the latter would be an enclosure vector and
/// is intentionally not representable. Permanent and undeletable (anti-enclosure).
#[hdk_entry_helper]
#[derive(Clone, PartialEq)]
pub struct CommonsStewardshipGrant {
  pub ndo_identity_hash: ActionHash,
  pub contribution_hashes: Vec<ActionHash>,
  pub author: AgentPubKey, // contributor whose work is being granted into the commons
  pub grant_terms_hash: String, // hash of the grant terms text/version
  pub legal_steward: LegalStewardRef,
  pub settlement_destination: SettlementDestination,
  pub signed_at: Timestamp,
}

/// Legal steward role for a covered NDO (REQ-OVN-L-07). Separable capacities:
/// initiate / hold standing / receive funds. Re-designable (updatable).
#[hdk_entry_helper]
#[derive(Clone, PartialEq)]
pub struct LegalStewardRole {
  pub ndo_identity_hash: ActionHash,
  pub stewards: LegalStewardRef,
  pub can_initiate: bool,
  pub can_hold_standing: bool,
  pub receive_funds_destination: SettlementDestination,
  pub designated_by: AgentPubKey,
  pub designated_at: Timestamp,
}

/// Benefit receipt (REQ-OVN-PROTO-05). Recording a currency inflow to a Group or
/// NDO is the trigger point for the dual-level BRA / Layer 1 pool. The actual
/// redistribution (pool hops) is a Phase B seam — see `benefit_receipt.rs`.
/// Permanent and undeletable (audit trail).
#[hdk_entry_helper]
#[derive(Clone, PartialEq)]
pub struct BenefitReceipt {
  pub recipient: BenefitRecipient,
  pub amount: f64,
  pub currency: String,
  pub received_at: Timestamp,
  pub source_event: Option<ActionHash>,
  pub recorded_by: AgentPubKey,
}

#[hdk_entry_types]
#[unit_enum(UnitEntryTypes)]
#[derive(Serialize, Deserialize, SerializedBytes)]
pub enum EntryTypes {
  ValidationReceipt(ValidationReceipt),
  EconomicEvent(EconomicEvent),
  Commitment(Commitment),
  Claim(Claim),
  ResourceValidation(ResourceValidation),
  #[entry_type(visibility = "private")]
  PrivateParticipationClaim(PrivateParticipationClaim),
  // NDO federation extensions (issue #100)
  NdoHardLink(NdoHardLink),
  Contribution(Contribution),
  Agreement(Agreement),
  // OVN License software module (REQ-OVN-L-06/07, REQ-OVN-PROTO-05)
  CommonsStewardshipGrant(CommonsStewardshipGrant),
  LegalStewardRole(LegalStewardRole),
  BenefitReceipt(BenefitReceipt),
}

#[hdk_link_types]
pub enum LinkTypes {
  ValidatedItemToReceipt,
  ResourceToValidation,
  CommitmentToClaim,
  ResourceToEvent,
  AllValidationReceipts,
  AllEconomicEvents,
  AllCommitments,
  AllClaims,
  AllResourceValidations,
  // PPR-related links
  AgentToPrivateParticipationClaims,
  EventToPrivateParticipationClaims,
  CommitmentToPrivateParticipationClaims,
  ResourceToPrivateParticipationClaims,
  // NDO federation links (issue #100)
  NdoToHardLinks,         // from_ndo_identity_hash -> NdoHardLink
  HardLinkByType,         // Path("ndo.hardlink.{NdoLinkType}") -> NdoHardLink
  NdoToContributions,     // ndo_identity_hash -> Contribution
  AgentToContributions,   // provider AgentPubKey -> Contribution
  ContributionToEvent,    // Contribution -> EconomicEvent
  NdoToAgreement,         // ndo_identity_hash -> Agreement (latest)
  AgreementUpdates,       // Agreement -> Agreement (version chain)
  // Commitment Pool protocol: lets anyone (including a Group DNA via
  // CommitmentAnchor) list every commitment attached to an NDO without
  // scanning `AllCommitments` across the whole network.
  NdoToCommitments,       // ndo_identity_hash -> Commitment
  // OVN License software module (REQ-OVN-L-06/07, REQ-OVN-PROTO-05)
  NdoToStewardshipGrant,  // ndo_identity_hash -> CommonsStewardshipGrant
  AgentToStewardshipGrant, // author AgentPubKey -> CommonsStewardshipGrant
  NdoToLegalSteward,      // ndo_identity_hash -> LegalStewardRole (latest)
  LegalStewardUpdates,    // LegalStewardRole -> LegalStewardRole (re-designation chain)
  NdoToBenefitReceipt,    // ndo_identity_hash -> BenefitReceipt
  GroupToBenefitReceipt,  // group hash -> BenefitReceipt
}

#[hdk_extern]
pub fn genesis_self_check(_data: GenesisSelfCheckData) -> ExternResult<ValidateCallbackResult> {
  Ok(ValidateCallbackResult::Valid)
}

pub fn validate_agent_joining(
  _agent_pub_key: AgentPubKey,
  _membrane_proof: &MembraneProof,
) -> ExternResult<ValidateCallbackResult> {
  // For this proof of concept, access is permissionless
  Ok(ValidateCallbackResult::Valid)
}

#[hdk_extern]
pub fn validate(op: Op) -> ExternResult<ValidateCallbackResult> {
  // Phase 1: validate create/update entry content via StoreEntry
  if let FlatOp::CreateEntry(store_entry) = op.flattened::<EntryTypes, LinkTypes>()? {
    match store_entry {
      OpEntry::CreateEntry { app_entry, action } => match app_entry {
        EntryTypes::PrivateParticipationClaim(claim) => {
          return validate_private_participation_claim(claim);
        }
        EntryTypes::NdoHardLink(link) => {
          return validate_create_ndo_hard_link(link, action);
        }
        EntryTypes::Contribution(c) => {
          return validate_create_contribution(c, action);
        }
        EntryTypes::Agreement(a) => {
          return validate_create_agreement(a, action);
        }
        EntryTypes::EconomicEvent(event) => {
          return validate_create_economic_event(&event, action.author());
        }
        EntryTypes::Commitment(commitment) => {
          return validate_create_commitment(&commitment, action.author());
        }
        EntryTypes::CommonsStewardshipGrant(g) => {
          return validate_create_commons_stewardship_grant(&g, action.author());
        }
        EntryTypes::LegalStewardRole(r) => {
          return validate_create_legal_steward_role(&r, action.author());
        }
        EntryTypes::BenefitReceipt(b) => {
          return validate_create_benefit_receipt(&b, action.author());
        }
        _ => {}
      },
      OpEntry::UpdateEntry { app_entry, .. } => match app_entry {
        EntryTypes::NdoHardLink(_) => {
          return Ok(ValidateCallbackResult::Invalid(
            "NdoHardLink entries are immutable and cannot be updated".to_string(),
          ));
        }
        EntryTypes::Agreement(a) => {
          // Author check is not applicable here (action is Update, not Create).
          // Validate only the content; the StoreRecord arm enforces version monotonicity
          // and ndo_identity_hash immutability.
          return validate_agreement_content(&a);
        }
        EntryTypes::CommonsStewardshipGrant(_) => {
          return Ok(ValidateCallbackResult::Invalid(
            "CommonsStewardshipGrant entries are permanent and cannot be updated (anti-enclosure)"
              .to_string(),
          ));
        }
        EntryTypes::BenefitReceipt(_) => {
          return Ok(ValidateCallbackResult::Invalid(
            "BenefitReceipt entries are immutable audit records and cannot be updated".to_string(),
          ));
        }
        EntryTypes::LegalStewardRole(r) => {
          // Re-designation is allowed; content is re-validated. The StoreRecord arm
          // enforces ndo_identity_hash immutability across the update chain.
          return validate_legal_steward_role_content(&r);
        }
        _ => {}
      },
      _ => {}
    }
  }

  // Phase 2: validate deletes and update version constraints via StoreRecord
  if let FlatOp::CreateRecord(store_record) = op.flattened::<EntryTypes, LinkTypes>()? {
    match store_record {
      OpRecord::DeleteEntry { action } => {
        let original_record = must_get_valid_record(action.deletes_address.clone())?;
        let creation_action: TypedAction<EntryCreationData> =
          match original_record.action().clone().try_into() {
            Ok(a) => a,
            Err(_) => return Ok(ValidateCallbackResult::Valid),
          };
        let app_entry_type = match creation_action.entry_type() {
          EntryType::App(t) => t,
          _ => return Ok(ValidateCallbackResult::Valid),
        };
        let entry = match original_record.entry().as_option() {
          Some(e) => e,
          None => return Ok(ValidateCallbackResult::Valid),
        };
        let original_app_entry = EntryTypes::deserialize_from_type(
          *app_entry_type.zome_index,
          app_entry_type.entry_index,
          entry,
        )?;
        match original_app_entry {
          Some(EntryTypes::NdoHardLink(_)) => {
            return Ok(ValidateCallbackResult::Invalid(
              "NdoHardLink entries are permanent and cannot be deleted (OVN license requirement)"
                .to_string(),
            ));
          }
          Some(EntryTypes::Agreement(_)) => {
            return Ok(ValidateCallbackResult::Invalid(
              "Agreement entries cannot be deleted; supersede via versioned update".to_string(),
            ));
          }
          Some(EntryTypes::CommonsStewardshipGrant(_)) => {
            return Ok(ValidateCallbackResult::Invalid(
              "CommonsStewardshipGrant entries are permanent and cannot be deleted (anti-enclosure)"
                .to_string(),
            ));
          }
          Some(EntryTypes::BenefitReceipt(_)) => {
            return Ok(ValidateCallbackResult::Invalid(
              "BenefitReceipt entries are permanent audit records and cannot be deleted".to_string(),
            ));
          }
          _ => {}
        }
      }
      OpRecord::UpdateEntry { app_entry, action, .. } => {
        if let EntryTypes::LegalStewardRole(ref updated) = app_entry {
          let original_record = must_get_valid_record(action.original_action_address.clone())?;
          let creation_action: TypedAction<EntryCreationData> =
            match original_record.action().clone().try_into() {
              Ok(a) => a,
              Err(_) => return Ok(ValidateCallbackResult::Valid),
            };
          let app_entry_type = match creation_action.entry_type() {
            EntryType::App(t) => t,
            _ => return Ok(ValidateCallbackResult::Valid),
          };
          let entry = match original_record.entry().as_option() {
            Some(e) => e,
            None => return Ok(ValidateCallbackResult::Valid),
          };
          if let Some(EntryTypes::LegalStewardRole(original)) = EntryTypes::deserialize_from_type(
            *app_entry_type.zome_index,
            app_entry_type.entry_index,
            entry,
          )? {
            if updated.ndo_identity_hash != original.ndo_identity_hash {
              return Ok(ValidateCallbackResult::Invalid(
                "ndo_identity_hash is immutable on LegalStewardRole".to_string(),
              ));
            }
          }
        }
        if let EntryTypes::Agreement(updated) = app_entry {
          let original_record = must_get_valid_record(action.original_action_address.clone())?;
          let creation_action: TypedAction<EntryCreationData> =
            match original_record.action().clone().try_into() {
              Ok(a) => a,
              Err(_) => return Ok(ValidateCallbackResult::Valid),
            };
          let app_entry_type = match creation_action.entry_type() {
            EntryType::App(t) => t,
            _ => return Ok(ValidateCallbackResult::Valid),
          };
          let entry = match original_record.entry().as_option() {
            Some(e) => e,
            None => return Ok(ValidateCallbackResult::Valid),
          };
          if let Some(EntryTypes::Agreement(original)) = EntryTypes::deserialize_from_type(
            *app_entry_type.zome_index,
            app_entry_type.entry_index,
            entry,
          )? {
            if updated.ndo_identity_hash != original.ndo_identity_hash {
              return Ok(ValidateCallbackResult::Invalid(
                "ndo_identity_hash is immutable".to_string(),
              ));
            }
            if updated.version != original.version + 1 {
              return Ok(ValidateCallbackResult::Invalid(
                "Agreement version must equal previous.version + 1".to_string(),
              ));
            }
          }
        }
      }
      _ => {}
    }
  }

  Ok(ValidateCallbackResult::Valid)
}

fn validate_create_ndo_hard_link(
  link: NdoHardLink,
  action: TypedAction<CreateData>,
) -> ExternResult<ValidateCallbackResult> {
  if link.created_by != *action.author() {
    return Ok(ValidateCallbackResult::Invalid(
      "created_by must equal action.author".to_string(),
    ));
  }
  // Lineage/composition links must carry a backing EconomicEvent; dependency
  // links (ProtocolDependency/FirstLayerDependency) are created at NDO-create
  // time and must not (REQ-OVN-L-08, REQ-OVN-PROTO-03).
  if link.link_type.requires_fulfillment() {
    if link.fulfillment_hash.is_none() {
      return Ok(ValidateCallbackResult::Invalid(format!(
        "{} hard link requires a backing fulfillment_hash",
        link.link_type
      )));
    }
  } else if link.fulfillment_hash.is_some() {
    return Ok(ValidateCallbackResult::Invalid(format!(
      "{} hard link must not carry a fulfillment_hash",
      link.link_type
    )));
  }
  Ok(ValidateCallbackResult::Valid)
}

fn validate_create_contribution(c: Contribution, action: TypedAction<CreateData>) -> ExternResult<ValidateCallbackResult> {
  if c.provider != *action.author() {
    return Ok(ValidateCallbackResult::Invalid(
      "provider must equal action.author".to_string(),
    ));
  }
  match c.action {
    VfAction::Work | VfAction::Modify | VfAction::Cite => {}
    _ => return Ok(ValidateCallbackResult::Invalid(
      "Contribution.action must be Work, Modify, or Cite".to_string(),
    )),
  }
  if c.validated_by.is_empty() {
    return Ok(ValidateCallbackResult::Invalid(
      "validated_by must contain at least one AccountableAgent".to_string(),
    ));
  }
  if c.note.trim().is_empty() {
    return Ok(ValidateCallbackResult::Invalid("note cannot be empty".to_string()));
  }
  if let Some(hours) = c.effort_quantity {
    if !(0.0..=10000.0).contains(&hours) {
      return Ok(ValidateCallbackResult::Invalid(
        "effort_quantity must be in [0.0, 10000.0]".to_string(),
      ));
    }
  }
  Ok(ValidateCallbackResult::Valid)
}

fn validate_agreement_content(a: &Agreement) -> ExternResult<ValidateCallbackResult> {
  if a.primary_accountable.is_empty() {
    return Ok(ValidateCallbackResult::Invalid(
      "primary_accountable must contain at least one agent".to_string(),
    ));
  }
  for clause in &a.clauses {
    if !(0.0..=100.0).contains(&clause.share_percent) {
      return Ok(ValidateCallbackResult::Invalid(
        "each clause.share_percent must be in [0.0, 100.0]".to_string(),
      ));
    }
  }
  let total: f64 = a.clauses.iter().map(|c| c.share_percent).sum();
  if total > 100.0 {
    return Ok(ValidateCallbackResult::Invalid(
      "sum of clause.share_percent must not exceed 100.0".to_string(),
    ));
  }
  Ok(ValidateCallbackResult::Valid)
}

fn validate_create_agreement(a: Agreement, action: TypedAction<CreateData>) -> ExternResult<ValidateCallbackResult> {
  if a.created_by != *action.author() {
    return Ok(ValidateCallbackResult::Invalid(
      "created_by must equal action.author".to_string(),
    ));
  }
  validate_agreement_content(&a)
}

// ─── OVN License software-module validators (REQ-OVN-L-06/07, REQ-OVN-PROTO-05) ─

fn validate_create_commons_stewardship_grant(
  g: &CommonsStewardshipGrant,
  author: &AgentPubKey,
) -> ExternResult<ValidateCallbackResult> {
  if g.author != *author {
    return Ok(ValidateCallbackResult::Invalid(
      "author must equal action.author".to_string(),
    ));
  }
  if g.grant_terms_hash.trim().is_empty() {
    return Ok(ValidateCallbackResult::Invalid(
      "grant_terms_hash cannot be empty".to_string(),
    ));
  }
  if g.contribution_hashes.is_empty() {
    return Ok(ValidateCallbackResult::Invalid(
      "contribution_hashes must reference at least one accepted contribution".to_string(),
    ));
  }
  // REQ-OVN-L-06: a commons stewardship grant only applies to covered NDOs
  // (Commons / Nondominium). A Private-regime NDO cannot receive a commons grant,
  // and LegalStewardRef cannot express private ownership of a Nondominium NDO —
  // so private copyright co-ownership is not representable as the standing mechanism.
  let ndi = fetch_ndo_classification(&g.ndo_identity_hash)?;
  match ndi.property_regime {
    PropertyRegime::Commons | PropertyRegime::Nondominium => {}
    _ => {
      return Ok(ValidateCallbackResult::Invalid(
        "CommonsStewardshipGrant requires a Commons or Nondominium NDO (no private ownership)"
          .to_string(),
      ))
    }
  }
  Ok(ValidateCallbackResult::Valid)
}

fn validate_legal_steward_role_content(
  r: &LegalStewardRole,
) -> ExternResult<ValidateCallbackResult> {
  if !(r.can_initiate || r.can_hold_standing) {
    return Ok(ValidateCallbackResult::Invalid(
      "LegalStewardRole must grant at least one of can_initiate / can_hold_standing".to_string(),
    ));
  }
  Ok(ValidateCallbackResult::Valid)
}

fn validate_create_legal_steward_role(
  r: &LegalStewardRole,
  author: &AgentPubKey,
) -> ExternResult<ValidateCallbackResult> {
  if r.designated_by != *author {
    return Ok(ValidateCallbackResult::Invalid(
      "designated_by must equal action.author".to_string(),
    ));
  }
  validate_legal_steward_role_content(r)
}

fn validate_create_benefit_receipt(
  b: &BenefitReceipt,
  author: &AgentPubKey,
) -> ExternResult<ValidateCallbackResult> {
  if b.recorded_by != *author {
    return Ok(ValidateCallbackResult::Invalid(
      "recorded_by must equal action.author".to_string(),
    ));
  }
  if !(b.amount > 0.0) {
    return Ok(ValidateCallbackResult::Invalid(
      "amount must be positive".to_string(),
    ));
  }
  if b.currency.trim().is_empty() {
    return Ok(ValidateCallbackResult::Invalid(
      "currency cannot be empty".to_string(),
    ));
  }
  Ok(ValidateCallbackResult::Valid)
}

/// Validate a Private Participation Claim entry
pub fn validate_private_participation_claim(
  claim: PrivateParticipationClaim,
) -> ExternResult<ValidateCallbackResult> {
  // Validate performance metrics
  if let Err(e) = claim.performance_metrics.validate() {
    return Ok(ValidateCallbackResult::Invalid(format!(
      "Invalid performance metrics: {}",
      e
    )));
  }

  // For now, skip timestamp validation in integrity zome since sys_time() is not available
  // This validation would be done in the coordinator zome

  // Validate claim type description exists (ensures enum is valid)
  let _description = claim.claim_type.description();

  Ok(ValidateCallbackResult::Valid)
}

/// Wire mirror of Layer 0 classification fields (SerializedBytes for integrity decode).
#[derive(Debug, Clone, Serialize, Deserialize, SerializedBytes)]
struct NdoClassificationWire {
  property_regime: PropertyRegime,
  resource_nature: ResourceNature,
  lifecycle_stage: LifecycleStage,
  rivalry_override: Option<Rivalry>,
}

/// Fetch Layer 0 classification via direct entry read (deterministic; no get_links).
fn fetch_ndo_classification(
  ndo_identity_hash: &ActionHash,
) -> ExternResult<nondominium_shared::io::governance::NdoClassificationView> {
  use nondominium_shared::io::governance::NdoClassificationView;
  let record = must_get_valid_record(ndo_identity_hash.clone())?;
  let wire: NdoClassificationWire = record
    .entry()
    .to_app_option()
    .map_err(|e| {
      wasm_error!(WasmErrorInner::Guest(format!(
        "Failed to deserialize NondominiumIdentity classification: {:?}",
        e
      )))
    })?
    .ok_or(wasm_error!(WasmErrorInner::Guest(
      "NondominiumIdentity entry not found for ndo_identity_hash".to_string()
    )))?;
  Ok(NdoClassificationView {
    property_regime: wire.property_regime,
    resource_nature: wire.resource_nature,
    lifecycle_stage: wire.lifecycle_stage,
    rivalry_override: wire.rivalry_override,
  })
}

fn validate_action_against_ndo(
  ndo_identity_hash: &ActionHash,
  action: &VfAction,
) -> ExternResult<ValidateCallbackResult> {
  use nondominium_shared::constraints::{
    check_action_permitted, hard_violation_message, ConstraintSeverity, ResourceClassification,
  };

  let ndi = fetch_ndo_classification(ndo_identity_hash)?;
  let ctx = ResourceClassification {
    resource_nature: ndi.resource_nature,
    property_regime: ndi.property_regime,
    lifecycle_stage: Some(ndi.lifecycle_stage),
    rivalry_override: ndi.rivalry_override,
  };
  let hard: Vec<_> = check_action_permitted(&ctx, action)
    .into_iter()
    .filter(|v| v.severity == ConstraintSeverity::Hard)
    .collect();
  if !hard.is_empty() {
    return Ok(ValidateCallbackResult::Invalid(hard_violation_message(&hard)));
  }
  Ok(ValidateCallbackResult::Valid)
}

fn validate_create_economic_event(
  event: &EconomicEvent,
  _author: &AgentPubKey,
) -> ExternResult<ValidateCallbackResult> {
  if let Err(e) = event.resource_quantity.validate() {
    return Ok(ValidateCallbackResult::Invalid(format!(
      "EconomicEvent resource_quantity invalid: {e}"
    )));
  }
  validate_action_against_ndo(&event.ndo_identity_hash, &event.action)
}

fn validate_create_commitment(
  commitment: &Commitment,
  _author: &AgentPubKey,
) -> ExternResult<ValidateCallbackResult> {
  if let Some(ref m) = commitment.resource_quantity {
    if let Err(e) = m.validate() {
      return Ok(ValidateCallbackResult::Invalid(format!(
        "Commitment resource_quantity invalid: {e}"
      )));
    }
  }
  if let Some(ref m) = commitment.effort_quantity {
    if let Err(e) = m.validate() {
      return Ok(ValidateCallbackResult::Invalid(format!(
        "Commitment effort_quantity invalid: {e}"
      )));
    }
  }
  validate_action_against_ndo(&commitment.ndo_identity_hash, &commitment.action)
}
