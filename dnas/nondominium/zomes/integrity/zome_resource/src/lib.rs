use hdi::prelude::*;
pub use nondominium_shared::types::{
  DigitalLocatorKind, IdentificationPattern, InventoryIntent, LicenseKind, LifecycleStage, Measure,
  NdoDnaProperties, OperationalState, PropertyRegime, ResourceNature, ResourceScope, Rivalry,
};
pub use nondominium_shared::rule_data::RuleData;

// LifecycleStage, PropertyRegime, ResourceNature, OperationalState are re-exported from
// nondominium_shared::types
// (see the `pub use` at the top of this file). Both DNAs share the same definitions, eliminating
// the duplication that previously existed between this file and zome_lobby_integrity.

#[hdk_entry_helper]
#[derive(Clone, PartialEq)]
pub struct ResourceSpecification {
  pub name: String,
  pub description: String,
  pub category: String, // For efficient categorized queries (like ServiceType)
  pub image_url: Option<String>,
  pub tags: Vec<String>, // For flexible discovery and filtering
  pub is_active: bool,   // For filtering active vs inactive specs
  /// Visibility / discovery scope (mutable). Project-scoped specs skip the global
  /// AllResourceSpecifications anchor. Network currently behaves as Public at the
  /// DHT-anchor level until network-layer federation exists.
  pub scope: ResourceScope,
  /// Immutable pointer to the Layer 0 NondominiumIdentity this spec activates.
  /// Always the *original* create_ndo action hash — the stable identity.
  pub ndo_identity_hash: ActionHash,
  /// The NDO action the author observed when activating Layer 1.
  ///
  /// `lifecycle_stage` is mutable, and Holochain integrity cannot resolve "the
  /// latest state" — walking an update chain *forward* is non-deterministic
  /// because the chain keeps growing. Walking *backward* is deterministic, so
  /// the author names the state they saw and validation proves that state
  /// belongs to `ndo_identity_hash` before gating on its stage.
  ///
  /// Equal to `ndo_identity_hash` when the NDO has never been updated.
  pub ndo_state_hash: ActionHash,
  /// Inventory foreshadow (ValueFlows) — additive; None for legacy entries.
  #[serde(default)]
  pub inventory_intent: Option<InventoryIntent>,
  #[serde(default)]
  pub identification_pattern: Option<IdentificationPattern>,
  #[serde(default)]
  pub default_unit: Option<String>,
  #[serde(default)]
  pub substitutable: Option<bool>,
  /// Digital location foreshadow — additive; None for legacy / non-digital kinds.
  #[serde(default)]
  pub digital_locator_kind: Option<DigitalLocatorKind>,
  #[serde(default)]
  pub digital_locator: Option<String>,
}

#[hdk_entry_helper]
#[derive(Clone, PartialEq)]
pub struct GovernanceRule {
  pub rule_data: RuleData,
  pub enforced_by: Option<String>, // Role required to enforce this rule
  /// Direct pointer to Layer 0 — required for constraint evaluation context.
  pub ndo_identity_hash: ActionHash,
  /// Denormalized from Layer 0 (immutable source) — enables zero-DHT-read validation.
  pub property_regime: PropertyRegime,
  pub resource_nature: ResourceNature,
  pub rivalry_override: Option<Rivalry>,
}

#[hdk_entry_helper]
#[derive(Clone, PartialEq)]
pub struct EconomicResource {
  /// Current inventoried quantity. ValueFlows models this as a `Measure`
  /// (numericalValue + hasUnit); keeping it as its own type lets Commitments,
  /// Events, and Resources share the same shape and keeps the wire format
  /// aligned with hREA / Grassroots-side tooling.
  pub quantity: Measure,
  pub custodian: AgentPubKey, // The Primary Accountable Agent holding the resource
  pub current_location: Option<String>, // Physical or virtual location TODO: use an enum
  pub operational_state: OperationalState,
}

// NDO Layer 0 — NondominiumIdentity (REQ-NDO-L0-01, REQ-NDO-L0-07)
// The permanent identity anchor of a resource. Exists from the moment of conception through
// end-of-life. Most fields are immutable after creation; three are conditionally mutable:
//   lifecycle_stage    — changes on every transition (REQ-NDO-L0-04)
//   successor_ndo_hash — set once when entering Deprecated (REQ-NDO-LC-06)
//   hibernation_origin — set on → Hibernating, cleared on Hibernating → (see §5.3)
// The original ActionHash from create_ndo is the stable Layer 0 identity for all time.
// See: documentation/requirements/ndo_prima_materia.md §4.2 and §9.1
#[hdk_entry_helper]
#[derive(Clone, PartialEq)]
pub struct NondominiumIdentity {
  pub name: String,
  pub initiator: AgentPubKey,
  pub property_regime: PropertyRegime,
  pub resource_nature: ResourceNature,
  pub lifecycle_stage: LifecycleStage,
  pub created_at: Timestamp,
  // Immutable after creation. REQ-NDO-L0-04 is stricter than the spec strictly requires here;
  // description is frozen intentionally to prevent retroactive reframing of the resource's
  // original intent. Post-MVP: consider a separate mutable `notes` field if editorial
  // corrections are needed without altering the canonical identity record.
  pub description: Option<String>,
  /// Optional override of `ResourceNature::default_rivalry()`. Immutable after creation.
  /// Use when nature's default is wrong (e.g. rivalrous Service slot).
  pub rivalry_override: Option<Rivalry>,
  // Required when lifecycle_stage == Deprecated (REQ-NDO-LC-06).
  // Set exactly once during the Deprecated transition; immutable once set.
  // #[serde(default)] ensures existing pre-field records deserialize to None.
  //
  // Note: the spec (§8.1) does not include this field — successor relationship is
  // spec-defined as a link only (NdoToSuccessor). This implementation stores it as both
  // a field AND a link, making the successor inspectable on the entry without a link
  // traversal. The NdoToSuccessor link is still created for graph-query compatibility.
  // See PR #80 Decisions table.
  #[serde(default)]
  pub successor_ndo_hash: Option<ActionHash>,
  // Records the stage that was active immediately before entering Hibernating.
  // Set by the coordinator on → Hibernating; cleared on Hibernating → (any stage).
  // Always None in non-Hibernating states. Enables "Hibernating → {origin}" resume
  // semantics so a paused resource returns to exactly where it was.
  // #[serde(default)] ensures forward-compatibility with pre-field records.
  #[serde(default)]
  pub hibernation_origin: Option<LifecycleStage>,
}

// NDO membership — makes participation in an NDO explicit and listable.
//
// IMPORTANT: this is NOT an access grant. Under the per-NDO-cell model (ADR-010 model A) an
// agent must already hold the cloned NDO cell to read the NDO at all, so cell possession is
// what confers access. NdoMembership records that the agent has *declared* participation, so
// other members can enumerate who is taking part. Nothing may treat its absence as a read
// denial. See ndo_membership.rs in the coordinator.
//
// The joining agent is the action author; join timestamp comes from the action header —
// neither is stored in the entry (same convention as GroupMembership in the group DNA).
#[hdk_entry_helper]
#[derive(Clone, PartialEq)]
pub struct NdoMembership {
  pub ndo_identity_hash: ActionHash,
  pub role: Option<String>,
}

// License binding — the general license model (REQ-OVN-L-01; OVN License is one
// `LicenseKind`). A binding attaches a license to a Digital/Hybrid NDO's digital
// face. It is a SEPARATE, linked, versionable entry so that:
//   * Layer 0 (NondominiumIdentity) stays immutable and DnaHash-bound (ADR-013).
//   * A license can be re-bound (relicensing) WITHOUT touching Layer 0, under the
//     anti-enclosure ratchet in `validate_update_license_binding`: opening-only,
//     and an irrevocable (OVN) / Nondominium binding is frozen (REQ-OVN-L-06).
//
// `spdx_id` is repository metadata only and MUST NOT be presented as an
// SPDX-listed / OSI-approved identifier (REQ-OVN-L-01). The human-readable
// license file remains primary. `coverage_explicit` records that coverage was
// intentional — presence of a binding alone is not legal coverage.
#[hdk_entry_helper]
#[derive(Clone, PartialEq)]
pub struct LicenseBinding {
  /// Layer 0 identity this binding covers (immutable).
  pub ndo_identity_hash: ActionHash,
  pub kind: LicenseKind,
  /// Human license identity, e.g. "OVN-License", "MIT", "CC-BY-SA-4.0".
  pub license_id: String,
  /// Version string of the license text, e.g. "OVN-license-0.1".
  pub license_version: String,
  /// Repository-metadata SPDX short id (custom `LicenseRef` allowed). Metadata only.
  pub spdx_id: Option<String>,
  /// True = intentionally covered. Presence of a binding alone ≠ legal coverage.
  pub coverage_explicit: bool,
  pub bound_by: AgentPubKey,
  pub bound_at: Timestamp,
  pub note: Option<String>,
}

#[hdk_entry_types]
#[unit_enum(UnitEntryTypes)]
#[derive(Serialize, Deserialize, SerializedBytes)]
pub enum EntryTypes {
  ResourceSpecification(ResourceSpecification),
  EconomicResource(EconomicResource),
  GovernanceRule(GovernanceRule),
  NondominiumIdentity(NondominiumIdentity),
  NdoMembership(NdoMembership),
  LicenseBinding(LicenseBinding),
}

#[hdk_link_types]
#[derive(Serialize, Deserialize)]
pub enum LinkTypes {
  // Discovery anchors (inspired by Requests & Offers patterns)
  AllResourceSpecifications,
  AllEconomicResources,
  AllGovernanceRules,

  // NDO Layer 0 discovery anchors (REQ-NDO-L0-05, REQ-NDO-L0-07)
  AllNdos,    // global anchor: "ndo_identities" path → NondominiumIdentity action hashes
  AgentToNdo, // initiator pubkey → NondominiumIdentity action hashes

  // NDO Layer 0 categorization anchors for filtered discovery (REQ-NDO-L0-05, issue #75)
  // anchor path pattern: "ndo.lifecycle.{Stage:?}" / "ndo.nature.{Nature:?}" / "ndo.regime.{Regime:?}"
  NdoByLifecycleStage, // Path("ndo.lifecycle.{stage}") → NondominiumIdentity action hashes
  NdoByNature,         // Path("ndo.nature.{nature}")   → NondominiumIdentity action hashes
  NdoByPropertyRegime, // Path("ndo.regime.{regime}")   → NondominiumIdentity action hashes

  // NDO Layer 0 lifecycle links
  // NDO membership links (one NDO = one cloned cell)
  NdoToMembers, // NondominiumIdentity action hash → NdoMembership
  MemberToNdos, // member AgentPubKey → NondominiumIdentity action hash (duplicate-join guard)

  NdoToSuccessor, // deprecated NDO action hash → successor NondominiumIdentity (REQ-NDO-LC-06)
  NdoToTransitionEvent, // NDO action hash → EconomicEvent that triggered the transition (REQ-NDO-L0-05)
  // Link only; full event validation deferred (integrity cannot
  // cross-zome call to zome_gouvernance)

  // NDO Layer 1 activation: Layer 0 → ResourceSpecification
  NdoToSpecification,

  // License binding (REQ-OVN-L-01): Layer 0 → LicenseBinding, and the binding's
  // update chain for relicensing history (anti-enclosure ratchet).
  NdoToLicense,
  LicenseBindingUpdates,

  // Hierarchical linking for efficient queries
  SpecificationToResource,       // ResourceSpec -> EconomicResource
  CustodianToResource,           // Agent -> Resources they custody
  SpecificationToGovernanceRule, // ResourceSpec -> GovernanceRules

  // Agent-centric patterns (from R&O)
  AgentToOwnedSpecs,       // Agent -> ResourceSpecs they created
  AgentToManagedResources, // Agent -> Resources they manage
  AgentToOwnedRules,       // Agent -> GovernanceRules they created

  // Service-type patterns (inspired by R&O ServiceType queries)
  SpecsByCategory,     // Category -> ResourceSpecs
  ResourcesByLocation, // Location -> EconomicResources
  // Lifecycle faceting for NDO identity is served by NdoByLifecycleStage (Layer 0).
  ResourcesByOperationalState, // OperationalState -> EconomicResource action hashes

  // Governance patterns
  RulesByType,          // RuleType -> GovernanceRules
  ResourceToValidation, // EconomicResource -> ValidationRecords

  // Update patterns (following person zome)
  ResourceSpecificationUpdates, // Original -> Updated ResourceSpec
  EconomicResourceUpdates,      // Original -> Updated EconomicResource
  GovernanceRuleUpdates,        // Original -> Updated GovernanceRule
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
  match op.flattened::<EntryTypes, LinkTypes>()? {
    FlatOp::CreateEntry(store_entry) => match store_entry {
      OpEntry::CreateEntry { app_entry, action } => match app_entry {
        EntryTypes::ResourceSpecification(spec) => {
          validate_create_resource_spec(&spec, action.author())
        }
        EntryTypes::EconomicResource(resource) => {
          validate_create_economic_resource(&resource, action.author())
        }
        EntryTypes::GovernanceRule(rule) => validate_create_governance_rule(&rule, action.author()),
        EntryTypes::NondominiumIdentity(ndi) => {
          validate_create_nondominium_identity(&ndi, action.author())
        }
        EntryTypes::NdoMembership(membership) => validate_ndo_membership(&membership),
        EntryTypes::LicenseBinding(binding) => {
          validate_create_license_binding(&binding, action.author())
        }
      },
      OpEntry::UpdateEntry {
        app_entry, action, ..
      } => match app_entry {
        EntryTypes::ResourceSpecification(spec) => {
          let original_record = must_get_valid_record(action.original_action_address.clone())?;
          let original: ResourceSpecification = original_record
            .entry()
            .to_app_option()
            .map_err(|e| {
              wasm_error!(WasmErrorInner::Guest(format!(
                "Failed to deserialize original ResourceSpecification: {:?}",
                e
              )))
            })?
            .ok_or(wasm_error!(WasmErrorInner::Guest(
              "Original ResourceSpecification entry not found in record".to_string()
            )))?;
          if spec.ndo_identity_hash != original.ndo_identity_hash {
            return Ok(ValidateCallbackResult::Invalid(
              "ResourceSpecification ndo_identity_hash is immutable after creation".to_string(),
            ));
          }
          // Also immutable: otherwise an edit could re-point the spec at a
          // newer, eligible state and launder a Layer 1 activation that the
          // create-time gate rejected.
          if spec.ndo_state_hash != original.ndo_state_hash {
            return Ok(ValidateCallbackResult::Invalid(
              "ResourceSpecification ndo_state_hash is immutable after creation".to_string(),
            ));
          }
          validate_update_resource_spec(&spec, action.author())
        }
        EntryTypes::EconomicResource(resource) => {
          validate_update_economic_resource(&resource, action.author())
        }
        EntryTypes::GovernanceRule(rule) => validate_update_governance_rule(&rule, action.author()),
        EntryTypes::NdoMembership(membership) => validate_ndo_membership(&membership),
        EntryTypes::NondominiumIdentity(new_ndi) => {
          // Fetch original entry to enforce immutability of all fields except lifecycle_stage
          // (REQ-NDO-L0-03, REQ-NDO-L0-04)
          let original_record = must_get_valid_record(action.original_action_address.clone())?;
          let original: NondominiumIdentity = original_record
            .entry()
            .to_app_option()
            .map_err(|e| {
              wasm_error!(WasmErrorInner::Guest(format!(
                "Failed to deserialize original NondominiumIdentity: {:?}",
                e
              )))
            })?
            .ok_or(wasm_error!(WasmErrorInner::Guest(
              "Original NondominiumIdentity entry not found in record".to_string()
            )))?;
          validate_update_nondominium_identity(&action, &original, &new_ndi)
        }
        EntryTypes::LicenseBinding(new_binding) => {
          let original_record = must_get_valid_record(action.original_action_address.clone())?;
          let original: LicenseBinding = original_record
            .entry()
            .to_app_option()
            .map_err(|e| {
              wasm_error!(WasmErrorInner::Guest(format!(
                "Failed to deserialize original LicenseBinding: {:?}",
                e
              )))
            })?
            .ok_or(wasm_error!(WasmErrorInner::Guest(
              "Original LicenseBinding entry not found in record".to_string()
            )))?;
          validate_update_license_binding(action.author(), &original, &new_binding)
        }
      },
      _ => Ok(ValidateCallbackResult::Valid),
    },
    FlatOp::CreateRecord(store_record) => match store_record {
      OpRecord::DeleteEntry { action } => {
        // Identify whether the deleted entry is a NondominiumIdentity (REQ-NDO-L0-03)
        let original_record = must_get_valid_record(action.deletes_address.clone())?;
        let original_action: TypedAction<EntryCreationData> =
          match original_record.action().clone().try_into() {
            Ok(a) => a,
            Err(_) => {
              return Ok(ValidateCallbackResult::Invalid(
                "Original action for a delete must be a Create or Update action".to_string(),
              ));
            }
          };
        let app_entry_type = match original_action.entry_type() {
          EntryType::App(app_entry_type) => app_entry_type,
          _ => return Ok(ValidateCallbackResult::Valid),
        };
        let entry = match original_record.entry().as_option() {
          Some(entry) => entry,
          None => return Ok(ValidateCallbackResult::Valid),
        };
        let original_app_entry = match EntryTypes::deserialize_from_type(
          *app_entry_type.zome_index,
          app_entry_type.entry_index,
          entry,
        )? {
          Some(app_entry) => app_entry,
          None => return Ok(ValidateCallbackResult::Valid),
        };
        match original_app_entry {
          EntryTypes::NondominiumIdentity(_) => validate_delete_nondominium_identity(),
          // A license binding cannot be deleted away: deletion would be an
          // enclosure side-channel (drop the OVN/Commons binding, then re-bind
          // closed). Relicensing happens only through the opening-only update
          // ratchet (REQ-OVN-L-06). Updating an entry does not emit a Delete,
          // so this never blocks legitimate relicensing.
          EntryTypes::LicenseBinding(_) => Ok(ValidateCallbackResult::Invalid(
            "LicenseBinding entries cannot be deleted; relicense via update (opening-only)."
              .to_string(),
          )),
          _ => Ok(ValidateCallbackResult::Valid),
        }
      }
      OpRecord::CreateLink { .. } => {
        // TODO(next-pr): Add per-LinkType integrity validation for NdoByLifecycleStage,
        // NdoByNature, and NdoByPropertyRegime. Currently all CreateLink ops return Valid,
        // matching the existing zome-wide pattern, but a malicious peer could create spurious
        // or delete legitimate categorization links. Future validation should verify base/target
        // types and author permissions before accepting link ops.
        Ok(ValidateCallbackResult::Valid)
      }
      _ => Ok(ValidateCallbackResult::Valid),
    },
    _ => Ok(ValidateCallbackResult::Valid),
  }
}

/// Longest NDO update chain integrity will walk. A NondominiumIdentity moves
/// through at most 10 lifecycle stages, so a legitimate chain is far shorter;
/// the cap only bounds work if a chain is ever driven pathologically long.
const MAX_NDO_CHAIN_WALK: usize = 64;

/// Reads the NondominiumIdentity at `state_hash` and walks the update chain
/// *backward* to its genesis Create, returning `(root_action_hash, entry)`.
///
/// Backward traversal is deterministic — every Update names exactly one
/// predecessor via `original_action_address`, and that edge never changes.
/// Forward traversal (`get_details(..).updates`) is not: the set grows as new
/// updates land, so validation that depended on it would not be replayable.
/// This is why the author supplies the state they observed rather than
/// validation resolving "latest" itself.
fn resolve_ndo_state(
  state_hash: ActionHash,
) -> ExternResult<(ActionHash, NondominiumIdentity)> {
  let record = must_get_valid_record(state_hash.clone())?;
  let ndi: NondominiumIdentity = record
    .entry()
    .to_app_option()
    .map_err(|e| {
      wasm_error!(WasmErrorInner::Guest(format!(
        "Failed to deserialize NondominiumIdentity at ndo_state_hash: {:?}",
        e
      )))
    })?
    .ok_or(wasm_error!(WasmErrorInner::Guest(
      "ndo_state_hash does not reference a NondominiumIdentity entry".to_string()
    )))?;

  let mut current = record;
  let mut current_hash = state_hash;
  for _ in 0..MAX_NDO_CHAIN_WALK {
    match &current.action().data {
      ActionData::Create(_) => return Ok((current_hash, ndi)),
      ActionData::Update(update) => {
        current_hash = update.original_action_address.clone();
        current = must_get_valid_record(current_hash.clone())?;
      }
      _ => {
        return Err(wasm_error!(WasmErrorInner::Guest(format!(
          "ndo_state_hash resolved to an unexpected action type: {:?}",
          current.action().action_type()
        ))))
      }
    }
  }

  Err(wasm_error!(WasmErrorInner::Guest(format!(
    "NondominiumIdentity update chain exceeded {} hops",
    MAX_NDO_CHAIN_WALK
  ))))
}

fn validate_create_resource_spec(
  spec: &ResourceSpecification,
  _author: &AgentPubKey,
) -> ExternResult<ValidateCallbackResult> {
  if spec.name.trim().is_empty() {
    return Ok(ValidateCallbackResult::Invalid(
      "Resource specification name cannot be empty".to_string(),
    ));
  }

  if spec.name.len() > 100 {
    return Ok(ValidateCallbackResult::Invalid(
      "Resource specification name too long".to_string(),
    ));
  }

  if spec.description.trim().is_empty() {
    return Ok(ValidateCallbackResult::Invalid(
      "Resource specification description cannot be empty".to_string(),
    ));
  }

  // Lifecycle gate: Layer 1 cannot activate while Layer 0 is Ideation / suspended / terminal.
  //
  // Read the stage from `ndo_state_hash` (the state the author observed), NOT
  // from `ndo_identity_hash` — the latter is the genesis record and always
  // carries the *creation-time* stage, so gating on it rejects the ordinary
  // "create at Ideation, advance to Specification, then activate Layer 1" flow
  // and accepts an NDO that has since been Deprecated.
  let (root_hash, ndi) = resolve_ndo_state(spec.ndo_state_hash.clone())?;

  // The state must belong to the NDO the spec claims to activate.
  if root_hash != spec.ndo_identity_hash {
    return Ok(ValidateCallbackResult::Invalid(
      "ResourceSpecification.ndo_state_hash belongs to a different NondominiumIdentity \
       than ndo_identity_hash"
        .to_string(),
    ));
  }

  let ineligible = matches!(
    ndi.lifecycle_stage,
    LifecycleStage::Ideation
      | LifecycleStage::Hibernating
      | LifecycleStage::Deprecated
      | LifecycleStage::EndOfLife
  );
  if ineligible {
    return Ok(ValidateCallbackResult::Invalid(format!(
      "Cannot activate Layer 1 while the NDO is {:?}.",
      ndi.lifecycle_stage
    )));
  }

  if let Err(msg) = nondominium_shared::types::validate_spec_foreshadow(
    spec.inventory_intent.as_ref(),
    spec.identification_pattern.as_ref(),
    spec.default_unit.as_deref(),
    Some(&ndi.resource_nature),
  ) {
    return Ok(ValidateCallbackResult::Invalid(msg));
  }

  validate_spec_scope_against_regime(spec, &ndi)
}

/// Bind the spec's mutable `scope` to the NDO's immutable `property_regime`.
///
/// Scope is the one Layer 1 field that can quietly undo a Layer 0 guarantee. A
/// `Nondominium` NDO is uncapturable by design and a `Public` one is open-access by the
/// stewarding body's own policy, but a spec scoped to `Project` is omitted from the global
/// discovery anchor: the resource stays unownable while becoming invisible to everyone
/// outside the narrowing group. That is enclosure by visibility, which is the outcome
/// REQ-RES-03 exists to prevent, so the predicate is Hard rather than advisory.
///
/// Enforced on update as well as create for the same reason `ndo_state_hash` is immutable:
/// otherwise an edit launders a scope the create-time gate rejected.
fn validate_spec_scope_against_regime(
  spec: &ResourceSpecification,
  ndi: &NondominiumIdentity,
) -> ExternResult<ValidateCallbackResult> {
  use nondominium_shared::constraints::{
    check_scope_coherence, hard_violation_message, ResourceClassification,
  };

  let ctx = ResourceClassification {
    resource_nature: ndi.resource_nature.clone(),
    property_regime: ndi.property_regime.clone(),
    lifecycle_stage: Some(ndi.lifecycle_stage.clone()),
    rivalry_override: ndi.rivalry_override.clone(),
  };

  if let Some(violation) = check_scope_coherence(&ctx, &spec.scope) {
    return Ok(ValidateCallbackResult::Invalid(hard_violation_message(&[
      violation,
    ])));
  }

  Ok(ValidateCallbackResult::Valid)
}

fn validate_create_economic_resource(
  resource: &EconomicResource,
  _author: &AgentPubKey,
) -> ExternResult<ValidateCallbackResult> {
  if let Err(e) = resource.quantity.validate() {
    return Ok(ValidateCallbackResult::Invalid(format!(
      "EconomicResource quantity invalid: {e}"
    )));
  }
  // Creation requires a strictly positive quantity (zero is reserved for
  // post-depletion observations captured through EconomicEvents, not for
  // the initial inventoried state).
  if resource.quantity.numerical_value <= 0.0 {
    return Ok(ValidateCallbackResult::Invalid(
      "Resource quantity must be positive at creation".to_string(),
    ));
  }

  if resource.operational_state != OperationalState::PendingValidation {
    return Ok(ValidateCallbackResult::Invalid(
      "New economic resources must start in PendingValidation operational state".to_string(),
    ));
  }

  Ok(ValidateCallbackResult::Valid)
}

fn validate_create_governance_rule(
  rule: &GovernanceRule,
  _author: &AgentPubKey,
) -> ExternResult<ValidateCallbackResult> {
  use nondominium_shared::constraints::{
    check_rule_data_permitted, hard_violation_message, has_hard_violation, ResourceClassification,
  };

  // Bind the denormalized classification to Layer 0 BEFORE judging the rule
  // against it. Without this the classification is writer-controlled, and every
  // regime-driven constraint (capture resistance above all) becomes advisory:
  // an ownership-transfer rule on a Nondominium NDO passes simply by declaring
  // `Private` on the rule entry.
  //
  // `property_regime`, `resource_nature`, and `rivalry_override` are immutable
  // on NondominiumIdentity, so the genesis record reached through the stable
  // Layer 0 hash is authoritative for all three — no update-chain walk needed,
  // which is what makes this affordable inside integrity validation.
  let ndo_record = must_get_valid_record(rule.ndo_identity_hash.clone())?;
  let ndi: NondominiumIdentity = ndo_record
    .entry()
    .to_app_option()
    .map_err(|e| {
      wasm_error!(WasmErrorInner::Guest(format!(
        "Failed to deserialize NondominiumIdentity referenced by GovernanceRule: {:?}",
        e
      )))
    })?
    .ok_or(wasm_error!(WasmErrorInner::Guest(
      "GovernanceRule.ndo_identity_hash does not reference a NondominiumIdentity".to_string()
    )))?;

  if rule.property_regime != ndi.property_regime {
    return Ok(ValidateCallbackResult::Invalid(format!(
      "GovernanceRule declares property_regime {:?} but its NDO is {:?}",
      rule.property_regime, ndi.property_regime
    )));
  }
  if rule.resource_nature != ndi.resource_nature {
    return Ok(ValidateCallbackResult::Invalid(format!(
      "GovernanceRule declares resource_nature {:?} but its NDO is {:?}",
      rule.resource_nature, ndi.resource_nature
    )));
  }
  if rule.rivalry_override != ndi.rivalry_override {
    return Ok(ValidateCallbackResult::Invalid(format!(
      "GovernanceRule declares rivalry_override {:?} but its NDO is {:?}",
      rule.rivalry_override, ndi.rivalry_override
    )));
  }

  let ctx = ResourceClassification {
    resource_nature: rule.resource_nature.clone(),
    property_regime: rule.property_regime.clone(),
    lifecycle_stage: None, // not needed by current rule-definition predicates
    rivalry_override: rule.rivalry_override.clone(),
  };
  let violations = check_rule_data_permitted(&ctx, &rule.rule_data);
  if has_hard_violation(&violations) {
    return Ok(ValidateCallbackResult::Invalid(hard_violation_message(
      &violations,
    )));
  }

  Ok(ValidateCallbackResult::Valid)
}

// NDO membership validation.
//
// The referenced NondominiumIdentity's existence is deliberately NOT checked here: an
// ActionHash is always 39 bytes and `must_get_valid_record` on a hash from another agent's
// chain would make membership creation depend on gossip timing. Semantic validation (the
// identity exists in this cell) lives in the coordinator, matching the convention used by
// GroupMembership and SoftLink in the group DNA.
fn validate_ndo_membership(membership: &NdoMembership) -> ExternResult<ValidateCallbackResult> {
  if let Some(role) = &membership.role {
    if role.trim().is_empty() {
      return Ok(ValidateCallbackResult::Invalid(
        "NdoMembership role, when present, cannot be empty".to_string(),
      ));
    }
    if role.len() > 100 {
      return Ok(ValidateCallbackResult::Invalid(
        "NdoMembership role too long (max 100 characters)".to_string(),
      ));
    }
  }
  Ok(ValidateCallbackResult::Valid)
}

// REQ-NDO-L0-01: NondominiumIdentity name must not be empty.
// REQ-NDO-LC-01: Only emergence/maturity/operation stages are valid at creation time.
fn validate_create_nondominium_identity(
  ndi: &NondominiumIdentity,
  _author: &AgentPubKey,
) -> ExternResult<ValidateCallbackResult> {
  if ndi.name.trim().is_empty() {
    return Ok(ValidateCallbackResult::Invalid(
      "NondominiumIdentity name cannot be empty".to_string(),
    ));
  }

  // Suspension and terminal stages are not valid initial stages
  let invalid_initial = [
    LifecycleStage::Hibernating,
    LifecycleStage::Deprecated,
    LifecycleStage::EndOfLife,
  ];
  if invalid_initial.contains(&ndi.lifecycle_stage) {
    return Ok(ValidateCallbackResult::Invalid(format!(
      "NondominiumIdentity cannot be created in stage {:?}; \
       only emergence, maturity, or operation stages are valid initial stages",
      ndi.lifecycle_stage
    )));
  }

  // successor_ndo_hash has no meaning at creation time
  if ndi.successor_ndo_hash.is_some() {
    return Ok(ValidateCallbackResult::Invalid(
      "successor_ndo_hash must be None at creation".to_string(),
    ));
  }

  // hibernation_origin has no meaning at creation time
  if ndi.hibernation_origin.is_some() {
    return Ok(ValidateCallbackResult::Invalid(
      "hibernation_origin must be None at creation".to_string(),
    ));
  }

  // Phase A: all seven PropertyRegime variants are accepted at creation.
  // Semantic helpers live on `nondominium_shared::PropertyRegime`
  // (`is_rivalrous`, `permits_ownership_transfer`, `is_uncapturable`,
  // `default_accessibility`). Regime-driven governance enforcement
  // (transfer-rights matrix, Nondominium/Public no-alienation guard,
  // GovernanceDefaultsEngine) is Phase B — see resources.md §4.4.4–§4.4.5 / §6.6
  // and implementation_plan.md PropertyRegime Phase B.
  let _regime_semantics_hook = (
    ndi.property_regime.is_rivalrous(),
    ndi.property_regime.permits_ownership_transfer(),
    ndi.property_regime.is_uncapturable(),
    ndi.property_regime.default_accessibility(),
  );
  let _ = _regime_semantics_hook;

  // ADR-013 (binding): on an NDO cell cloned with `NdoDnaProperties`, the entry's
  // classification fields must agree with the DNA properties (name/regime/nature).
  // `initiator` and `created_at` are bound by the DnaHash (they are in the
  // properties struct) but are NOT entry-validated here: the entry's initiator and
  // created_at are determined at create_ndo time (runtime agent + sys_time), and
  // the Sweettest agent-key-per-cell artifact means they cannot be guaranteed equal
  // to the properties' values without a create_ndo refactor (deferred). The full
  // ADR-013 mirror validation lands with that refactor. On the shared nondominium
  // cell (`properties: ~`), deserialization to NdoDnaProperties fails, so this
  // check is skipped — legacy shared-cell NDOs keep working unchanged.
  if let Ok(props) = NdoDnaProperties::try_from(dna_info()?.modifiers.properties) {
    if props.name != ndi.name
      || props.property_regime != ndi.property_regime
      || props.resource_nature != ndi.resource_nature
    {
      return Ok(ValidateCallbackResult::Invalid(
        "NondominiumIdentity name/regime/nature must match the NDO DNA properties (ADR-013)"
          .to_string(),
      ));
    }
  }

  Ok(ValidateCallbackResult::Valid)
}

// REQ-NDO-L0-04: Only lifecycle_stage, successor_ndo_hash (once, on Deprecated), and
// hibernation_origin (set/cleared with Hibernating) may change after creation.
// All other fields are permanently immutable.
// REQ-NDO-LC-04: Hibernating is reversible; Deprecated and EndOfLife are terminal.
// REQ-NDO-LC-06: Transitioning to Deprecated requires a successor NDO hash.
// Note: initiator-only restriction is an MVP simplification of REQ-NDO-LC-07 (governance
// zome enforces authorized role per transition). Full role-based authorization is deferred.
//
// State machine (per ndo_prima_materia.md §5.3):
//   Forward chain (monotonic): Ideation→Spec→Dev→Proto→Stable→Dist→Active
//   Suspend (any non-terminal → Hibernating): records hibernation_origin
//   Resume (Hibernating → origin): clears hibernation_origin; target MUST equal origin
//   Terminal (any → Deprecated [+successor] or EndOfLife): Deprecated → EndOfLife only exit
fn validate_update_nondominium_identity(
  action: &TypedAction<UpdateData>,
  original: &NondominiumIdentity,
  new_entry: &NondominiumIdentity,
) -> ExternResult<ValidateCallbackResult> {
  // Only the initiator may advance the lifecycle stage (MVP simplification of REQ-NDO-LC-07)
  if *action.author() != original.initiator {
    return Ok(ValidateCallbackResult::Invalid(
      "Only the initiator may update NondominiumIdentity lifecycle stage".to_string(),
    ));
  }

  // --- Permanently immutable fields ---
  if new_entry.name != original.name {
    return Ok(ValidateCallbackResult::Invalid(
      "NondominiumIdentity name is immutable after creation".to_string(),
    ));
  }
  if new_entry.initiator != original.initiator {
    return Ok(ValidateCallbackResult::Invalid(
      "NondominiumIdentity initiator is immutable after creation".to_string(),
    ));
  }
  if new_entry.property_regime != original.property_regime {
    return Ok(ValidateCallbackResult::Invalid(
      "NondominiumIdentity property_regime is immutable after creation".to_string(),
    ));
  }
  if new_entry.resource_nature != original.resource_nature {
    return Ok(ValidateCallbackResult::Invalid(
      "NondominiumIdentity resource_nature is immutable after creation".to_string(),
    ));
  }
  if new_entry.rivalry_override != original.rivalry_override {
    return Ok(ValidateCallbackResult::Invalid(
      "NondominiumIdentity rivalry_override is immutable after creation".to_string(),
    ));
  }
  if new_entry.created_at != original.created_at {
    return Ok(ValidateCallbackResult::Invalid(
      "NondominiumIdentity created_at is immutable after creation".to_string(),
    ));
  }
  if new_entry.description != original.description {
    return Ok(ValidateCallbackResult::Invalid(
      "NondominiumIdentity description is immutable after creation".to_string(),
    ));
  }

  // --- successor_ndo_hash: immutable once set ---
  if original.successor_ndo_hash.is_some()
    && new_entry.successor_ndo_hash != original.successor_ndo_hash
  {
    return Ok(ValidateCallbackResult::Invalid(
      "NondominiumIdentity successor_ndo_hash is immutable once set".to_string(),
    ));
  }

  // --- Semantic state machine ---
  let from = &original.lifecycle_stage;
  let to = &new_entry.lifecycle_stage;

  // Terminal source: EndOfLife has no exit
  if *from == LifecycleStage::EndOfLife {
    return Ok(ValidateCallbackResult::Invalid(
      "EndOfLife is terminal; no further transitions are permitted".to_string(),
    ));
  }

  // Terminal source: Deprecated exits only to EndOfLife
  if *from == LifecycleStage::Deprecated && *to != LifecycleStage::EndOfLife {
    return Ok(ValidateCallbackResult::Invalid(
      "Deprecated is terminal; only EndOfLife transition is permitted".to_string(),
    ));
  }

  // Terminal destination: any non-terminal source may Deprecate or end
  if *to == LifecycleStage::Deprecated || *to == LifecycleStage::EndOfLife {
    // hibernation_origin must be cleared when entering a terminal state
    if new_entry.hibernation_origin.is_some() {
      return Ok(ValidateCallbackResult::Invalid(
        "hibernation_origin must be None when entering a terminal state".to_string(),
      ));
    }
    // REQ-NDO-LC-06: Deprecated requires a validated successor hash
    if *to == LifecycleStage::Deprecated {
      match &new_entry.successor_ndo_hash {
        None => {
          return Ok(ValidateCallbackResult::Invalid(
            "Transition to Deprecated requires successor_ndo_hash (REQ-NDO-LC-06)".to_string(),
          ));
        }
        Some(h) => {
          // Verify the successor hash resolves to a real record on the DHT.
          // must_get_valid_record propagates UnresolvedDependencies via ? if not yet fetched.
          must_get_valid_record(h.clone())?;
          // TODO (post-MVP): verify the resolved record's entry type is NondominiumIdentity.
          // Currently only record existence is checked; a motivated actor could reference an
          // arbitrary action hash as the "successor". Deserializing EntryTypes here would add
          // strong type safety at the cost of additional DHT reads in the validation path.
        }
      }
    }
    return Ok(ValidateCallbackResult::Valid);
  }

  // successor_ndo_hash may only be set when entering Deprecated (caught above)
  if new_entry.successor_ndo_hash.is_some() && original.successor_ndo_hash.is_none() {
    return Ok(ValidateCallbackResult::Invalid(
      "successor_ndo_hash may only be set when transitioning to Deprecated".to_string(),
    ));
  }

  // Entering Hibernating: record origin, reject Hibernating → Hibernating
  if *to == LifecycleStage::Hibernating {
    if *from == LifecycleStage::Hibernating {
      return Ok(ValidateCallbackResult::Invalid(
        "Cannot transition Hibernating → Hibernating".to_string(),
      ));
    }
    // hibernation_origin must be set to the stage being paused
    if new_entry.hibernation_origin.as_ref() != Some(from) {
      return Ok(ValidateCallbackResult::Invalid(format!(
        "hibernation_origin must equal the current stage ({:?}) when entering Hibernating",
        from
      )));
    }
    return Ok(ValidateCallbackResult::Valid);
  }

  // Resuming from Hibernating: must return to origin, clear origin field
  if *from == LifecycleStage::Hibernating {
    let origin = match original.hibernation_origin.as_ref() {
      Some(o) => o,
      None => {
        return Ok(ValidateCallbackResult::Invalid(
          "Hibernating entry is missing hibernation_origin — data integrity error".to_string(),
        ))
      }
    };
    if to != origin {
      return Ok(ValidateCallbackResult::Invalid(format!(
        "Resuming from Hibernating must return to the origin stage ({:?}), not {:?}",
        origin, to
      )));
    }
    if new_entry.hibernation_origin.is_some() {
      return Ok(ValidateCallbackResult::Invalid(
        "hibernation_origin must be None after resuming from Hibernating".to_string(),
      ));
    }
    return Ok(ValidateCallbackResult::Valid);
  }

  // hibernation_origin must remain None outside of Hibernating transitions
  if new_entry.hibernation_origin.is_some() {
    return Ok(ValidateCallbackResult::Invalid(
      "hibernation_origin must be None for non-Hibernating transitions".to_string(),
    ));
  }

  // Forward maturity chain (monotonic, no skipping)
  let allowed_next = match from {
    LifecycleStage::Ideation => Some(LifecycleStage::Specification),
    LifecycleStage::Specification => Some(LifecycleStage::Development),
    LifecycleStage::Development => Some(LifecycleStage::Prototype),
    LifecycleStage::Prototype => Some(LifecycleStage::Stable),
    LifecycleStage::Stable => Some(LifecycleStage::Distributed),
    LifecycleStage::Distributed => Some(LifecycleStage::Active),
    LifecycleStage::Active => None, // Active exits only via Hibernating/terminal (above)
    LifecycleStage::Deprecated => None, // Deprecated exits only via EndOfLife (above)
    _ => None,
  };

  match allowed_next {
    Some(ref next) if next == to => Ok(ValidateCallbackResult::Valid),
    _ => Ok(ValidateCallbackResult::Invalid(format!(
      "Invalid lifecycle transition: {:?} → {:?} is not permitted",
      from, to
    ))),
  }
}

// REQ-NDO-L0-03: Layer 0 entries cannot be deleted. The identity is permanent.
// REQ-NDO-L0-06: At EndOfLife the entry remains readable as a tombstone — ensured by this delete gate.
fn validate_delete_nondominium_identity() -> ExternResult<ValidateCallbackResult> {
  Ok(ValidateCallbackResult::Invalid(
    "NondominiumIdentity entries cannot be deleted. Layer 0 is permanent.".to_string(),
  ))
}

fn validate_update_resource_spec(
  spec: &ResourceSpecification,
  _author: &AgentPubKey,
) -> ExternResult<ValidateCallbackResult> {
  // Phase 1: allow updates to mutable fields, but never reparent a spec to another NDO.
  // The reparent check lives in the UpdateEntry arm, which is the only place the original
  // entry is available.
  //
  // `scope` IS mutable, so the regime coherence gate has to run here too: the UpdateEntry
  // arm has already rejected any change to `ndo_identity_hash` or `ndo_state_hash`, so the
  // NDO reached here is the same one the create-time gate judged.
  let (_root_hash, ndi) = resolve_ndo_state(spec.ndo_state_hash.clone())?;
  if let Err(msg) = nondominium_shared::types::validate_spec_foreshadow(
    spec.inventory_intent.as_ref(),
    spec.identification_pattern.as_ref(),
    spec.default_unit.as_deref(),
    Some(&ndi.resource_nature),
  ) {
    return Ok(ValidateCallbackResult::Invalid(msg));
  }
  validate_spec_scope_against_regime(spec, &ndi)
}

fn validate_update_economic_resource(
  _resource: &EconomicResource,
  _author: &AgentPubKey,
) -> ExternResult<ValidateCallbackResult> {
  // For Phase 1, allow updates
  // Phase 2 will add custody transfer validation
  Ok(ValidateCallbackResult::Valid)
}

fn validate_update_governance_rule(
  rule: &GovernanceRule,
  _author: &AgentPubKey,
) -> ExternResult<ValidateCallbackResult> {
  // Same Hard constraint checks as create — Soft remains unsurfaced at integrity layer.
  validate_create_governance_rule(rule, _author)
}

/// Reads the (immutable) NDO genesis record and returns a classification ctx.
/// `property_regime`, `resource_nature`, and `rivalry_override` are immutable on
/// NondominiumIdentity, so the genesis record reached through the stable Layer 0
/// hash is authoritative — no update-chain walk needed.
fn ndo_classification_for_license(
  ndo_identity_hash: &ActionHash,
) -> ExternResult<nondominium_shared::constraints::ResourceClassification> {
  let ndo_record = must_get_valid_record(ndo_identity_hash.clone())?;
  let ndi: NondominiumIdentity = ndo_record
    .entry()
    .to_app_option()
    .map_err(|e| {
      wasm_error!(WasmErrorInner::Guest(format!(
        "Failed to deserialize NondominiumIdentity referenced by LicenseBinding: {:?}",
        e
      )))
    })?
    .ok_or(wasm_error!(WasmErrorInner::Guest(
      "LicenseBinding.ndo_identity_hash does not reference a NondominiumIdentity".to_string()
    )))?;
  Ok(nondominium_shared::constraints::ResourceClassification {
    resource_nature: ndi.resource_nature,
    property_regime: ndi.property_regime,
    lifecycle_stage: None,
    rivalry_override: ndi.rivalry_override,
  })
}

// REQ-OVN-L-01: a license binds a Digital/Hybrid NDO and must cohere with its
// (immutable) property_regime. Hard coherence violations block the binding.
fn validate_create_license_binding(
  binding: &LicenseBinding,
  author: &AgentPubKey,
) -> ExternResult<ValidateCallbackResult> {
  use nondominium_shared::constraints::{check_license_coherence, hard_violation_message,
    has_hard_violation};

  if *author != binding.bound_by {
    return Ok(ValidateCallbackResult::Invalid(
      "LicenseBinding.bound_by must be the action author".to_string(),
    ));
  }
  if binding.license_id.trim().is_empty() {
    return Ok(ValidateCallbackResult::Invalid(
      "LicenseBinding.license_id cannot be empty".to_string(),
    ));
  }

  let ctx = ndo_classification_for_license(&binding.ndo_identity_hash)?;
  let violations = check_license_coherence(&ctx, &binding.kind);
  if has_hard_violation(&violations) {
    return Ok(ValidateCallbackResult::Invalid(hard_violation_message(
      &violations,
    )));
  }
  Ok(ValidateCallbackResult::Valid)
}

// REQ-OVN-L-06: anti-enclosure relicensing ratchet.
//   * ndo_identity_hash / bound_by are immutable.
//   * An irrevocable (OVN) binding, and any binding on a Nondominium NDO, is frozen.
//   * A license may only move to an EQUAL or MORE open kind (higher openness_rank);
//     closing (toward enclosure) is forbidden. `Custom` has no rank, so changing
//     to/from a `Custom` kind is rejected here — governance must decide, not integrity.
//   * The new kind must still cohere with the NDO classification (same Hard rules).
fn validate_update_license_binding(
  author: &AgentPubKey,
  original: &LicenseBinding,
  new_entry: &LicenseBinding,
) -> ExternResult<ValidateCallbackResult> {
  use nondominium_shared::constraints::{check_license_coherence, hard_violation_message,
    has_hard_violation};

  if *author != original.bound_by {
    return Ok(ValidateCallbackResult::Invalid(
      "Only the agent who bound the license may relicense it".to_string(),
    ));
  }
  if new_entry.ndo_identity_hash != original.ndo_identity_hash {
    return Ok(ValidateCallbackResult::Invalid(
      "LicenseBinding.ndo_identity_hash is immutable".to_string(),
    ));
  }
  if new_entry.bound_by != original.bound_by {
    return Ok(ValidateCallbackResult::Invalid(
      "LicenseBinding.bound_by is immutable".to_string(),
    ));
  }

  // Frozen bindings: OVN (irrevocable terms) and anything on a Nondominium NDO.
  if original.kind.is_irrevocable() {
    return Ok(ValidateCallbackResult::Invalid(
      "This license is irrevocable and cannot be changed (REQ-OVN-L-06).".to_string(),
    ));
  }
  let ctx = ndo_classification_for_license(&new_entry.ndo_identity_hash)?;
  if ctx.property_regime == PropertyRegime::Nondominium {
    return Ok(ValidateCallbackResult::Invalid(
      "A Nondominium NDO's license is frozen; it cannot be relicensed.".to_string(),
    ));
  }

  // Anti-enclosure ratchet: opening-only.
  if new_entry.kind != original.kind {
    match (original.kind.openness_rank(), new_entry.kind.openness_rank()) {
      (Some(old_rank), Some(new_rank)) => {
        if new_rank < old_rank {
          return Ok(ValidateCallbackResult::Invalid(format!(
            "Relicensing is opening-only: cannot move from {:?} to the more enclosed {:?} \
             (REQ-OVN-L-06).",
            original.kind, new_entry.kind
          )));
        }
      }
      _ => {
        return Ok(ValidateCallbackResult::Invalid(
          "Relicensing to or from a Custom license cannot be auto-validated; \
           it must be handled through governance, not an integrity update."
            .to_string(),
        ));
      }
    }
  }

  // New kind must still cohere with the NDO classification.
  let violations = check_license_coherence(&ctx, &new_entry.kind);
  if has_hard_violation(&violations) {
    return Ok(ValidateCallbackResult::Invalid(hard_violation_message(
      &violations,
    )));
  }
  Ok(ValidateCallbackResult::Valid)
}
