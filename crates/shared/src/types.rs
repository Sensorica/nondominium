use hdi::prelude::*;

// ─── NDO Layer 0 enums ────────────────────────────────────────────────────────
// Defined here so both integrity zomes and coordinator zomes import from one
// place rather than re-declaring identical enums.

/// Maturity / evolutionary phase of a NondominiumIdentity.
/// Advances rarely and mostly irreversibly.
/// Serde uses default PascalCase ("Ideation", "Active") to match the original
/// zome_resource_integrity wire format. The Display impl is separate and outputs
/// lowercase ("ideation", "active") for lobby path construction anchors.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub enum LifecycleStage {
  Ideation,
  Specification,
  Development,
  Prototype,
  Stable,
  Distributed,
  Active,
  Hibernating,
  Deprecated,
  EndOfLife,
}

impl std::fmt::Display for LifecycleStage {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    let s = match self {
      LifecycleStage::Ideation => "ideation",
      LifecycleStage::Specification => "specification",
      LifecycleStage::Development => "development",
      LifecycleStage::Prototype => "prototype",
      LifecycleStage::Stable => "stable",
      LifecycleStage::Distributed => "distributed",
      LifecycleStage::Active => "active",
      LifecycleStage::Hibernating => "hibernating",
      LifecycleStage::Deprecated => "deprecated",
      LifecycleStage::EndOfLife => "end_of_life",
    };
    write!(f, "{}", s)
  }
}

/// Governance / ownership regime of a NondominiumIdentity.
/// Immutable after creation.
///
/// Seven canonical variants (protocol + UI). Semantic helpers below encode the
/// distinctions documented in `resources.md` §4.4.4–§4.4.5 without wiring
/// governance enforcement (Phase B).
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub enum PropertyRegime {
  /// Full rights bundle; individual ownership.
  Private,
  /// Non-rivalrous shared; licensing/attribution governance.
  Commons,
  /// Cooperative/collective ownership.
  Collective,
  /// Rivalrous shareables; custody/scheduling/maintenance.
  Pool,
  /// Rivalrous consumable; quota/depletion rules.
  CommonPool,
  /// Public/governmental stewardship; open-access; non-alienable by the public body.
  /// Distinct from Commons (community-governed) and Nondominium (cryptographically uncapturable).
  Public,
  /// Uncapturable by design; no alienation permitted.
  Nondominium,
}

impl PropertyRegime {
  /// Default rivalry *posture* associated with this regime for UI/governance defaults.
  ///
  /// **Not authoritative.** Rivalry is an intrinsic goods-type property derived from
  /// `ResourceNature::default_rivalry()` (with optional `rivalry_override` on Layer 0).
  /// Regime and rivalry are orthogonal (`resources.md` §4.4.3). Prefer
  /// `ResourceClassification::effective_rivalry()` for constraint evaluation.
  pub fn is_rivalrous(&self) -> bool {
    match self {
      PropertyRegime::Private
      | PropertyRegime::Collective
      | PropertyRegime::Pool
      | PropertyRegime::CommonPool => true,
      PropertyRegime::Commons | PropertyRegime::Public | PropertyRegime::Nondominium => false,
    }
  }

  /// Whether ownership (alienation) transfer is permitted under this regime.
  /// False for Commons, Public, Pool, CommonPool, and Nondominium.
  pub fn permits_ownership_transfer(&self) -> bool {
    match self {
      PropertyRegime::Private | PropertyRegime::Collective => true,
      PropertyRegime::Commons
      | PropertyRegime::Pool
      | PropertyRegime::CommonPool
      | PropertyRegime::Public
      | PropertyRegime::Nondominium => false,
    }
  }

  /// Whether the regime is cryptographically / architecturally uncapturable.
  /// Only `Nondominium` is uncapturable by design. `Public` is non-alienable by
  /// policy of the public body but is not cryptographically uncapturable.
  pub fn is_uncapturable(&self) -> bool {
    matches!(self, PropertyRegime::Nondominium)
  }

  /// Default accessibility posture for governance defaults (Phase B).
  /// Free = open access; Credentialed = role/affiliation gated; Gated = formal approval.
  pub fn default_accessibility(&self) -> &'static str {
    match self {
      PropertyRegime::Private => "Gated",
      PropertyRegime::Commons | PropertyRegime::Public | PropertyRegime::Nondominium => "Free",
      PropertyRegime::Collective | PropertyRegime::Pool | PropertyRegime::CommonPool => {
        "Credentialed"
      }
    }
  }
}

/// Physical / digital nature of a NondominiumIdentity.
/// Immutable after creation.
///
/// `Digital` covers software, data, design files, documents, datasets, and
/// methods. A service delivery is a ValueFlows flow (`work`, `deliverService`),
/// not a nature. The kind of a digital resource (design file, dataset, protocol)
/// is a Layer 1 specification profile.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub enum ResourceNature {
  Physical,
  Digital,
  Hybrid,
}

/// Whether use by one agent excludes others (goods-type / rivalry axis).
/// Orthogonal to `PropertyRegime`. Authoritative default comes from
/// `ResourceNature::default_rivalry()`; Layer 0 may override via `rivalry_override`.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub enum Rivalry {
  Rivalrous,
  NonRivalrous,
}

impl ResourceNature {
  /// Authoritative default rivalry for this nature.
  /// Callers set `rivalry_override` when a particular resource differs from this default.
  pub fn default_rivalry(&self) -> Rivalry {
    match self {
      ResourceNature::Physical | ResourceNature::Hybrid => Rivalry::Rivalrous,
      ResourceNature::Digital => Rivalry::NonRivalrous,
    }
  }
}

/// Visibility / discovery scope for a Layer 1 `ResourceSpecification`.
/// Mutable; lives on the specification, not on Layer 0.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub enum ResourceScope {
  Project,
  Network,
  Public,
}

/// Whether a Layer 1 kind tracks inventoriable units (ValueFlows foreshadow).
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub enum InventoryIntent {
  Inventoried,
  NotInventoried,
  NotApplicable,
}

/// How inventoriable units are identified when tracking applies.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub enum IdentificationPattern {
  Serialized,
  LotControlled,
  Stock,
}

/// How a digital (non-inventoriable) artifact is located / addressed.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub enum DigitalLocatorKind {
  ContentAddressed,
  Url,
  Repository,
  DistributedStore,
  HostedService,
  LocalHost,
}

/// Soft foreshadow rules mirrored from the design-system `validateForeshadow`.
/// Returns `Err(message)` when Inventoried lacks pattern or default unit.
pub fn validate_spec_foreshadow(
  inventory_intent: Option<&InventoryIntent>,
  identification_pattern: Option<&IdentificationPattern>,
  default_unit: Option<&str>,
  resource_nature: Option<&ResourceNature>,
) -> Result<(), String> {
  let intent = match inventory_intent {
    Some(i) => i,
    None => return Ok(()),
  };
  // Digital kinds are never inventoriable.
  if matches!(resource_nature, Some(ResourceNature::Digital)) {
    if matches!(intent, InventoryIntent::Inventoried | InventoryIntent::NotInventoried) {
      return Err(
        "Digital resource kinds are not inventoriable; use NotApplicable inventory intent"
          .to_string(),
      );
    }
    return Ok(());
  }
  if *intent != InventoryIntent::Inventoried {
    return Ok(());
  }
  if identification_pattern.is_none() {
    return Err(
      "Choose how units are identified (serialized, lot, or stock).".to_string(),
    );
  }
  if default_unit.map(|u| u.trim().is_empty()).unwrap_or(true) {
    return Err("Enter a default unit for this kind (e.g. each, kg, L).".to_string());
  }
  Ok(())
}

/// Current process condition on a specific EconomicResource instance (Layer 2).
/// Cycles frequently as processes begin and end; orthogonal to LifecycleStage.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize, Default)]
pub enum OperationalState {
  Available,
  Reserved,
  InTransit,
  InStorage,
  InMaintenance,
  InUse,
  #[default]
  PendingValidation,
}

impl std::fmt::Display for OperationalState {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    let s = match self {
      OperationalState::Available => "available",
      OperationalState::Reserved => "reserved",
      OperationalState::InTransit => "in_transit",
      OperationalState::InStorage => "in_storage",
      OperationalState::InMaintenance => "in_maintenance",
      OperationalState::InUse => "in_use",
      OperationalState::PendingValidation => "pending_validation",
    };
    write!(f, "{}", s)
  }
}

/// DNA properties of a cloned `ndo` cell (ADR-010 model A; ADR-013).
/// The immutable Layer 0 fields baked into the clone's DNA properties so the
/// DnaHash is cryptographically bound to the NDO identity. This struct is THE
/// definition — the UI mirror (`packages/shared-types`) and the Sweettest suite
/// both derive from it, so client, tests, and zome produce the same DnaHash for
/// the same NDO. Deliberately excludes `lifecycle_stage` (mutable on the entry)
/// and `description` (entry-only).
///
/// **The field set and order are DnaHash input.** Changing either orphans every
/// existing NDO cell and breaks peer re-derivation from anchor coordinates.
///
/// `initiator` is NOT included: holochain 0.6.0 transports `create_clone_cell`
/// properties as `YamlProperties(serde_yaml::Value)`, which has no binary variant
/// and cannot carry an `AgentPubKey`. The DnaHash therefore binds the
/// classification fields plus `created_at`; the initiator remains authoritative on
/// the entry and cached on the NdoAnchor for display. Note that `created_at` is
/// NOT a uniqueness guarantee — the client derives it from millisecond-resolution
/// wall clock, so two same-named NDOs of the same classification created in one
/// millisecond share it. Distinctness comes from the per-NDO `network_seed`, which
/// is also DnaHash input. Integrity additionally validates the classification
/// fields (name/regime/nature) against the entry — see
/// validate_create_nondominium_identity.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize, SerializedBytes)]
pub struct NdoDnaProperties {
  pub name: String,
  pub property_regime: PropertyRegime,
  pub resource_nature: ResourceNature,
  pub created_at: Timestamp,
}

// ─── ValueFlows Measure ──────────────────────────────────────────────────────
//
// `vf:Measure` is the shared value-with-unit type ValueFlows attaches to flow
// quantities (`resourceQuantity`, `effortQuantity`, `availableQuantity`,
// `minimumQuantity`). Carrying it as its own type — rather than a loose
// `f64 + String` pair — keeps Intent / Commitment / EconomicEvent / Claim
// aligned with VF 1.0 and lets hREA / Grassroots-side tooling consume the same
// shape without reshaping on the wire.
//
// `unit` is kept open as a String for the MVP: VF spec recommends om2 unit URIs
// (e.g. `om2:kilogram`), but a typed unit vocabulary is a cross-cutting
// standardisation task that is out of scope for the commitment-pool experiment.
// Downstream code should treat `unit` as case-sensitive and compare it as-is.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Measure {
  pub numerical_value: f64,
  pub has_unit: String,
}

impl Measure {
  pub fn new(numerical_value: f64, has_unit: impl Into<String>) -> Self {
    Self {
      numerical_value,
      has_unit: has_unit.into(),
    }
  }

  /// Validation used across all VF entries carrying a Measure.
  /// A Measure must have a non-NaN, non-infinite, non-negative numerical value
  /// and a non-empty unit. Zero is permitted — some flows legitimately record
  /// nil-quantity observations.
  pub fn validate(&self) -> Result<(), String> {
    if self.numerical_value.is_nan() || !self.numerical_value.is_finite() {
      return Err("Measure numerical_value must be a finite number".to_string());
    }
    if self.numerical_value < 0.0 {
      return Err("Measure numerical_value cannot be negative".to_string());
    }
    if self.has_unit.trim().is_empty() {
      return Err("Measure has_unit cannot be empty".to_string());
    }
    Ok(())
  }
}

// ─── ValueFlows action enum ───────────────────────────────────────────────────
// Shared here so ValidateContributionInput (io/governance.rs) can reference it
// without needing to import from the governance integrity zome (a WASM crate).

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub enum VfAction {
  Transfer,
  Move,
  Use,
  Consume,
  Produce,
  Work,
  Modify,
  Combine,
  Separate,
  Raise,
  Lower,
  Cite,
  Accept,
  InitialTransfer,
  AccessForUse,
  TransferCustody,
}

// ─── NDO federation enums (governance integrity) ─────────────────────────────

/// Typed relationship between two NDOs in a hard link.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub enum NdoLinkType {
  Component,
  DerivedFrom,
  Supersedes,
  /// Mandatory dependency on the bootstrap protocol Nondominium NDO
  /// (REQ-OVN-PROTO-03). Every NDO HardLinks the protocol NDO as a
  /// non-removable first-layer dependency. Created at NDO-create time, so it
  /// carries no backing `fulfillment_hash` (see `NdoHardLink`).
  ProtocolDependency,
  /// A general first-layer dependency on another NDO (REQ-OVN-L-08). Fires the
  /// Layer 1 pool on BenefitReceipt alongside the protocol NDO, on equal terms.
  FirstLayerDependency,
}

impl NdoLinkType {
  /// Lineage/composition links are peer-validated and MUST carry a backing
  /// `fulfillment_hash` (EconomicEvent). Dependency links are created at
  /// NDO-create time and do not require one (REQ-OVN-L-08, REQ-OVN-PROTO-03).
  pub fn requires_fulfillment(&self) -> bool {
    matches!(
      self,
      NdoLinkType::Component | NdoLinkType::DerivedFrom | NdoLinkType::Supersedes
    )
  }
}

impl std::fmt::Display for NdoLinkType {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    let s = match self {
      NdoLinkType::Component => "component",
      NdoLinkType::DerivedFrom => "derived_from",
      NdoLinkType::Supersedes => "supersedes",
      NdoLinkType::ProtocolDependency => "protocol_dependency",
      NdoLinkType::FirstLayerDependency => "first_layer_dependency",
    };
    write!(f, "{}", s)
  }
}

// ─── License model (general, first-class; OVN License is one variant) ─────────
//
// A license is attachable to any Digital (or Hybrid) NDO and is related to the
// NDO's `property_regime` (see `constraints::check_license_coherence`). OVN
// License is one `LicenseKind` — the model is deliberately general so copyleft,
// permissive, proprietary, and the Peer Production License are first-class too.
//
// Relicensing is an anti-enclosure ratchet: a binding may only move to an equal
// or MORE open license (higher `openness_rank`), never toward enclosure, and an
// `OvnLicense` / `Nondominium` binding is frozen entirely (REQ-OVN-L-06). The
// ratchet is enforced in `zome_resource` integrity (`validate_update_license_binding`).

/// Kind of license bound to an NDO. OVN License (REQ-OVN-L-01) is one variant.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub enum LicenseKind {
  /// OVN License software module — SPDX `LicenseRef-OVN-0.1` (REQ-OVN-L-01).
  /// Requires `Commons` or `Nondominium`; irrevocable once bound (REQ-OVN-L-06).
  OvnLicense,
  /// Peer Production License (copyfarleft reciprocity).
  PeerProductionLicense,
  /// Copyleft family (GPL / AGPL / CC-BY-SA).
  Copyleft,
  /// Permissive family (MIT / Apache / BSD).
  Permissive,
  /// All-rights-reserved / proprietary copyright.
  Proprietary,
  /// Any other named license.
  Custom(String),
}

impl LicenseKind {
  /// Anti-enclosure openness ladder. Higher = more open / less enclosable.
  /// `Custom` is deliberately incomparable (returns `None`): a `Custom` binding
  /// may not ratchet to/from a ranked kind automatically — governance decides.
  pub fn openness_rank(&self) -> Option<u8> {
    match self {
      LicenseKind::Proprietary => Some(0),
      LicenseKind::Permissive => Some(1),
      LicenseKind::Copyleft => Some(2),
      LicenseKind::PeerProductionLicense => Some(3),
      LicenseKind::OvnLicense => Some(4),
      LicenseKind::Custom(_) => None,
    }
  }

  /// Irrevocable licenses cannot be changed once bound (OVN terms, REQ-OVN-L-06).
  pub fn is_irrevocable(&self) -> bool {
    matches!(self, LicenseKind::OvnLicense)
  }

  /// Canonical SPDX short identifier when one is defined for this kind.
  pub fn spdx_default(&self) -> Option<&'static str> {
    match self {
      // Custom `LicenseRef`, not an SPDX-listed / OSI-approved id (REQ-OVN-L-01).
      LicenseKind::OvnLicense => Some("LicenseRef-OVN-0.1"),
      LicenseKind::PeerProductionLicense => Some("LicenseRef-PPL"),
      _ => None,
    }
  }
}

// ─── OVN legal steward / settlement (REQ-OVN-L-07, REQ-OVN-PROTO-10) ──────────
//
// Nondominium-compatible legal standing: a steward holds *representation*, not
// private copyright co-ownership (which would be an enclosure vector). Capacities
// are separable — initiate, hold standing, receive funds (REQ-OVN-L-07).

/// Where benefit / settlement funds for an NDO or grant are directed.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub enum SettlementDestination {
  /// An agent wallet (the AgentPubKey is the settlement key).
  Agent(AgentPubKey),
  /// An NDO treasury addressed by its Layer 0 identity hash (REQ-OVN-PROTO-08).
  NdoTreasury(ActionHash),
  /// External / off-chain account reference (e.g. a Unyt account id). Opaque.
  External(String),
}

/// Who received an inflow that may fire a Benefit Redistribution Algorithm
/// (REQ-OVN-PROTO-05, dual-level BRA REQ-OVN-L-09). Group context vs NDO identity.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub enum BenefitRecipient {
  /// An NDO addressed by its Layer 0 identity hash.
  Ndo(ActionHash),
  /// A Group context (GroupProfile action hash on the group cell).
  Group(ActionHash),
}

/// Who legally stands for a covered NDO (REQ-OVN-L-07).
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub enum LegalStewardRef {
  /// A custodian organization, optionally with a signing agent key.
  Custodian {
    org_name: String,
    agent: Option<AgentPubKey>,
  },
  /// A single named representative agent.
  NamedRepresentative(AgentPubKey),
  /// Custodian org + a named representative (spec `Dual`, flattened to avoid
  /// a recursive `Box<LegalStewardRef>` inside an integrity entry).
  Dual {
    custodian_org: String,
    custodian_agent: Option<AgentPubKey>,
    representative: AgentPubKey,
  },
}

// ─── Benefit redistribution types ────────────────────────────────────────────

/// Who receives a benefit share in an Agreement clause.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub enum BeneficiaryRef {
  Agent(AgentPubKey),
  NdoComponent {
    ndo_dna_hash: DnaHash,
    ndo_identity_hash: ActionHash,
  },
}

/// Category of benefit being distributed.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub enum BenefitType {
  Monetary,
  GovernanceWeight,
  AccessRight(String),
}

/// One clause in an Agreement entry (share_percent over a BenefitType to a receiver).
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct BenefitClause {
  pub receiver: BeneficiaryRef,
  pub share_percent: f64,
  pub benefit_type: BenefitType,
  pub note: Option<String>,
}
