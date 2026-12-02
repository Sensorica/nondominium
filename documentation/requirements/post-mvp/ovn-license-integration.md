# OVN License Integration: Software Module, Protocol Sustainability, and Deferred Hardware Module

**Status**: Post-MVP Design / Normative Requirements  
**Created**: 2026-12-01  
**Relates to**: `ndo_prima_materia.md`, `lobby-dna.md`, `unyt-integration.md`, `requirements.md`, `governance.md`, `resources.md`  
**Normative license draft (external)**: [About Licensing (Drive)](https://docs.google.com/document/d/12E9LpzyZGY8WS8PnomUOicMgAhLC9Q2X2yoOmV0zsYs/edit)  
**Interop annex (R1–R12 / N1–N12)**: writing_papers_ai `posts/OVN-License/publish.md`  
**Repo LICENSE.md**: historical floor-based sketch — replace when Drive draft freezes; not a second standard.

---

## 1. Purpose

This document makes the OVN License operable inside Nondominium by:

1. Binding the **current OVN License software module** to qualifying NDOs (R1–R12 minimum; N1–N12 nice-to-have).
2. Defining a **protocol sustainability overlay** so economic activity coordinated on the Nondominium hApp sustains the bootstrap **Nondominium NDO** and its first-layer dependencies (benefit-triggered **0.0001%** trickle).
3. Reserving a seam for a future **OVN License hardware module** (hardware designs) without inventing terms before that Drive draft exists.
4. Specifying a **canonical Layer 1 information store** for software-module NDOs (single package/repo acceptable now; versioning DAG later).

This is **not** legal advice. Courtroom enforceability remains UNVERIFIED until Canadian counsel review.

---

## 2. Binding model (two layers — do not collapse)

### 2.1 Software module (NOW)

**Applies when all of the following hold:**

- `ResourceNature::Digital`
- `PropertyRegime::Commons` **or** `PropertyRegime::Nondominium`
- Artifact class is **software** (applications, libraries, source, binaries, APIs, scripts, build/deployment specs) and closely associated **software documentation / methods** packaged with that software

Normative REQs: `REQ-OVN-L-*` (maps R1–R12), `REQ-OVN-N-*` (maps N1–N12), `REQ-OVN-ASSET-*` for the canonical package.

### 2.2 Hardware module (FUTURE — deferred)

Like classical FOSS vs open-hardware licensing, **hardware designs** require a separate OVN resource-specific module.

- **Do not** claim hardware designs are covered by the software OVN License.
- Reserved IDs: `REQ-OVN-HW-*` (see §8). No normative binding until the Drive hardware draft is finalized.
- Physical equipment **instances** (e.g. a concrete 3D printer as a Physical NDO) are **not** copyright-licensed under either module.

### 2.3 Protocol sustainability overlay (ALL NDOs)

Every NDO of any nature/regime that receives **currency-denominated tangible benefits** into its wallet/settlement rail—because activity was coordinated on the Nondominium hApp—MUST allocate **0.0001%** of that inflow to the bootstrap **Nondominium NDO**.

- Zero-fee gift / free lend / free share → no wallet inflow → **no** trickle.
- Rent, sale, external-use fee, cascade receipt, or other currency inflow → trickle fires.
- Rationale: using the hApp touches the OVN-licensed protocol NDO; sustainability follows **benefit events**, not asset nature.

Normative REQs: `REQ-OVN-PROTO-*`.

### 2.4 Hybrid NDOs

| Face | Binding |
|------|---------|
| Software / docs package (Digital + Commons/Nondominium) | Software OVN module (`REQ-OVN-L-*`) |
| Hardware design package | Deferred (`REQ-OVN-HW-*`) |
| Physical instance | Protocol overlay only on wallet inflows |

---

## 3. Mapping: R1–R12 → `REQ-OVN-L-*`

| Annex | Intent | REQ ID | Notes |
|-------|--------|--------|-------|
| R1 | License id/version + regime; network presence ≠ coverage | **REQ-OVN-L-01** | Machine-readable mark on Layer 0 / Agreement |
| R2 | Agent identity + signatures | **REQ-OVN-L-02** | Holochain keys; signed contribs/grants/acceptances |
| R3 | Contribution accounting + individual authorship links | **REQ-OVN-L-03** | Extends `REQ-NDO-EXT-07–11` |
| R4 | Separate economic context vs covered resource | **REQ-OVN-L-04** | Groups/work contexts vs NDO; see revised `REQ-GROUP-17` |
| R5 | Improvement submit / accept / contribution transfer | **REQ-OVN-L-05** | Group→NDO path with provenance |
| R6 | Commons stewardship grant at acceptance | **REQ-OVN-L-06** | Agreement + stewardship-grant PPR; not co-ownership |
| R7 | Legal steward role (initiate / standing / receive-funds) | **REQ-OVN-L-07** | Distinct from operational custodian |
| R8 | First-layer dependency / lineage links | **REQ-OVN-L-08** | Extends `REQ-NDO-EXT-01–06`; citation/use events |
| R9 | Dual-level BRA + resource→contributor outflow | **REQ-OVN-L-09** | Group BRA then NDO BRA; Unyt or Custodian fiat |
| R10 | P2P vs external-use classification + assent evidence | **REQ-OVN-L-10** | Portal/attestation objects |
| R11 | Forkability with license/lineage/grant inheritance | **REQ-OVN-L-11** | Default: point-to-parent for prior grants |
| R12 | Counsel-ready evidence export | **REQ-OVN-L-12** | Export package; enforceability is counsel |

### 3.1 Software-module requirements (normative)

- **REQ-OVN-L-01: License and regime binding.** Each software-module covered NDO SHALL carry a machine-readable (or unambiguously queryable) mark of: OVN License software-module identity and version; `property_regime` of `Commons` or `Nondominium`; and an explicit statement that DHT presence alone does not imply coverage.  
  **Falsifier:** a Digital Commons/Nondominium software NDO with no license identity/version queryable from the DHT or exported evidence package.

- **REQ-OVN-L-02: Signatures.** Participants SHALL cryptographically sign contribution records, stewardship grants, and acceptances intended for standing or BRA. Anonymous unsigned logs SHALL NOT qualify as authorship evidence for R6/R12 paths.

- **REQ-OVN-L-03: Individual authorship under collective logging.** Contributions MAY be logged under a Group (context) agent for venture accounting; individual author links MUST still be retained for work that may enter a covered NDO.

- **REQ-OVN-L-04: Context vs resource governance.** Work organization (planning, venture revenue, which resources are used) MUST remain distinguishable from NDO artifact governance (what enters the canonical package, evolution, fork). Multiple Groups MAY work on one covered NDO.

- **REQ-OVN-L-05: Improvement transfer.** When a Group proposes an improvement, NDO peer governance MUST accept or reject. On acceptance, relevant signed contribution records MUST transfer into the NDO contribution set with provenance preserved (authors, Group context, content hashes, signatures, acceptance event).

- **REQ-OVN-L-06: Commons Stewardship Grant.** Acceptance into a software-module covered NDO MUST require each author of the accepted set to sign a Commons Stewardship Grant that: places the contribution under irrevocable OVN software-module terms; grants an exclusive licence or enforcement-only assignment to the designated legal steward; bans proprietary relicensing by the steward; routes fees/remedies to the NDO or Custodian settlement destination for BRA; allows steward replacement by NDO governance. Encode as ValueFlows `Agreement` plus a new **stewardship-grant** PPR category (acknowledgment, not co-ownership, not custody PPR). Private copyright co-ownership among contributors MUST NOT be the standing mechanism.  
  **Falsifier:** canonical acceptance without grants, or a grant that assigns private ownership of a `Nondominium`-regime resource.

- **REQ-OVN-L-07: Legal steward.** The system MUST support designation of a legal steward (fiduciary Custodian organization and/or governance-named natural person) with three separable capacities: initiate enforcement; hold standing to act; receive funds (into NDO/Custodian wallet—not private royalties). Records MUST show who currently holds the role. Operational `EconomicResource.custodian` is NOT this role.

- **REQ-OVN-L-08: First-layer dependencies.** Processes or resources that use upstream covered resources MUST record first-layer dependency links so benefit hops and license inheritance have a graph. Prefer `NdoHardLink` and/or typed citation/use events that identify first-layer targets for BRA.

- **REQ-OVN-L-09: Dual-level benefit redistribution.** Tangible benefits received by an economic context (Group) MUST trigger: (a) immediate peer-governed allocation to first-layer dependency covered NDOs (or their settlement rails); (b) redistribution of the remainder under that Group’s rules. When a covered NDO receives a share, its NDO BRA MUST pay entitled contributors (person or Group agents), MAY retain an NDO fund, and MAY cascade further to first-layer dependency NDOs. Settlement MAY be automated (Unyt) or mandated to a Custodian for fiat.

- **REQ-OVN-L-10: P2P vs external use.** The network or portal MUST distinguish use inside a recognized P2P arrangement from external use requiring registration, an external-use agreement, and peer-governed monetary terms. Assent evidence (terms version, identity, assent, timestamp) MUST be retainable. License payments are **not** contributions (**REQ-OVN-PROTO-06**).

- **REQ-OVN-L-11: Fork inheritance.** Forking a covered NDO MUST remain possible under peer rules, MUST carry license identity/version, contribution/lineage history, and stewardship-grant restraints forward, and MUST NOT allow dropping those restraints to privatize prior commons contributions. Default for prior grants: point-to-parent; new contributions require new grants.

- **REQ-OVN-L-12: Evidence export.** The system MUST export a counsel-ready package: signed contributions, transfers, stewardship grants, steward designation, license/version ids, settlement destinations. Enforceability in any jurisdiction remains a counsel matter.

---

## 4. Mapping: N1–N12 → `REQ-OVN-N-*`

| Annex | Intent | REQ ID | Closest existing / gap |
|-------|--------|--------|------------------------|
| N1 | Automated settlement rails | **REQ-OVN-N-01** | Unyt `REQ-NDO-CS-07–11` |
| N2 | Content-addressed artifacts + version DAGs | **REQ-OVN-N-02** | `REQ-NDO-L1-06`, digital-integrity, `ndo-versioning.md` |
| N3 | Entitlement / fee-schedule objects | **REQ-OVN-N-03** | Extend `Agreement` / Unyt rule data |
| N4 | External-use attestation portal | **REQ-OVN-N-04** | New UI/portal |
| N5 | Circular / duplicate citation handling | **REQ-OVN-N-05** | New protocol rules |
| N6 | Participation receipts ≠ stewardship grants | **REQ-OVN-N-06** | Existing `REQ-PPR-*`; keep categories distinct |
| N7 | Cross-network recognition | **REQ-OVN-N-07** | Flowsta `REQ-NDO-CS-12–15`, `REQ-AGENT-12` |
| N8 | Low-fee nuisance defaults | **REQ-OVN-N-08** | Peer-governed fee schedules |
| N9 | Sponsor vs contributor | **REQ-OVN-N-09** | New distinction |
| N10 | Market-interface (Exchange) firm | **REQ-OVN-N-10** | OVN periphery doctrine |
| N11 | Simulation / audit tooling | **REQ-OVN-N-11** | Sibling simulators |
| N12 | Privacy-preserving selective disclosure | **REQ-OVN-N-12** | Cap grants / ZKP path `REQ-AGENT-13` |

### 4.1 Nice-to-have requirements (normative targets)

- **REQ-OVN-N-01:** Smart agreements or equivalent SHALL be able to fire R9 / protocol splits on `BenefitReceipt` events without manual bookkeeping (depends on Unyt Phase 2–3).
- **REQ-OVN-N-02:** Content addressing and version graphs SHOULD make lineage and package integrity cheap to verify; full DAG is post-MVP (`ndo-versioning.md`).
- **REQ-OVN-N-03:** Portable entitlement and fee-schedule artifacts SHOULD describe who is owed what under which license version.
- **REQ-OVN-N-04:** An external-use portal SHOULD bind authorized organizational representatives, record fee-schedule versions, and state consequences for copies obtained outside the portal.
- **REQ-OVN-N-05:** Protocol rules SHOULD prevent infinite cascade loops and unfair double-pay on duplicate citations.
- **REQ-OVN-N-06:** Bilateral PPRs for participation quality remain available and MUST stay distinct from stewardship-grant PPRs; no global farmable score aggregator.
- **REQ-OVN-N-07:** Cross-network recognition hooks SHOULD allow reciprocity fulfilment to be attributed across networks (Flowsta DID path preferred).
- **REQ-OVN-N-08:** Default external fee schedules SHOULD be low nuisance (invite commoners; mild friction for extractive free-riding)—not a high wall.
- **REQ-OVN-N-09:** Sponsor capital (attention without buying governance) MUST remain distinct from logged contribution that earns governance and benefit shares.
- **REQ-OVN-N-10:** An optional Exchange / market-interface firm MAY sit at the periphery for product liability and sales, contractually bound to share with the contribution ledger, without owning the commons.
- **REQ-OVN-N-11:** Offline or sibling BRA simulators SHOULD support cascade stress tests before production rule changes.
- **REQ-OVN-N-12:** Agents SHOULD be able to keep sensitive participation detail private while still proving stewardship grants and payment compliance to stewards or counsel.

---

## 5. Protocol sustainability overlay (`REQ-OVN-PROTO-*`)

- **REQ-OVN-PROTO-01: Bootstrap Nondominium NDO.** When the hApp goes live, a protocol **Nondominium NDO** SHALL be provisioned by default: `ResourceNature::Digital`, `PropertyRegime::Nondominium`, software-module OVN License bound (`REQ-OVN-L-01`), carrying the hApp’s canonical package (`REQ-OVN-ASSET-*`).  
  **Falsifier:** a fresh network with no discoverable protocol NDO.

- **REQ-OVN-PROTO-02: Anchor in every Group.** On Group create (and ensure-membership join), the protocol NDO SHALL be associated/anchored so it is discoverable in every Group context.  
  **Falsifier:** a new Group with no protocol NDO anchor.

- **REQ-OVN-PROTO-03: Mandatory HardLink to protocol NDO.** Every newly created NDO MUST create an immutable hard link to the Nondominium protocol NDO (protocol dependency / lineage), in addition to any resource-specific `Component` / `DerivedFrom` / `Supersedes` links.  
  **Falsifier:** an NDO create that succeeds without a protocol HardLink.

- **REQ-OVN-PROTO-04: Mandatory BRA template.** Every NDO MUST have a Layer-2 benefit-redistribution `Agreement` (Unyt Smart Agreement template when Unyt is active) that:
  1. Requires **0.0001%** of all currency-based benefits entering that NDO (any supported currency) to the Nondominium protocol NDO;
  2. For software-module covered NDOs, requires peer-governed first-layer dependency outflows per `REQ-OVN-L-09`;
  3. Is editable by creators/contributors **except** the hard protocol 0.0001% clause, which MUST NOT be removable.  
  **Falsifier:** an NDO Agreement that omits or strips the 0.0001% clause.

- **REQ-OVN-PROTO-05: BenefitReceipt trigger.** The 0.0001% trickle and license-linked first-layer hops SHALL fire on a typed **BenefitReceipt** (or equivalent settlement event) when currency enters an NDO or Group wallet—not on zero-fee use. Unyt automation or Custodian fiat mandate SHALL listen to this event.

- **REQ-OVN-PROTO-06: LicensePayment ≠ Contribution.** External license payments and protocol trickle receipts are **not** contributions and MUST NOT create contribution or governance standing by themselves.

- **REQ-OVN-PROTO-07: External payments to protocol NDO.** External users of the hApp / protocol NDO pay into the Nondominium NDO wallet (Unyt) or via a Custodian fiat rail. Destination MUST be the protocol NDO settlement record, not a private agent.

- **REQ-OVN-PROTO-08: Protocol fund access via NDO governance.** Spending from the Nondominium NDO treasury is only via that NDO’s governance. No individual agent owns the funds.

- **REQ-OVN-PROTO-09: Capability-surface funding.** Future functionality plugged in through the CapabilitySlot surface SHOULD be fueled/rewarded from protocol-NDO funds under protocol-NDO governance.

- **REQ-OVN-PROTO-10: NDO settlement destination.** Each NDO MUST expose a settlement destination (wallet / Custodian rail) distinct from operational resource custodianship, used by BRA and external-use fees.

---

## 6. Canonical asset store (`REQ-OVN-ASSET-*`)

- **REQ-OVN-ASSET-01: Canonical package.** Every software-module OVN-licensed NDO MUST carry a Layer-1 information store sufficient to access and use it (code, docs, manifests). The NDO is the **canonical trusted source** for that artifact (community download/trust root), not a third-party foundation by default.

- **REQ-OVN-ASSET-02: Single package acceptable now.** A single repository or package pointer via `DigitalAsset` / CapabilitySlot (`REQ-NDO-L1-06`) is acceptable for the first implementation.

- **REQ-OVN-ASSET-03: Versioning deferred.** Full versioning DAG / multi-version canonical history remains post-MVP. See `ndo-versioning.md`. Do not claim multi-version canonical history ships with ASSET-01/02.

- **REQ-OVN-ASSET-04: Hardware packages.** Completeness and license binding for hardware-design packages await `REQ-OVN-HW-*`. DigitalAsset storage MAY be used earlier as data only without implying software-module coverage.

---

## 7. Dual-level BRA and Group governance

OVN License R9 and Sensorica practice require:

1. **Group (economic context)** receives tangible benefits → Group BRA immediately pays first-layer dependency NDOs → remainder under Group rules.
2. **NDO** receives a share → NDO BRA pays contributors (persons and/or Groups), optional NDO fund, optional further dependency cascade.

This **revises** the earlier reading of `REQ-GROUP-17` that forbade Group benefit distribution. Groups **do** run venture BRA for benefits they receive; NDO BRA remains for NDO-received shares; NDO artifact governance still supersedes Group rules for what enters the canonical package (`REQ-GROUP-18`, `REQ-OVN-L-04`).

See `lobby-dna.md` (updated `REQ-GROUP-17`) and Unyt integration for settlement wiring.

---

## 8. Future: OVN License — Hardware Module (`REQ-OVN-HW-*` reserved)

**Status:** Deferred. Drive hardware-module draft **not finalized**.

Reserved placeholders (non-binding until a draft exists):

- **REQ-OVN-HW-00:** When the OVN License hardware module is published, Nondominium SHALL bind hardware-design NDOs under that module via a parallel requirement family; until then, hardware designs MUST NOT be marked as covered by the software OVN License identity/version.
- Further `REQ-OVN-HW-01+` IDs SHALL be allocated only after the Drive hardware text freezes.

**Implementation plan:** checklist item in `implementation_plan.md` §12.8 — do not invent license terms in this repository before that draft.

---

## 9. Counsel gate

- **REQ-OVN-LEGAL-01:** All claims of Canadian courtroom standing, electronic writing/signature under Copyright Act ss.13(4) and 41.23, exclusive-licence form, and third-party beneficiary fee claims remain **UNVERIFIED** until counsel review. Protocol design MAY proceed; production reliance on enforceability MUST NOT.

---

## 10. Implementation phasing (summary)

Detailed checklist: `documentation/implementation_plan.md` §12.8.

| Phase | Deliverable |
|-------|-------------|
| A — Spec/data | License binding fields; stewardship grant Agreement + PPR category; legal steward record; BenefitReceipt; settlement destination |
| B — Protocol NDO | Bootstrap NDO; Group anchor; HardLink-on-create; BRA template with immutable 0.0001% |
| C — Asset store | Single canonical package / DigitalAsset; versioning reminder |
| D — Settlement | Unyt automation + Custodian fiat mandate; dual-level Group→NDO BRA |
| E — External use | Registration/attestation portal after Drive software draft freeze |
| F — Evidence / forks | Export package; fork grant inheritance |
| G — Capability funding | Protocol-NDO funding for CapabilitySlot tools |
| H — Hardware module | Await Drive draft; allocate `REQ-OVN-HW-*` |

---

## 11. Cross-references

| Topic | Document |
|-------|----------|
| NDO three-layer model | `ndo_prima_materia.md` |
| Hard links / Contribution / Agreement | `lobby-dna.md` REQ-NDO-EXT-* |
| Unyt Smart Agreements | `unyt-integration.md` |
| Project know-how packages | `project-type-ndo-specifications.md` |
| Digital integrity | `digital-resource-integrity.md` |
| Versioning DAG | `ndo-versioning.md` |
| PRD index | `requirements.md` |
| Specs | `specifications/specifications.md` |

---

*Living document. When the Drive Common Framework / Software Module freezes, update license identity/version strings here and coordinate LICENSE.md replacement. When the hardware module drafts, expand §8.*
