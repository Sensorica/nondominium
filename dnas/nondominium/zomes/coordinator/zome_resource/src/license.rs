//! License binding coordinator (REQ-OVN-L-01, general license model).
//!
//! Binds a license to the digital face of an NDO. OVN License is one
//! `LicenseKind`; copyleft, permissive, proprietary, and the Peer Production
//! License are equally first-class. Coherence with the NDO's `property_regime`
//! and the anti-enclosure relicensing ratchet (opening-only; OVN / Nondominium
//! frozen) are enforced in `zome_resource` integrity (REQ-OVN-L-06).
//!
//! Soft (advisory) coherence feedback for UI dry-runs is available via
//! `check_license_constraints` without writing anything.

use crate::ResourceError;
use hdk::prelude::*;
use nondominium_shared::constraints::{
  check_license_coherence, ConstraintViolation, ResourceClassification,
};
use nondominium_shared::types::{LicenseKind, PropertyRegime, ResourceNature};
use zome_resource_integrity::*;

#[derive(Debug, Serialize, Deserialize)]
pub struct BindLicenseInput {
  pub ndo_identity_hash: ActionHash,
  pub kind: LicenseKind,
  pub license_id: String,
  pub license_version: String,
  #[serde(default)]
  pub spdx_id: Option<String>,
  #[serde(default)]
  pub coverage_explicit: bool,
  #[serde(default)]
  pub note: Option<String>,
}

#[hdk_extern]
pub fn bind_license(input: BindLicenseInput) -> ExternResult<Record> {
  let agent_info = agent_info()?;

  let binding = LicenseBinding {
    ndo_identity_hash: input.ndo_identity_hash.clone(),
    kind: input.kind,
    license_id: input.license_id,
    license_version: input.license_version,
    spdx_id: input.spdx_id,
    coverage_explicit: input.coverage_explicit,
    bound_by: agent_info.agent_initial_pubkey,
    bound_at: sys_time()?,
    note: input.note,
  };

  let binding_hash = create_entry(&EntryTypes::LicenseBinding(binding))?;

  // Layer 0 → binding (discovery / read path).
  create_link(
    input.ndo_identity_hash,
    binding_hash.clone(),
    LinkTypes::NdoToLicense,
    (),
  )?;

  get(binding_hash, GetOptions::default())?.ok_or(
    ResourceError::EntryOperationFailed("Failed to retrieve created LicenseBinding".to_string())
      .into(),
  )
}

/// Follow the `LicenseBindingUpdates` chain to the newest state of a binding.
#[hdk_extern]
pub fn get_latest_license_binding_record(
  original_action_hash: ActionHash,
) -> ExternResult<Option<Record>> {
  let links_query =
    LinkQuery::try_new(original_action_hash.clone(), LinkTypes::LicenseBindingUpdates)?;
  let links = get_links(links_query, GetStrategy::default())?;
  let latest_link = links
    .into_iter()
    .max_by(|a, b| a.timestamp.cmp(&b.timestamp));
  let latest_hash = match latest_link {
    Some(link) => link.target.into_action_hash().ok_or(
      ResourceError::EntryOperationFailed("Invalid action hash in link".to_string()),
    )?,
    None => original_action_hash,
  };
  get(latest_hash, GetOptions::default())
}

/// The current (latest) license bound to an NDO, if any.
#[hdk_extern]
pub fn get_license(ndo_identity_hash: ActionHash) -> ExternResult<Option<Record>> {
  let links_query = LinkQuery::try_new(ndo_identity_hash, LinkTypes::NdoToLicense)?;
  let links = get_links(links_query, GetStrategy::default())?;
  let latest_link = links
    .into_iter()
    .max_by(|a, b| a.timestamp.cmp(&b.timestamp));
  match latest_link {
    Some(link) => {
      let original_hash = link.target.into_action_hash().ok_or(
        ResourceError::EntryOperationFailed("Invalid action hash in NdoToLicense".to_string()),
      )?;
      get_latest_license_binding_record(original_hash)
    }
    None => Ok(None),
  }
}

#[derive(Serialize, Deserialize, Debug)]
pub struct UpdateLicenseBindingInput {
  pub original_action_hash: ActionHash,
  pub previous_action_hash: ActionHash,
  pub new_kind: LicenseKind,
  pub license_id: String,
  pub license_version: String,
  #[serde(default)]
  pub spdx_id: Option<String>,
  #[serde(default)]
  pub coverage_explicit: bool,
  #[serde(default)]
  pub note: Option<String>,
}

/// Relicense a binding. The integrity zome enforces the opening-only ratchet and
/// the OVN / Nondominium freeze (REQ-OVN-L-06); `bound_by` / `bound_at` /
/// `ndo_identity_hash` are carried over from the original unchanged.
#[hdk_extern]
pub fn update_license_binding(input: UpdateLicenseBindingInput) -> ExternResult<Record> {
  let original_record = must_get_valid_record(input.original_action_hash.clone())?;
  let original: LicenseBinding = original_record
    .entry()
    .to_app_option()
    .map_err(|e| {
      ResourceError::SerializationError(format!("Failed to deserialize LicenseBinding: {:?}", e))
    })?
    .ok_or(ResourceError::EntryOperationFailed(
      "Original LicenseBinding entry not found".to_string(),
    ))?;

  if original.bound_by != agent_info()?.agent_initial_pubkey {
    return Err(ResourceError::NotAuthor.into());
  }

  let updated = LicenseBinding {
    ndo_identity_hash: original.ndo_identity_hash.clone(),
    kind: input.new_kind,
    license_id: input.license_id,
    license_version: input.license_version,
    spdx_id: input.spdx_id,
    coverage_explicit: input.coverage_explicit,
    bound_by: original.bound_by.clone(),
    bound_at: original.bound_at,
    note: input.note,
  };

  let updated_hash = update_entry(input.previous_action_hash, &updated)?;
  create_link(
    input.original_action_hash,
    updated_hash.clone(),
    LinkTypes::LicenseBindingUpdates,
    (),
  )?;

  get(updated_hash, GetOptions::default())?.ok_or(
    ResourceError::EntryOperationFailed("Failed to retrieve updated LicenseBinding".to_string())
      .into(),
  )
}

/// The full relicensing history for a binding (original + every update).
#[hdk_extern]
pub fn get_license_history(original_action_hash: ActionHash) -> ExternResult<Vec<Record>> {
  let mut records = Vec::new();
  if let Some(original) = get(original_action_hash.clone(), GetOptions::default())? {
    records.push(original);
  }
  let links_query =
    LinkQuery::try_new(original_action_hash, LinkTypes::LicenseBindingUpdates)?;
  let mut links = get_links(links_query, GetStrategy::default())?;
  links.sort_by(|a, b| a.timestamp.cmp(&b.timestamp));
  for link in links {
    if let Some(hash) = link.target.into_action_hash() {
      if let Some(record) = get(hash, GetOptions::default())? {
        records.push(record);
      }
    }
  }
  Ok(records)
}

/// Dry-run: Hard/Soft coherence feedback for a hypothetical binding, no write.
#[derive(Debug, Serialize, Deserialize)]
pub struct CheckLicenseConstraintsInput {
  pub property_regime: PropertyRegime,
  pub resource_nature: ResourceNature,
  pub kind: LicenseKind,
}

#[hdk_extern]
pub fn check_license_constraints(
  input: CheckLicenseConstraintsInput,
) -> ExternResult<Vec<ConstraintViolation>> {
  let ctx = ResourceClassification {
    resource_nature: input.resource_nature,
    property_regime: input.property_regime,
    lifecycle_stage: None,
    rivalry_override: None,
  };
  Ok(check_license_coherence(&ctx, &input.kind))
}
