//! OVN License Layer 1 / Layer 2 implementation seams (Phase B+).
//!
//! This module is intentionally code-free. It collects the forward-looking
//! seams for the parts of the OVN License overlay that are NOT part of the
//! Layer 0 securing release: the Layer 1 currency pool (REQ-OVN-POOL-*), the
//! Layer 2 stigmergic Intent/Commitment machinery (REQ-OVN-INTENT-*), external
//! dependency placeholder NDOs (REQ-OVN-PLACEHOLDER-*), the canonical asset
//! store (REQ-OVN-ASSET-*), and the external-use policy (REQ-OVN-L-10).
//!
//! Each seam names its requirement IDs and the entry points it will attach to,
//! so a later implementer can find the wiring point without re-reading the
//! whole requirements document. The experimental parameters (PARAM-01..08) are
//! reproduced VERBATIM from `documentation/requirements/post-mvp/
//! ovn-license-integration.md` §15 so the governed defaults travel with the
//! code. None of these are compile-time constants (every one is Tier B/C).
//!
//! ─────────────────────────────────────────────────────────────────────────
//! SEAM: Layer 1 currency pool (REQ-OVN-POOL-01..06, REQ-OVN-L-09)
//! ─────────────────────────────────────────────────────────────────────────
//! Attaches to: `benefit_receipt::record_benefit_receipt` (the receipt is the
//!   trigger). On a non-zero inflow, resolve the recipient's Agreement / Group
//!   BRA, take the Tier-B pool rate (PARAM-01), distribute across first-layer
//!   dependencies (NdoHardLink::FirstLayerDependency + the non-removable
//!   NdoHardLink::ProtocolDependency, on equal terms — REQ-OVN-PROTO-04) using
//!   a Tier-B shape function (PARAM-02 / PARAM-03), then settle (Unyt Phase 3).
//!   Zero-fee gift/lend MUST NOT fire the pool. Layer 1 and Layer 2 are
//!   structurally independent (REQ-OVN-INTENT-06).
//!
//! ```text
//! // EXPERIMENTAL PARAMETER — PARAM-01: upstream_pool_rate
//! // Description: Fraction of gross NDO wallet inflows allocated to the upstream
//! //   dependency pool before contributor redistribution (REQ-OVN-POOL-01/02).
//! // Rationale: Too low fails reciprocity purpose; too high crushes downstream NDOs.
//! //   Needs empirical observation across first cohort of active NDOs.
//! // Status: hypothesis
//! // Hypothesis range: 0.01–0.03 (1–3%) for first cohort
//! // Governance tier: B (network-level commons governance)
//! // Falsifier: cannot be changed without a code deployment
//! // HYPOTHESIS — GOVERNED BY Tier B
//!
//! // EXPERIMENTAL PARAMETER — PARAM-02: distribution_shape_default
//! // Description: Default shape function from the canonical Tier B menu applied
//! //   when an NDO has not selected a shape (REQ-OVN-POOL-03).
//! // Rationale: Zipf (s=1.0) is the well-grounded starting point for dependency
//! //   structures in open networks; the ecosystem may reveal that most NDOs
//! //   gravitate to Cooperative or Keystone.
//! // Status: hypothesis
//! // Hypothesis: Natural / Zipf (s = 1.0)
//! // Governance tier: B
//! // Falsifier: network cannot select a different default shape via governance
//! // HYPOTHESIS — GOVERNED BY Tier B
//!
//! // EXPERIMENTAL PARAMETER — PARAM-03: shape_parameter_s_values
//! // Description: The s exponents for the three canonical shapes in weight(n) ∝ 1/n^s
//! //   (REQ-OVN-POOL-03). Cooperative / Natural / Keystone.
//! // Rationale: Starting values produce distinct hierarchy profiles; network
//! //   governance may tune or extend the menu without touching Layer 0.
//! // Status: hypothesis
//! // Hypothesis: Cooperative s=0.5; Natural s=1.0; Keystone s=2.0
//! // Governance tier: B
//! // Falsifier: shapes cannot be extended or retuned via governance
//! // HYPOTHESIS — GOVERNED BY Tier B
//! ```
//!
//! ─────────────────────────────────────────────────────────────────────────
//! SEAM: Layer 2 stigmergic Intents / Commitments (REQ-OVN-INTENT-01..06)
//! ─────────────────────────────────────────────────────────────────────────
//! Attaches to: a new `intent` module + the existing `commitment` /
//!   `fulfillment` / `ppr` flow. Intents are ValueFlows intents published on an
//!   NDO Layer 0 hash; fulfillment uses the existing Commitment→Event→Claim
//!   cycle; breach emits a low-performance PPR. Equal footing for all
//!   contribution types; no credit against the Layer 1 pool (REQ-OVN-INTENT-06).
//!
//! ```text
//! // EXPERIMENTAL PARAMETER — PARAM-04: intent_commitment_grace_period
//! // Description: Days after Commitment.due_date before an unfulfilled Layer 2
//! //   Commitment triggers a breach / low-performance PPR (REQ-OVN-INTENT-05).
//! // Rationale: Zero grace may chill voluntary commitments; excessive grace
//! //   weakens accountability. Per-NDO override may be appropriate.
//! // Status: open — no value set
//! // Hypothesis range: unset; propose after first Layer 2 pilots
//! // Governance tier: C (per-NDO option; network may set a default)
//! // Falsifier: no grace period implemented when Layer 2 breach logic ships
//! // HYPOTHESIS — GOVERNED BY Tier C
//!
//! // EXPERIMENTAL PARAMETER — PARAM-05: intent_governance_quorum
//! // Description: Who is authorized to publish Intent entries on behalf of an
//! //   upstream NDO (REQ-OVN-INTENT-01).
//! // Rationale: Full quorum reduces spam but slows need-signaling; any-contributor
//! //   is permissive and matches stigmergic openness. Gaming risk varies by NDO.
//! // Status: open
//! // Hypothesis / default: any active contributor of the NDO
//! // Governance tier: C (each NDO may restrict)
//! // Falsifier: Intent publication authority is hard-coded with no NDO override
//! // HYPOTHESIS — GOVERNED BY Tier C
//! ```
//!
//! ─────────────────────────────────────────────────────────────────────────
//! SEAM: External dependency placeholder NDOs (REQ-OVN-PLACEHOLDER-01..04)
//! ─────────────────────────────────────────────────────────────────────────
//! Attaches to: `ndo_identity::create_ndo` (creator ≠ contributor) + the pool
//!   settlement path. A placeholder NDO represents an external dependency with
//!   no claimed contributors yet; it has an invitation seam and configurable
//!   unclaimed-flow behavior.
//!
//! ```text
//! // EXPERIMENTAL PARAMETER — PARAM-06: placeholder_unclaimed_flow_behavior
//! // Description: What happens to Layer 1 pool flows sent to an external
//! //   placeholder NDO that has no claimed contributors yet
//! //   (REQ-OVN-PLACEHOLDER-04).
//! // Rationale: Escrow preserves incentive for real maintainers to claim;
//! //   return-to-sender avoids stranded funds; protocol-fund routing sustains
//! //   the commons but may weaken the claim incentive.
//! // Status: open — decision deferred
//! // Options: escrow_on_layer0 | return_to_sender | route_to_protocol_ndo_fund
//! // Governance tier: B (network default); may allow Tier C override later
//! // Falsifier: behavior is hard-coded with no network governance path
//! // HYPOTHESIS — GOVERNED BY Tier B
//! ```
//!
//! ─────────────────────────────────────────────────────────────────────────
//! SEAM: Canonical asset store (REQ-OVN-ASSET-01..04)
//! ─────────────────────────────────────────────────────────────────────────
//! Attaches to: Layer 1 `ResourceSpecification` + a CapabilitySlot package
//!   pointer for software-module NDOs. Single repo acceptable now; the version
//!   DAG is deferred (REQ-OVN-ASSET-03, see ndo-versioning.md). Hardware
//!   packages await the hardware module (REQ-OVN-HW-00).
//!
//! ─────────────────────────────────────────────────────────────────────────
//! SEAM: External-use policy (REQ-OVN-L-10)
//! ─────────────────────────────────────────────────────────────────────────
//! Attaches to: a portal/attestation layer (off the Layer 0 core) + the
//!   `ExternalUsePolicy` design-target type (specifications.md §8.6.2). Sector-
//!   blind fees; carve-outs for research, education, and personal natural-person
//!   use; de minimis (PARAM-07) and cure period (PARAM-08) are governed.
//!
//! ```text
//! // EXPERIMENTAL PARAMETER — PARAM-07: external_use_de_minimis
//! // Description: Amount or activity level below which otherwise fee-triggering
//! //   external use does not require payment (REQ-OVN-L-10).
//! // Rationale: Spare trivial experiments without sheltering sustained extraction
//! //   by organizations outside a recognized P2P relationship.
//! // Status: hypothesis
//! // Hypothesis: a low annual or per-period threshold; zero is allowed if
//! //   governance chooses no de minimis exemption
//! // Governance tier: B (network default fee schedule); artifact governance may
//! //   record a narrower schedule but MUST NOT exempt organizational internal use
//! //   outside P2P by category
//! // Falsifier: de minimis is a compile-time constant, or organizational internal
//! //   use outside P2P is fee-free regardless of threshold
//! // HYPOTHESIS — GOVERNED BY Tier B
//!
//! // EXPERIMENTAL PARAMETER — PARAM-08: external_use_cure_period
//! // Description: Time after effective notice during which a notified party may
//! //   cure a curable external-use, fee, registration, or inherited-lineage
//! //   failure before formal enforcement (REQ-OVN-L-10, REQ-OVN-L-12).
//! // Rationale: Makes good faith visible and lowers risk for small honest forks
//! //   without excusing refusal to cure.
//! // Status: hypothesis
//! // Hypothesis / default: 30 days from effective notice
//! // Excludes: willful enclosure, falsification of lineage, or other bad-faith evasion
//! // Governance tier: B (network default); MUST NOT be shortened to zero for
//! //   curable failures without a recorded governance decision
//! // Falsifier: formal enforcement of a curable failure with no notice window,
//! //   or a cure period that covers willful lineage falsification
//! // HYPOTHESIS — GOVERNED BY Tier B
//! ```
