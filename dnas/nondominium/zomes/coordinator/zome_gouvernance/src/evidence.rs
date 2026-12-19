use crate::legal_steward::get_legal_steward;
use crate::stewardship::get_stewardship_grants;
use hdk::prelude::*;
use zome_gouvernance_integrity::*;

// ============================================================================
// OVN Evidence Package export (REQ-OVN-L-12)
//
// Read-only aggregator that assembles the counsel-ready evidence bundle for a
// covered NDO: signed contributions, lineage/transfer hard links, stewardship
// grants, the legal steward role, the license binding, and all settlement
// destinations. This is an upstream export sufficient for the minimum fork kit
// (REQ-OVN-L-11 / REQ-OVN-L-12).
//
// REQ-OVN-LEGAL-01: NOT legal advice; enforceability is UNVERIFIED. This bundle
// is evidence for a human counsel gate, not an assertion of legal standing.
// ============================================================================

#[derive(Serialize, Deserialize, Debug)]
pub struct OvnEvidencePackage {
  pub ndo_identity_hash: ActionHash,
  /// Contribution entry hashes (ValueFlows Work/Modify/Cite) attached to the NDO.
  pub signed_contributions: Vec<ActionHash>,
  /// NdoHardLink entry hashes (Component / DerivedFrom / Supersedes — lineage & transfers).
  pub hard_links: Vec<ActionHash>,
  /// CommonsStewardshipGrant entry hashes.
  pub stewardship_grants: Vec<ActionHash>,
  /// Current legal steward role, if designated (REQ-OVN-L-07).
  pub legal_steward: Option<LegalStewardRole>,
  /// The license binding record from `zome_resource`, if bound. Decode the entry
  /// to a `LicenseBinding` on the caller side (kept as Record to avoid a
  /// cross-zome type dependency).
  pub license_binding: Option<Record>,
  /// All settlement destinations referenced by grants and the legal steward role.
  pub settlement_destinations: Vec<SettlementDestination>,
  /// Counsel gate marker (REQ-OVN-LEGAL-01): enforceability unverified.
  pub legal_enforceability_verified: bool,
}

/// Assemble the OVN evidence package for an NDO. Read-only.
#[hdk_extern]
pub fn export_ovn_evidence_package(
  ndo_identity_hash: ActionHash,
) -> ExternResult<OvnEvidencePackage> {
  let signed_contributions =
    link_targets(ndo_identity_hash.clone(), LinkTypes::NdoToContributions)?;
  let hard_links = link_targets(ndo_identity_hash.clone(), LinkTypes::NdoToHardLinks)?;
  let stewardship_grant_hashes =
    link_targets(ndo_identity_hash.clone(), LinkTypes::NdoToStewardshipGrant)?;

  let legal_steward = get_legal_steward(ndo_identity_hash.clone())?;

  // Collect settlement destinations from grants + legal steward.
  let grants = get_stewardship_grants(ndo_identity_hash.clone())?;
  let mut settlement_destinations: Vec<SettlementDestination> =
    grants.into_iter().map(|g| g.settlement_destination).collect();
  if let Some(ref role) = legal_steward {
    settlement_destinations.push(role.receive_funds_destination.clone());
  }

  // Cross-zome read of the license binding (lives in zome_resource).
  let license_binding = fetch_license_record(&ndo_identity_hash)?;

  Ok(OvnEvidencePackage {
    ndo_identity_hash,
    signed_contributions,
    hard_links,
    stewardship_grants: stewardship_grant_hashes,
    legal_steward,
    license_binding,
    settlement_destinations,
    legal_enforceability_verified: false, // REQ-OVN-LEGAL-01
  })
}

fn link_targets(base: ActionHash, link_type: LinkTypes) -> ExternResult<Vec<ActionHash>> {
  let links = get_links(LinkQuery::try_new(base, link_type)?, GetStrategy::default())?;
  Ok(
    links
      .into_iter()
      .filter_map(|l| l.target.into_action_hash())
      .collect(),
  )
}

/// Cross-zome call into `zome_resource::get_license` (same cell).
fn fetch_license_record(ndo_identity_hash: &ActionHash) -> ExternResult<Option<Record>> {
  let response = call(
    CallTargetCell::Local,
    ZomeName::from("zome_resource"),
    FunctionName::from("get_license"),
    None,
    ndo_identity_hash.clone(),
  )?;
  match response {
    ZomeCallResponse::Ok(extern_io) => extern_io
      .decode::<Option<Record>>()
      .map_err(|e| wasm_error!(WasmErrorInner::Guest(format!("decode get_license: {:?}", e))).into()),
    other => Err(wasm_error!(WasmErrorInner::Guest(format!(
      "get_license cross-zome call failed: {:?}",
      other
    )))
    .into()),
  }
}
