use hdk::prelude::*;
use zome_gouvernance_integrity::*;
use nondominium_shared::io::governance::{CreateNdoHardLinkInput, GetNdoHardLinksByTypeInput};

#[derive(Debug, Serialize, Deserialize)]
pub struct NdoHardLinkRecord {
  pub action_hash: ActionHash,
  pub entry: NdoHardLink,
}

/// Create an immutable hard link between two NDOs.
/// Requires a valid EconomicEvent fulfillment hash in this DHT.
#[hdk_extern]
pub fn create_ndo_hard_link(input: CreateNdoHardLinkInput) -> ExternResult<ActionHash> {
  // Lineage/composition links MUST carry a backing EconomicEvent; dependency
  // links (ProtocolDependency/FirstLayerDependency) MUST NOT (REQ-OVN-L-08,
  // REQ-OVN-PROTO-03). Integrity enforces this too; we verify the event here.
  if input.link_type.requires_fulfillment() {
    let Some(fulfillment_hash) = input.fulfillment_hash.clone() else {
      return Err(wasm_error!(WasmErrorInner::Guest(format!(
        "{} hard link requires a fulfillment_hash",
        input.link_type
      ))));
    };
    // Verify the fulfillment_hash resolves to a valid EconomicEvent record.
    let Some(event_record) = get(fulfillment_hash, GetOptions::default())? else {
      return Err(wasm_error!(WasmErrorInner::Guest(
        "fulfillment_hash does not resolve to a valid record".to_string()
      )));
    };
    let _ = event_record
      .entry()
      .to_app_option::<EconomicEvent>()
      .map_err(|e| wasm_error!(WasmErrorInner::Serialize(e)))?
      .ok_or_else(|| wasm_error!(WasmErrorInner::Guest(
        "fulfillment_hash must reference an EconomicEvent entry".to_string()
      )))?;
  } else if input.fulfillment_hash.is_some() {
    return Err(wasm_error!(WasmErrorInner::Guest(format!(
      "{} hard link must not carry a fulfillment_hash",
      input.link_type
    ))));
  }

  let agent = agent_info()?.agent_initial_pubkey;
  let now = sys_time()?;
  let link_type_label = format!("{}", input.link_type);

  let hard_link = NdoHardLink {
    from_ndo_identity_hash: input.from_ndo_identity_hash.clone(),
    to_ndo_dna_hash: input.to_ndo_dna_hash,
    to_ndo_identity_hash: input.to_ndo_identity_hash,
    link_type: input.link_type,
    fulfillment_hash: input.fulfillment_hash,
    created_by: agent,
    created_at: now,
  };

  let action_hash = create_entry(&EntryTypes::NdoHardLink(hard_link))?;

  // NDO-centric discovery
  create_link(
    input.from_ndo_identity_hash,
    action_hash.clone(),
    LinkTypes::NdoToHardLinks,
    (),
  )?;

  // Type-categorized discovery
  let type_path = Path::from(format!("ndo.hardlink.{}", link_type_label));
  create_link(
    type_path.path_entry_hash()?,
    action_hash.clone(),
    LinkTypes::HardLinkByType,
    (),
  )?;

  Ok(action_hash)
}

/// Get all hard links originating from a given NDO identity hash.
#[hdk_extern]
pub fn get_ndo_hard_links(ndo_identity_hash: ActionHash) -> ExternResult<Vec<NdoHardLinkRecord>> {
  let links = get_links(LinkQuery::try_new(ndo_identity_hash, LinkTypes::NdoToHardLinks)?, GetStrategy::default())?;

  let mut results = Vec::new();
  for link in links {
    let Some(action_hash) = link.target.into_action_hash() else {
      continue;
    };
    let Some(record) = get(action_hash.clone(), GetOptions::default())? else {
      continue;
    };
    let Ok(Some(entry)) = record.entry().to_app_option::<NdoHardLink>() else {
      continue;
    };
    results.push(NdoHardLinkRecord { action_hash, entry });
  }
  Ok(results)
}

/// Get a single NdoHardLink by its action hash.
#[hdk_extern]
pub fn get_ndo_hard_link(action_hash: ActionHash) -> ExternResult<Option<NdoHardLinkRecord>> {
  let Some(record) = get(action_hash.clone(), GetOptions::default())? else {
    return Ok(None);
  };
  let Ok(Some(entry)) = record.entry().to_app_option::<NdoHardLink>() else {
    return Ok(None);
  };
  Ok(Some(NdoHardLinkRecord { action_hash, entry }))
}

/// Get hard links filtered by type for a given NDO identity hash.
#[hdk_extern]
pub fn get_ndo_hard_links_by_type(
  input: GetNdoHardLinksByTypeInput,
) -> ExternResult<Vec<NdoHardLinkRecord>> {
  let all = get_ndo_hard_links(input.ndo_identity_hash)?;
  Ok(
    all
      .into_iter()
      .filter(|r| r.entry.link_type == input.link_type)
      .collect(),
  )
}
