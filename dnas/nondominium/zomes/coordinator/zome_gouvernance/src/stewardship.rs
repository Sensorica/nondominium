use crate::ppr::{create_claim_links, create_secure_hash};
use crate::GovernanceError;
use hdk::ed25519::sign;
use hdk::prelude::*;
use zome_gouvernance_integrity::*;

// ============================================================================
// Commons Stewardship Grant (REQ-OVN-L-06)
//
// Signed when an improvement is accepted into a covered (Commons / Nondominium)
// NDO. It records *stewardship standing*, not private copyright co-ownership.
// Issuing the grant also mints a distinct `CommonsStewardshipGrant` PPR for the
// contributing author (REQ-OVN-L-06: a stewardship-grant category separate from
// custody / participation PPRs).
// ============================================================================

#[derive(Serialize, Deserialize, Debug)]
pub struct SignCommonsStewardshipGrantInput {
  pub ndo_identity_hash: ActionHash,
  pub contribution_hashes: Vec<ActionHash>,
  pub grant_terms_hash: String,
  pub legal_steward: LegalStewardRef,
  pub settlement_destination: SettlementDestination,
  pub note: Option<String>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct SignCommonsStewardshipGrantOutput {
  pub grant_hash: ActionHash,
  pub grant: CommonsStewardshipGrant,
  /// The stewardship-grant PPR minted for the author.
  pub ppr_hash: ActionHash,
}

/// Sign a Commons Stewardship Grant and mint the stewardship-grant PPR.
///
/// The caller is the contributing author. Integrity validation enforces that the
/// NDO is Commons or Nondominium (no private ownership) and that the grant is
/// permanent (undeletable, non-updatable).
#[hdk_extern]
pub fn sign_commons_stewardship_grant(
  input: SignCommonsStewardshipGrantInput,
) -> ExternResult<SignCommonsStewardshipGrantOutput> {
  let author = agent_info()?.agent_initial_pubkey;
  let now = sys_time()?;

  let grant = CommonsStewardshipGrant {
    ndo_identity_hash: input.ndo_identity_hash.clone(),
    contribution_hashes: input.contribution_hashes.clone(),
    author: author.clone(),
    grant_terms_hash: input.grant_terms_hash.clone(),
    legal_steward: input.legal_steward,
    settlement_destination: input.settlement_destination,
    signed_at: now,
  };

  let grant_hash = create_entry(&EntryTypes::CommonsStewardshipGrant(grant.clone()))?;

  // Discovery links: by NDO and by author.
  create_link(
    input.ndo_identity_hash.clone(),
    grant_hash.clone(),
    LinkTypes::NdoToStewardshipGrant,
    (),
  )?;
  create_link(
    author.clone(),
    grant_hash.clone(),
    LinkTypes::AgentToStewardshipGrant,
    (),
  )?;

  // Mint the stewardship-grant PPR for the author. There is no Commitment/Event
  // cycle for a grant, so the claim self-references the grant action as both
  // `fulfills` and `fulfilled_by` (documented single-party securing-phase claim).
  let ppr_hash = mint_stewardship_grant_ppr(&author, &grant_hash, &input.ndo_identity_hash, now)?;

  Ok(SignCommonsStewardshipGrantOutput {
    grant_hash,
    grant,
    ppr_hash,
  })
}

/// Get all stewardship grants attached to an NDO.
#[hdk_extern]
pub fn get_stewardship_grants(ndo_identity_hash: ActionHash) -> ExternResult<Vec<CommonsStewardshipGrant>> {
  let links = get_links(
    LinkQuery::try_new(ndo_identity_hash, LinkTypes::NdoToStewardshipGrant)?,
    GetStrategy::default(),
  )?;
  let mut grants = Vec::new();
  for link in links {
    if let Some(action_hash) = link.target.into_action_hash() {
      if let Some(record) = get(action_hash, GetOptions::default())? {
        if let Ok(Some(grant)) = record
          .entry()
          .to_app_option::<CommonsStewardshipGrant>()
          .map_err(|e| wasm_error!(WasmErrorInner::Guest(format!("{:?}", e))))
        {
          grants.push(grant);
        }
      }
    }
  }
  Ok(grants)
}

/// Build and commit the author's stewardship-grant PPR.
fn mint_stewardship_grant_ppr(
  author: &AgentPubKey,
  grant_hash: &ActionHash,
  ndo_identity_hash: &ActionHash,
  now: Timestamp,
) -> ExternResult<ActionHash> {
  // Sign over the grant action hash (contextual, author-only). The counterparty
  // signature is a placeholder; a legal steward may countersign via the existing
  // `sign_participation_claim` flow when a steward key is resolvable.
  let signed_data_hash = create_secure_hash(grant_hash.get_raw_39())?;
  let author_signature = sign(author.clone(), grant_hash.get_raw_39().to_vec())?;
  let placeholder = Signature([0u8; 64]);

  let signature = CryptographicSignature::new(
    author_signature,
    placeholder,
    signed_data_hash,
    now,
  );

  let claim = PrivateParticipationClaim::new(
    grant_hash.clone(),
    grant_hash.clone(),
    ParticipationClaimType::CommonsStewardshipGrant,
    PerformanceMetrics::default(),
    signature,
    author.clone(),
    Some(ndo_identity_hash.clone()),
    Some("Commons stewardship grant (REQ-OVN-L-06)".to_string()),
    now,
  )
  .map_err(|e| GovernanceError::InvalidInput(e))?;

  let claim_hash = create_entry(&EntryTypes::PrivateParticipationClaim(claim.clone()))?;
  create_claim_links(&claim_hash, &claim, author)?;
  Ok(claim_hash)
}
