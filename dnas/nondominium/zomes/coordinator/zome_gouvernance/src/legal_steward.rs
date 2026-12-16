use crate::GovernanceError;
use hdk::prelude::*;
use zome_gouvernance_integrity::*;

// ============================================================================
// Legal Steward Role (REQ-OVN-L-07, REQ-OVN-PROTO-10)
//
// Who legally stands for a covered NDO. Capacities are separable (initiate /
// hold standing / receive funds). Nondominium-compatible: representation, not
// private copyright co-ownership. Re-designable via versioned update.
// ============================================================================

#[derive(Serialize, Deserialize, Debug)]
pub struct DesignateLegalStewardInput {
  pub ndo_identity_hash: ActionHash,
  pub stewards: LegalStewardRef,
  pub can_initiate: bool,
  pub can_hold_standing: bool,
  pub receive_funds_destination: SettlementDestination,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct UpdateLegalStewardInput {
  /// The LegalStewardRole action hash being re-designated (create or prior update).
  pub previous_role_hash: ActionHash,
  pub ndo_identity_hash: ActionHash,
  pub stewards: LegalStewardRef,
  pub can_initiate: bool,
  pub can_hold_standing: bool,
  pub receive_funds_destination: SettlementDestination,
}

/// Designate the legal steward of an NDO. One create per NDO is expected; a
/// re-designation uses `update_legal_steward`.
#[hdk_extern]
pub fn designate_legal_steward(input: DesignateLegalStewardInput) -> ExternResult<Record> {
  let designated_by = agent_info()?.agent_initial_pubkey;
  let role = LegalStewardRole {
    ndo_identity_hash: input.ndo_identity_hash.clone(),
    stewards: input.stewards,
    can_initiate: input.can_initiate,
    can_hold_standing: input.can_hold_standing,
    receive_funds_destination: input.receive_funds_destination,
    designated_by,
    designated_at: sys_time()?,
  };
  let role_hash = create_entry(&EntryTypes::LegalStewardRole(role))?;
  create_link(
    input.ndo_identity_hash,
    role_hash.clone(),
    LinkTypes::NdoToLegalSteward,
    (),
  )?;
  get(role_hash.clone(), GetOptions::default())?.ok_or_else(|| {
    GovernanceError::EntryOperationFailed("failed to fetch created LegalStewardRole".to_string())
      .into()
  })
}

/// Re-designate the legal steward (versioned update; ndo_identity_hash immutable).
#[hdk_extern]
pub fn update_legal_steward(input: UpdateLegalStewardInput) -> ExternResult<Record> {
  let designated_by = agent_info()?.agent_initial_pubkey;
  let role = LegalStewardRole {
    ndo_identity_hash: input.ndo_identity_hash.clone(),
    stewards: input.stewards,
    can_initiate: input.can_initiate,
    can_hold_standing: input.can_hold_standing,
    receive_funds_destination: input.receive_funds_destination,
    designated_by,
    designated_at: sys_time()?,
  };
  let updated_hash = update_entry(input.previous_role_hash.clone(), &role)?;
  create_link(
    input.previous_role_hash,
    updated_hash.clone(),
    LinkTypes::LegalStewardUpdates,
    (),
  )?;
  get(updated_hash, GetOptions::default())?.ok_or_else(|| {
    GovernanceError::EntryOperationFailed("failed to fetch updated LegalStewardRole".to_string())
      .into()
  })
}

/// Get the current legal steward of an NDO (latest version along the update chain).
#[hdk_extern]
pub fn get_legal_steward(ndo_identity_hash: ActionHash) -> ExternResult<Option<LegalStewardRole>> {
  let links = get_links(
    LinkQuery::try_new(ndo_identity_hash, LinkTypes::NdoToLegalSteward)?,
    GetStrategy::default(),
  )?;
  // Expect a single create per NDO; take the first and resolve to latest version.
  let Some(link) = links.into_iter().next() else {
    return Ok(None);
  };
  let Some(create_hash) = link.target.into_action_hash() else {
    return Ok(None);
  };
  let latest_hash = resolve_latest_steward(create_hash)?;
  let Some(record) = get(latest_hash, GetOptions::default())? else {
    return Ok(None);
  };
  record
    .entry()
    .to_app_option::<LegalStewardRole>()
    .map_err(|e| wasm_error!(WasmErrorInner::Guest(format!("{:?}", e))).into())
}

/// Walk `LegalStewardUpdates` links to the tip of the re-designation chain.
fn resolve_latest_steward(mut hash: ActionHash) -> ExternResult<ActionHash> {
  loop {
    let updates = get_links(
      LinkQuery::try_new(hash.clone(), LinkTypes::LegalStewardUpdates)?,
      GetStrategy::default(),
    )?;
    match updates.into_iter().filter_map(|l| l.target.into_action_hash()).next() {
      Some(next) => hash = next,
      None => return Ok(hash),
    }
  }
}
