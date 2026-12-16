use crate::GovernanceError;
use hdk::prelude::*;
use zome_gouvernance_integrity::*;

// ============================================================================
// Benefit Receipt (REQ-OVN-PROTO-05)
//
// Recording a currency inflow to a Group or NDO is the trigger point for the
// dual-level BRA / Layer 1 pool (REQ-OVN-L-09, REQ-OVN-POOL-*). This function
// records the receipt as a permanent audit entry. The actual redistribution
// (pool hops to first-layer dependencies, including the protocol NDO on the same
// terms as any other — REQ-OVN-PROTO-04) is a Phase B seam.
// ============================================================================

#[derive(Serialize, Deserialize, Debug)]
pub struct RecordBenefitReceiptInput {
  pub recipient: BenefitRecipient,
  pub amount: f64,
  pub currency: String,
  pub source_event: Option<ActionHash>,
}

/// Record a benefit (currency inflow) receipt. Permanent and undeletable.
#[hdk_extern]
pub fn record_benefit_receipt(input: RecordBenefitReceiptInput) -> ExternResult<Record> {
  let recorded_by = agent_info()?.agent_initial_pubkey;
  let receipt = BenefitReceipt {
    recipient: input.recipient.clone(),
    amount: input.amount,
    currency: input.currency,
    received_at: sys_time()?,
    source_event: input.source_event,
    recorded_by,
  };
  let receipt_hash = create_entry(&EntryTypes::BenefitReceipt(receipt))?;

  // Discovery link keyed by recipient (NDO identity hash or Group hash).
  match &input.recipient {
    BenefitRecipient::Ndo(ndo_hash) => {
      create_link(
        ndo_hash.clone(),
        receipt_hash.clone(),
        LinkTypes::NdoToBenefitReceipt,
        (),
      )?;
    }
    BenefitRecipient::Group(group_hash) => {
      create_link(
        group_hash.clone(),
        receipt_hash.clone(),
        LinkTypes::GroupToBenefitReceipt,
        (),
      )?;
    }
  }

  // ── Phase B seam (REQ-OVN-POOL-01..06, REQ-OVN-L-09, REQ-OVN-PROTO-04) ──
  // On a receipt, fire the dual-level BRA:
  //   1. Resolve the recipient's Agreement (NDO) / Group BRA template.
  //   2. Compute the Tier-B-governed Layer 1 pool share (PARAM-01 pool rate).
  //   3. Distribute to first-layer dependencies (NdoHardLink::FirstLayerDependency
  //      + the non-removable protocol NDO ProtocolDependency) via settlement.
  //   4. Zero-fee gift/lend (amount == 0) must NOT fire the pool.
  // Settlement wiring (Unyt) and recursion guards are deferred to Unyt Phase 3.

  get(receipt_hash.clone(), GetOptions::default())?.ok_or_else(|| {
    GovernanceError::EntryOperationFailed("failed to fetch created BenefitReceipt".to_string())
      .into()
  })
}

/// Get all benefit receipts recorded against an NDO identity hash.
#[hdk_extern]
pub fn get_ndo_benefit_receipts(ndo_identity_hash: ActionHash) -> ExternResult<Vec<BenefitReceipt>> {
  collect_receipts(ndo_identity_hash, LinkTypes::NdoToBenefitReceipt)
}

/// Get all benefit receipts recorded against a Group hash.
#[hdk_extern]
pub fn get_group_benefit_receipts(group_hash: ActionHash) -> ExternResult<Vec<BenefitReceipt>> {
  collect_receipts(group_hash, LinkTypes::GroupToBenefitReceipt)
}

fn collect_receipts(base: ActionHash, link_type: LinkTypes) -> ExternResult<Vec<BenefitReceipt>> {
  let links = get_links(LinkQuery::try_new(base, link_type)?, GetStrategy::default())?;
  let mut receipts = Vec::new();
  for link in links {
    if let Some(action_hash) = link.target.into_action_hash() {
      if let Some(record) = get(action_hash, GetOptions::default())? {
        if let Ok(Some(receipt)) = record
          .entry()
          .to_app_option::<BenefitReceipt>()
          .map_err(|e| wasm_error!(WasmErrorInner::Guest(format!("{:?}", e))))
        {
          receipts.push(receipt);
        }
      }
    }
  }
  Ok(receipts)
}
