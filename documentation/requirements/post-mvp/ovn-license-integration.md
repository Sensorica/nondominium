# OVN License Integration: Software Module, Protocol Sustainability, and Deferred Hardware Module

**Status**: Post-MVP Design / Normative Requirements  
**Created**: 2026-12-01  
**Relates to**: `ndo_prima_materia.md`, `lobby-dna.md`, `unyt-integration.md`, `requirements.md`, `governance.md`, `resources.md`  
**Current license text**: writing_papers_ai `posts/OVN-License/OVN-license-0.1.md` (Common Framework + Software Module; SPDX `LicenseRef-OVN-0.1`)  
**Historical / counsel source**: [About Licensing (Drive)](https://docs.google.com/document/d/12E9LpzyZGY8WS8PnomUOicMgAhLC9Q2X2yoOmV0zsYs/edit)  
**Interop annex (R1–R12 / N1–N12)**: writing_papers_ai `posts/OVN-License/publish.md`  
**Repo LICENSE.md**: historical floor-based sketch — replace when the license text freezes; not a second standard.

---

## 1. Purpose

This document makes the OVN License operable inside Nondominium by:

1. Binding the **current OVN License software module** to qualifying NDOs (R1–R12 minimum; N1–N12 nice-to-have).
2. Defining a **protocol sustainability overlay** so the bootstrap **Nondominium NDO** is a universal first-layer dependency of every other NDO (mandatory HardLink + Layer 1 pool share — no separate fixed-rate trickle).
3. Specifying a **two-layer reciprocity architecture**: Layer 1 automatic currency pool distribution among first-layer dependencies (`REQ-OVN-POOL-*`); Layer 2 stigmergic commitment machinery for all contribution types (`REQ-OVN-INTENT-*`).
4. Reserving a seam for a future **OVN License hardware module** (hardware designs) without inventing terms before that Drive draft exists.
5. Specifying a **canonical Layer 1 information store** for software-module NDOs (single package/repo acceptable now; versioning DAG later).
6. Enabling **external dependency placeholder NDOs** so network agents can instantiate NDOs for open-source projects outside the network and invite their real developers (`REQ-OVN-PLACEHOLDER-*`).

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

The **Nondominium NDO** is a universal first-layer dependency of every other NDO: without the hApp, no NDO can exist. `REQ-OVN-PROTO-03` (mandatory `NdoHardLink` from every NDO to the protocol NDO) declares this structural obligation. Sustainability flows through the same Layer 1 pool mechanism defined in §12 — the Nondominium NDO receives its share from every NDO's upstream pool, ranked and weighted like any other dependency. No separate fixed-rate trickle clause is needed.

- Zero-fee gift / free lend / free share → no wallet inflow → **no** Layer 1 pool fire.
- Rent, sale, external-use fee, cascade receipt, or other currency inflow → Layer 1 pool fires (`REQ-OVN-POOL-01`), and the protocol NDO is included among recipients by virtue of the HardLink.
- Rationale: the protocol NDO is treated like any other NDO under the reciprocity architecture; automatic inclusion in every Group and every NDO dependency graph is the sustainability guarantee — not a privileged extraction rate.

Normative REQs: `REQ-OVN-PROTO-*`, `REQ-OVN-POOL-*`.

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
| R1 | License id/version + regime + SPDX `LicenseRef-OVN-0.1`; network presence ≠ coverage | **REQ-OVN-L-01** | Machine-readable mark on Layer 0 / Agreement |
| R2 | Agent identity + signatures | **REQ-OVN-L-02** | Holochain keys; signed contribs/grants/acceptances |
| R3 | Contribution accounting + individual authorship links | **REQ-OVN-L-03** | Extends `REQ-NDO-EXT-07–11` |
| R4 | Separate economic context vs covered resource | **REQ-OVN-L-04** | Groups/work contexts vs NDO; see revised `REQ-GROUP-17` |
| R5 | Improvement submit / accept / contribution transfer | **REQ-OVN-L-05** | Group→NDO path with provenance |
| R6 | Commons stewardship grant at acceptance | **REQ-OVN-L-06** | Agreement + stewardship-grant PPR; not co-ownership |
| R7 | Legal steward role (initiate / standing / receive-funds) | **REQ-OVN-L-07** | Distinct from operational custodian |
| R8 | First-layer dependency / lineage links | **REQ-OVN-L-08** | Extends `REQ-NDO-EXT-01–06`; citation/use events |
| R9 | Dual-level BRA + resource→contributor outflow | **REQ-OVN-L-09** | Group BRA then NDO BRA; Unyt or Custodian fiat |
| R10 | P2P vs external-use classification + sector-blind fees + carve-outs + assent | **REQ-OVN-L-10** | Portal/attestation objects; PARAM-07/08 |
| R11 | Fork right + minimum fork kit (lineage is anti-enclosure) | **REQ-OVN-L-11** | Tooling export satisfies inherited lineage |
| R12 | Counsel-ready evidence export sufficient for the fork kit | **REQ-OVN-L-12** | Export package; enforceability is counsel |

### 3.1 Software-module requirements (normative)

- **REQ-OVN-L-01: License and regime binding.** Each software-module covered NDO SHALL carry a machine-readable (or unambiguously queryable) mark of: OVN License software-module identity and version; SPDX short identifier `LicenseRef-OVN-0.1`; `property_regime` of `Commons` or `Nondominium`; and an explicit statement that DHT presence alone does not imply coverage. `LicenseRef-OVN-0.1` is a custom SPDX `LicenseRef` for repository metadata (`Cargo.toml`, `package.json`, REUSE / `SPDX-License-Identifier`). It is not an SPDX License List entry and MUST NOT be represented as SPDX-listed or OSI-approved by the short form alone. The human-readable license file remains the primary license text.  
  **Falsifier:** a Digital Commons/Nondominium software NDO with no license identity/version queryable from the DHT or exported evidence package, or a machine-readable declaration that omits `LicenseRef-OVN-0.1` where SPDX metadata is used.

- **REQ-OVN-L-02: Signatures.** Participants SHALL cryptographically sign contribution records, stewardship grants, and acceptances intended for standing or BRA. Anonymous unsigned logs SHALL NOT qualify as authorship evidence for R6/R12 paths.

- **REQ-OVN-L-03: Individual authorship under collective logging.** Contributions MAY be logged under a Group (context) agent for venture accounting; individual author links MUST still be retained for work that may enter a covered NDO.

- **REQ-OVN-L-04: Context vs resource governance.** Work organization (planning, venture revenue, which resources are used) MUST remain distinguishable from NDO artifact governance (what enters the canonical package, evolution, fork). Multiple Groups MAY work on one covered NDO.

- **REQ-OVN-L-05: Improvement transfer.** When a Group proposes an improvement, NDO peer governance MUST accept or reject. On acceptance, relevant signed contribution records MUST transfer into the NDO contribution set with provenance preserved (authors, Group context, content hashes, signatures, acceptance event).

- **REQ-OVN-L-06: Commons Stewardship Grant.** Acceptance into a software-module covered NDO MUST require each author of the accepted set to sign a Commons Stewardship Grant that: places the contribution under irrevocable OVN software-module terms; grants an exclusive licence or enforcement-only assignment to the designated legal steward; bans proprietary relicensing by the steward; routes fees/remedies to the NDO or Custodian settlement destination for BRA; allows steward replacement by NDO governance. Encode as ValueFlows `Agreement` plus a new **stewardship-grant** PPR category (acknowledgment, not co-ownership, not custody PPR). Private copyright co-ownership among contributors MUST NOT be the standing mechanism.  
  **Falsifier:** canonical acceptance without grants, or a grant that assigns private ownership of a `Nondominium`-regime resource.

- **REQ-OVN-L-07: Legal steward.** The system MUST support designation of a legal steward (fiduciary Custodian organization and/or governance-named natural person) with three separable capacities: initiate enforcement; hold standing to act; receive funds (into NDO/Custodian wallet—not private royalties). Records MUST show who currently holds the role. Operational `EconomicResource.custodian` is NOT this role.

- **REQ-OVN-L-08: First-layer dependencies.** Processes or resources that use upstream covered resources MUST record first-layer dependency links so benefit hops and license inheritance have a graph. Prefer `NdoHardLink` and/or typed citation/use events that identify first-layer targets for BRA.

- **REQ-OVN-L-09: Dual-level benefit redistribution.** Tangible benefits received by an economic context (Group) MUST trigger: (a) immediate peer-governed allocation to first-layer dependency covered NDOs (or their settlement rails); (b) redistribution of the remainder under that Group’s rules. When a covered NDO receives a share, its NDO BRA MUST pay entitled contributors (person or Group agents), MAY retain an NDO fund, and MAY cascade further to first-layer dependency NDOs. Settlement MAY be automated (Unyt) or mandated to a Custodian for fiat.

- **REQ-OVN-L-10: P2P vs external use.** The network or portal MUST distinguish use inside a recognized P2P arrangement from external use. External use requires registration, an external-use agreement, and peer-governed monetary terms, except for the carve-outs below. External-use terms are **not** differentiated by public, private, or solidarity sector. Organizational use outside a recognized P2P relationship — including non-transactional internal deployment — remains external use and is fee-bearing, subject to any de minimis threshold (PARAM-07) and cure period (PARAM-08). Uses that do **not** by themselves require an external-use agreement or fee: research; education and teaching; personal non-commercial use by a natural person. Those carve-outs do not waive attribution, provenance, lineage, anti-enclosure, or the minimum fork kit (REQ-OVN-L-11). Assent evidence (terms version, identity, assent, timestamp) MUST be retainable for fee-bearing external use. License payments are **not** contributions (**REQ-OVN-PROTO-06**).  
  **Falsifier:** a fee exemption for organizational internal use outside P2P, or a sector gate that treats public or solidarity organizations as non-external by category.

- **REQ-OVN-L-11: Fork inheritance.** Forking a covered NDO MUST remain possible. Lineage preservation is an anti-enclosure requirement, not a restriction on the right to fork. An honest fork satisfies inherited-lineage obligations by retaining or regenerating the **minimum fork kit**: (1) the license file and license identity, including SPDX `LicenseRef-OVN-0.1` where machine-readable metadata is used; (2) the upstream canonical artifact identity, or a clear statement of the inherited identity; (3) an upstream link or equivalent lineage pointer; (4) a contribution and lineage record for inherited work, which MAY be generated by tooling. Records produced automatically by contribution accounting, and Private Participation Receipts or related evidence packages, satisfy REQ-OVN-L-03, REQ-OVN-L-11, and REQ-OVN-L-12 for **inherited** contributions when they are retained with the fork and remain inspectable. Manual reconstruction is not required where that tooling output is available. Discarding the kit is non-compliance; it does not escape the obligation. Default for prior stewardship grants: point-to-parent. New contributions accepted into the fork still require REQ-OVN-L-05 and REQ-OVN-L-06.  
  **Falsifier:** a fork path that requires a hand-maintained duplicate register when an upstream evidence export exists, or a fork that can drop inherited license identity, lineage, or stewardship restraints.

- **REQ-OVN-L-12: Evidence export.** The system MUST export a counsel-ready package: signed contributions, transfers, stewardship grants, steward designation, license/version ids (including SPDX short identifier where used), lineage, and settlement destinations. An upstream export MUST be sufficient input for the minimum fork kit (REQ-OVN-L-11). Enforceability in any jurisdiction remains a counsel matter (REQ-OVN-LEGAL-01).  
  **Enforcement weight.** Anti-dishonesty does not depend on making honest compliance costly. The levers are: evidence (content hashes, signed manifests, this export); the legal steward (REQ-OVN-L-07); and inherited external-use, settlement, and stewardship obligations that a fork MUST NOT bypass. When a fork appears to erase lineage, an affiliate SHOULD collect and preserve, where available: the alleged fork’s license file and claimed identity; missing or altered kit items; upstream canonical identity, version, hashes, and signed manifests; the upstream evidence export; the current legal-steward designation and settlement destination; evidence of bypassed inherited external-use obligations; and reproducible observations (dates, URLs, repository states). Affiliate collection is documentation and escalation support. It does not by itself authorize formal legal action. Curable failures SHOULD receive notice and the cure period (PARAM-08) before formal enforcement, except willful enclosure, falsification of lineage, or other bad-faith evasion. The collection checklist is specified in Common Framework §16 of `OVN-license-0.1.md`.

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

- **REQ-OVN-PROTO-04: Mandatory BRA template.** Every NDO MUST have a Layer-2 benefit-redistribution `Agreement` (Unyt Smart Agreement template when Unyt is active) whose formula includes:
  1. First-layer dependency outflows via the Layer 1 pool mechanism (`REQ-OVN-POOL-01`);
  2. The Nondominium protocol NDO as a recognized first-layer dependency by virtue of `REQ-OVN-PROTO-03`;
  3. For software-module covered NDOs, peer-governed first-layer dependency outflows per `REQ-OVN-L-09`.
  The pool rate and shape parameters are Tier B (network-governance) values — they MUST NOT be hard-coded constants that require a code deployment to change. The structural requirement that the protocol NDO remains in the dependency graph MUST NOT be removable.  
  **Falsifier:** an NDO Agreement that omits the Layer 1 pool mechanism, or that strips the protocol NDO from the dependency graph.

- **REQ-OVN-PROTO-05: BenefitReceipt trigger.** License-linked first-layer hops via the Layer 1 pool (`REQ-OVN-POOL-01`) SHALL fire on a typed **BenefitReceipt** (or equivalent settlement event) when currency enters an NDO or Group wallet—not on zero-fee use. Unyt automation or Custodian fiat mandate SHALL listen to this event.

- **REQ-OVN-PROTO-06: LicensePayment ≠ Contribution.** External license payments and protocol-NDO Layer 1 pool receipts are **not** contributions and MUST NOT create contribution or governance standing by themselves.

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
| B — Protocol NDO | Bootstrap NDO; Group anchor; HardLink-on-create; BRA template with Layer 1 pool + non-removable protocol NDO dependency |
| C — Asset store | Single canonical package / DigitalAsset; versioning reminder |
| D — Settlement | Unyt automation + Custodian fiat mandate; dual-level Group→NDO BRA |
| E — External use | Registration/attestation portal after Drive software draft freeze |
| F — Evidence / forks | Export package; fork grant inheritance |
| G — Capability funding | Protocol-NDO funding for CapabilitySlot tools |
| H — Hardware module | Await Drive draft; allocate `REQ-OVN-HW-*` |
| I — Layer 1 distribution | Pool allocation before redistribution; Tier B rate/shape parameters in governance layer; Unyt Smart Agreement template for pool formula; Nondominium NDO auto-included in every dep graph |
| J — Layer 2 commitment machinery | Intent entry type on Layer 0 hash; Commitment→EconomicEvent→Claim cycle for all contribution types; breach PPR logic; Layer 1/Layer 2 independence enforced |
| K — External placeholder NDOs | Placeholder `LifecycleStage: Ideation` + `is_placeholder` flag; enforced creator ≠ contributor; invitation token generation seam |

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
| Layer 1 pool / Layer 2 intents | This document §§12–13 |
| How the two layers interact | This document §14 |
| Experimental parameters | This document §15 |
| External placeholder NDOs | This document §16 |

---

## 12. Layer 1 — Automatic currency distribution (`REQ-OVN-POOL-*`)

When currency enters an NDO's wallet (from Group redistribution, external-use fees, cascade receipt, or any other source), before any contributor redistribution and before any NDO fund retention, an **upstream pool** is set aside and immediately distributed to first-layer dependency NDO wallets.

The pool size is X% of gross inflows. The pool is split among all first-layer dependency NDOs according to a **ranked shape function** chosen from the network's canonical menu. The Nondominium protocol NDO is always present in the dependency graph (via `REQ-OVN-PROTO-03`) and receives its share like any other dependency.

This is the structural backbone of economic reciprocity: automatic, non-negotiable, and independent of Layer 2 voluntary commitments.

### 12.1 Three-tier governance of the formula

| Tier | What it governs | Who can change it |
|------|-----------------|-------------------|
| A — Universal invariants | Pool exists; fires before redistribution; Nondominium NDO in every dependency graph | Nobody — protocol-level constraint |
| B — Network defaults | Pool rate X%; canonical shape menu; default shape | Network-level commons governance (slow, deliberate) |
| C — NDO-local context | Which shape this NDO uses; how it ranks its deps; bounded multiplier floor from upstream NDO | NDO governance |

### 12.2 Shape function menu (CDD starting point)

An NDO's governance ranks its first-layer dependencies 1 (most important) through N. The allocation follows a shape function applied to that ranking. All weights sum to 100% of the pool.

| Shape name | Parameter (`weight(n) ∝ 1/n^s`) | 5-dep example | Appropriate when |
|------------|--------------------------------|---------------|------------------|
| Cooperative | s = 0.5 | 26%, 22%, 20%, 18%, 15% | Tightly integrated system; no clear hierarchy |
| Natural (default) | s = 1.0 (Zipf) | 44%, 22%, 15%, 11%, 9% | Most NDOs; reflects real dependency structures |
| Keystone | s = 2.0 | 76%, 19%, 8%, 5%, 3% | One foundational dep; others peripheral |

Shape menu and s-values are Tier B experiments (see §15 PARAM-02, PARAM-03). Shapes can be added or adjusted by network governance without touching any NDO's Layer 0.

Ranking of dependencies is NDO A's governance decision (Tier C). If an upstream NDO B pushes back on its ranking, that is solved in the social space (and optionally reinforced via Layer 2 commitments) — there is no protocol-level ranking veto.

### 12.3 Requirements

- **REQ-OVN-POOL-01: Pool before redistribution.** An upstream pool MUST be allocated from gross wallet inflows before any contributor redistribution and before any NDO fund retention. The pool fires only when currency income exists; there is no debt accrual ledger for zero-income periods.  
  **Falsifier:** contributor redistribution or NDO fund retention that precedes the upstream pool allocation on a currency inflow event.

- **REQ-OVN-POOL-02: Pool rate is Tier B.** The pool rate X% MUST be a Tier B (network governance) parameter; it MUST NOT be a compile-time constant. Default hypothesis: see §15 PARAM-01.  
  **Falsifier:** changing the pool rate requires a code deployment.

- **REQ-OVN-POOL-03: Canonical shape menu.** The distribution formula MUST use a shape function from the canonical Tier B menu. The network MUST support at minimum three shapes: Cooperative (s=0.5), Natural/Zipf (s=1.0, default), Keystone (s=2.0). The shape menu is extensible by network governance.  
  **Falsifier:** an NDO whose distribution formula cannot select among the three canonical shapes, or a network that cannot add a shape without a code deployment.

- **REQ-OVN-POOL-04: Replaceable formula carrier.** The formula MUST be encoded in a replaceable Unyt Smart Agreement (or equivalent when Unyt is not yet active), not in zome integrity validation. Governance MUST be able to upgrade the formula without touching Layer 0 or the dependency HardLink.  
  **Falsifier:** a formula change that requires modifying `NondominiumIdentity` or `NdoHardLink` entry types.

- **REQ-OVN-POOL-05: Protocol NDO in every pool.** The Nondominium protocol NDO MUST be included in every NDO's upstream dependency pool by virtue of `REQ-OVN-PROTO-03`, ranked and weighted like any other dependency under NDO governance. Its specific ranking is a Tier C decision for each NDO.  
  **Falsifier:** an NDO create that succeeds without the protocol NDO in the dependency graph, or a pool distribution that excludes the protocol NDO when it is HardLinked.

- **REQ-OVN-POOL-06: Upstream weight floor (advisory).** Upstream NDOs SHOULD be able to declare a minimum weight floor (bounded, cannot exceed full pool share) as a Tier C override signal to downstream NDOs. Downstream NDOs are not obligated to honor the floor; breach is a social and Layer 2 matter, not a protocol block.  
  **Falsifier:** a protocol-level rejection of a Layer 1 pool distribution solely because an upstream weight floor was not met.

---

## 13. Layer 2 — Stigmergic commitment machinery (`REQ-OVN-INTENT-*`)

Layer 1 creates the minimum currency floor. Layer 2 is the relationship layer: upstream NDOs post `Intent` entries on their Layer 0 identity hash signaling needs. These are public DHT signals — visible to any actor in the ecosystem. Downstream NDOs (and any other actor) that care about a dependency can respond by committing to fulfill the need through the standard ValueFlows cycle. No bilateral negotiation is required; no central coordinator exists. The DHT environment carries the signals; actors respond or do not.

### 13.1 Contribution type equality

Currency (above the Layer 1 floor), development work, documentation, testing, integration support, mentoring, and any other contribution type are **equal** at this layer. All are expressed as `Intent` entries and all are fulfilled through the same `Commitment → EconomicEvent → Claim + PPR` machinery. This is where the OVN uniformity argument is satisfied — currency is one contribution type among many, not a separate privileged path.

### 13.2 Fulfillment cycle

```
Upstream NDO publishes Intent on its Layer 0 hash
  (need: type, quantity, optional deadline)
        ↓
Any actor browses open Intents from dep NDOs (or the broader ecosystem)
        ↓
Downstream NDO governance decides to respond → creates Commitment entry
  (names: what will be provided, by when, quantity/type)
        ↓
Fulfillment: EconomicEvent + Claim + bilateral PPR
        ↓
Positive PPR → reputation strengthens the economic relationship
Unfulfilled commitment past due → low-performance PPR → reputation impact + visible breach record
```

### 13.3 Requirements

- **REQ-OVN-INTENT-01: Intent publication.** Any NDO with governance authority MAY publish `Intent` entries on its Layer 0 `NondominiumIdentity` hash. `Intent` is a standard ValueFlows intent entry. Which contributors may publish Intents on behalf of the NDO is a Tier C governance option of that NDO (see §15 PARAM-05).  
  **Falsifier:** no queryable Intent entries attachable to an NDO Layer 0 hash.

- **REQ-OVN-INTENT-02: Intent payload.** `Intent` entries MUST carry: contribution type (currency / work / documentation / testing / other), quantity or description of need, optional deadline, and a reference to the publishing NDO's Layer 0 hash.  
  **Falsifier:** an Intent that lacks contribution type or NDO Layer 0 reference.

- **REQ-OVN-INTENT-03: Open fulfillment.** Any actor in the ecosystem (not only direct first-layer downstream NDOs) MAY fulfill an Intent by creating a `Commitment` entry referencing the Intent. Layer 2 is not restricted to the dependency graph.  
  **Falsifier:** a protocol rule that rejects a Commitment solely because the committing agent is not a first-layer HardLink dependent.

- **REQ-OVN-INTENT-04: ValueFlows fulfillment cycle.** Fulfillment MUST use the standard ValueFlows cycle (`Commitment → EconomicEvent → Claim`) plus a bilateral PPR in the `RuleCompliance` category or a new `CollaborativeCommitment` category. Currency fulfillment above the Layer 1 floor counts as Layer 2 activity; it does not substitute for Layer 1 flows.  
  **Falsifier:** a Layer 2 currency transfer that credits against or reduces the Layer 1 pool obligation.

- **REQ-OVN-INTENT-05: Commitment breach.** Unfulfilled commitments past due date MUST generate a low-performance-metric PPR creating a visible breach record on the DHT. Repeated breach accumulates reputation impact. Grace period before breach is an open experimental parameter (§15 PARAM-04).  
  **Falsifier:** an overdue Commitment with no corresponding low-performance or breach record after the grace window.

- **REQ-OVN-INTENT-06: Structural independence from Layer 1.** Layer 1 and Layer 2 MUST remain structurally independent. In-kind Layer 2 fulfillment MUST NOT substitute for or credit against the Layer 1 currency pool. The two layers address different obligations.  
  **Falsifier:** a settlement path that reduces Layer 1 pool outflow because a Layer 2 Commitment was fulfilled in-kind.

---

## 14. How the two layers interact

```
Group generates income
  → Upstream pool (X% of gross inflows) set aside before anything else (Layer 1)
      → Distributed to first-layer dep NDO wallets by ranked shape function
      → Nondominium protocol NDO is always among those deps
        (HardLink via REQ-OVN-PROTO-03; ranked/weighted like any other NDO)
  → Remainder under Group / NDO governance
      (Group BRA to contributors, NDO fund, further cascade, etc.)

Each dependency NDO receives its Layer 1 share
  → NDO BRA applies: contributors, NDO fund, further cascade to its own deps
  → NDO governance publishes/maintains Intent entries (needs) on its Layer 0 hash

NDO A's governance browses dep Intents
  → Decides whether to commit (voluntary, stigmergic)
  → Creates Commitment → fulfills → generates PPR (Layer 2)
```

**Economic logic complete:**

- Layer 1 sustains upstream NDOs as a baseline financial floor — automatic, structural, non-negotiable. The Nondominium protocol NDO participates as a universal first-layer dependency under the same rules; it has no privileged fixed trickle.
- Layer 2 builds the actual collaborative relationship — voluntary, expressive, all contribution types equal.
- An NDO A that only flows Layer 1 is a compliant free-rider (minimum threshold, no deeper relationship).
- An NDO A that also commits in Layer 2 is actively investing in its dependency's health.
- Upstream NDO B's contributors, receiving both currency flows and fulfillment of their needs, have strong economic incentive to maintain the relationship and respond when A needs help in return.
- This is the loyalty mechanism: **economic incentives aligned with collaborative behavior**.

Zero-income periods produce no Layer 1 fire and no accrued debt. Layer 2 Commitments remain independently enforceable via reputation regardless of Layer 1 activity.

---

## 15. Open experimental parameters

These parameters are **hypotheses, not settled facts**. The module structure — pool cap → shape function → Unyt Smart Agreement — is the durable investment (Complexity Driven Development principle). Parameter values are inputs that the network discovers through governance and experience.

Each entry below is formatted for **verbatim reproduction** as a Rust `// EXPERIMENTAL PARAMETER` comment block or a UI tooltip. Any code that instantiates a default value MUST include the annotation `// HYPOTHESIS — GOVERNED BY Tier B` (or Tier C as noted) to prevent silent stabilization in code review.

---

### PARAM-01: `upstream_pool_rate`

```
// EXPERIMENTAL PARAMETER — PARAM-01: upstream_pool_rate
// Description: Fraction of gross NDO wallet inflows allocated to the upstream
//   dependency pool before contributor redistribution (REQ-OVN-POOL-01/02).
// Rationale: Too low fails reciprocity purpose; too high crushes downstream NDOs.
//   Needs empirical observation across first cohort of active NDOs.
// Status: hypothesis
// Hypothesis range: 0.01–0.03 (1–3%) for first cohort
// Governance tier: B (network-level commons governance)
// Falsifier: cannot be changed without a code deployment
// HYPOTHESIS — GOVERNED BY Tier B
```

---

### PARAM-02: `distribution_shape_default`

```
// EXPERIMENTAL PARAMETER — PARAM-02: distribution_shape_default
// Description: Default shape function from the canonical Tier B menu applied
//   when an NDO has not selected a shape (REQ-OVN-POOL-03).
// Rationale: Zipf (s=1.0) is the well-grounded starting point for dependency
//   structures in open networks; the ecosystem may reveal that most NDOs
//   gravitate to Cooperative or Keystone.
// Status: hypothesis
// Hypothesis: Natural / Zipf (s = 1.0)
// Governance tier: B
// Falsifier: network cannot select a different default shape via governance
// HYPOTHESIS — GOVERNED BY Tier B
```

---

### PARAM-03: `shape_parameter_s_values`

```
// EXPERIMENTAL PARAMETER — PARAM-03: shape_parameter_s_values
// Description: The s exponents for the three canonical shapes in weight(n) ∝ 1/n^s
//   (REQ-OVN-POOL-03). Cooperative / Natural / Keystone.
// Rationale: Starting values produce distinct hierarchy profiles; network
//   governance may tune or extend the menu without touching Layer 0.
// Status: hypothesis
// Hypothesis: Cooperative s=0.5; Natural s=1.0; Keystone s=2.0
// Governance tier: B
// Falsifier: shapes cannot be extended or retuned via governance
// HYPOTHESIS — GOVERNED BY Tier B
```

---

### PARAM-04: `intent_commitment_grace_period`

```
// EXPERIMENTAL PARAMETER — PARAM-04: intent_commitment_grace_period
// Description: Days after Commitment.due_date before an unfulfilled Layer 2
//   Commitment triggers a breach / low-performance PPR (REQ-OVN-INTENT-05).
// Rationale: Zero grace may chill voluntary commitments; excessive grace
//   weakens accountability. Per-NDO override may be appropriate.
// Status: open — no value set
// Hypothesis range: unset; propose after first Layer 2 pilots
// Governance tier: C (per-NDO option; network may set a default)
// Falsifier: no grace period implemented when Layer 2 breach logic ships
// HYPOTHESIS — GOVERNED BY Tier C
```

---

### PARAM-05: `intent_governance_quorum`

```
// EXPERIMENTAL PARAMETER — PARAM-05: intent_governance_quorum
// Description: Who is authorized to publish Intent entries on behalf of an
//   upstream NDO (REQ-OVN-INTENT-01).
// Rationale: Full quorum reduces spam but slows need-signaling; any-contributor
//   is permissive and matches stigmergic openness. Gaming risk varies by NDO.
// Status: open
// Hypothesis / default: any active contributor of the NDO
// Governance tier: C (each NDO may restrict)
// Falsifier: Intent publication authority is hard-coded with no NDO override
// HYPOTHESIS — GOVERNED BY Tier C
```

---

### PARAM-06: `placeholder_unclaimed_flow_behavior`

```
// EXPERIMENTAL PARAMETER — PARAM-06: placeholder_unclaimed_flow_behavior
// Description: What happens to Layer 1 pool flows sent to an external
//   placeholder NDO that has no claimed contributors yet
//   (REQ-OVN-PLACEHOLDER-04).
// Rationale: Escrow preserves incentive for real maintainers to claim;
//   return-to-sender avoids stranded funds; protocol-fund routing sustains
//   the commons but may weaken the claim incentive.
// Status: open — decision deferred
// Options: escrow_on_layer0 | return_to_sender | route_to_protocol_ndo_fund
// Governance tier: B (network default); may allow Tier C override later
// Falsifier: behavior is hard-coded with no network governance path
// HYPOTHESIS — GOVERNED BY Tier B
```

---

### PARAM-07: `external_use_de_minimis`

```
// EXPERIMENTAL PARAMETER — PARAM-07: external_use_de_minimis
// Description: Amount or activity level below which otherwise fee-triggering
//   external use does not require payment (REQ-OVN-L-10).
// Rationale: Spare trivial experiments without sheltering sustained extraction
//   by organizations outside a recognized P2P relationship.
// Status: hypothesis
// Hypothesis: a low annual or per-period threshold; zero is allowed if
//   governance chooses no de minimis exemption
// Governance tier: B (network default fee schedule); artifact governance may
//   record a narrower schedule but MUST NOT exempt organizational internal use
//   outside P2P by category
// Falsifier: de minimis is a compile-time constant, or organizational internal
//   use outside P2P is fee-free regardless of threshold
// HYPOTHESIS — GOVERNED BY Tier B
```

---

### PARAM-08: `external_use_cure_period`

```
// EXPERIMENTAL PARAMETER — PARAM-08: external_use_cure_period
// Description: Time after effective notice during which a notified party may
//   cure a curable external-use, fee, registration, or inherited-lineage
//   failure before formal enforcement (REQ-OVN-L-10, REQ-OVN-L-12).
// Rationale: Makes good faith visible and lowers risk for small honest forks
//   without excusing refusal to cure.
// Status: hypothesis
// Hypothesis / default: 30 days from effective notice
// Excludes: willful enclosure, falsification of lineage, or other bad-faith evasion
// Governance tier: B (network default); MUST NOT be shortened to zero for
//   curable failures without a recorded governance decision
// Falsifier: formal enforcement of a curable failure with no notice window,
//   or a cure period that covers willful lineage falsification
// HYPOTHESIS — GOVERNED BY Tier B
```

---

## 16. External dependency placeholder NDOs (`REQ-OVN-PLACEHOLDER-*`)

Any agent in a Group may create a `NondominiumIdentity` for an **external** open-source project that the Group depends on. This **placeholder NDO** serves as an economic anchor: Layer 1 flows can begin accruing to it, and the real maintainers of the project can be invited to claim contributor status and receive those flows.

Growth strategy: Nondominium itself does this for Holochain, ValueFlows, and hREA — creating NDOs and inviting their maintainers, who gain economic incentive to join the ecosystem and maintain compatibility. Network agents operating in Groups can use any existing open-source technology as a dependency, instantiate a placeholder NDO (as creator/instantiator, not as contributor), and communicate with the project's initiators to join Nondominium and claim the NDO.

**Key design constraint:** The instantiator (the agent who creates the placeholder) is **not** a contributor to that project. The `NondominiumIdentity.initiator` field records their key; the contributor list is initially empty. This distinction is enforced by protocol, not social convention. NDO A (the citing/using NDO) has an economic incentive to reward the *real* developers — only they can deliver Layer 2 fulfillment and loyalty. Invitation acceptance mechanics (cryptographic challenge, proof of commit access, or equivalent) are deferred; the seam MUST be present at creation.

### 16.1 Requirements

- **REQ-OVN-PLACEHOLDER-01: Placeholder creation.** Any agent MAY create a `NondominiumIdentity` entry as a placeholder for an external project. The `LifecycleStage` MUST start at `Ideation`. A `is_placeholder: true` field (or equivalent metadata on Layer 0) MUST distinguish placeholder NDOs from in-network NDOs.  
  **Falsifier:** no way to mark an NDO as an external placeholder at creation, or a placeholder that starts at a stage other than `Ideation`.

- **REQ-OVN-PLACEHOLDER-02: Creator ≠ contributor.** The instantiator MUST NOT be listed as a contributor to the placeholder NDO. The contributor list MUST be empty at creation. The NDO governance zome MUST enforce this: the create action records `initiator` only; `Contribution` entries pointing at the placeholder require a separate acceptance by actual project developers once they join.  
  **Falsifier:** creating a placeholder automatically adds the instantiator as a contributor, or a Contribution can be logged against a placeholder without developer claim/acceptance.

- **REQ-OVN-PLACEHOLDER-03: Invitation seam.** The system MUST support generation of a verifiable invitation token that the instantiator can send to the real project developers. Invitation acceptance mechanics (cryptographic challenge, proof of commit access, or equivalent) are deferred — the seam for this mechanism MUST be present at placeholder NDO creation.  
  **Falsifier:** placeholder creation with no invitation-token or invitation-seam field/API.

- **REQ-OVN-PLACEHOLDER-04: Unclaimed flow configurability.** Unclaimed wallet flow behavior (what happens to Layer 1 flows accruing to a placeholder with no contributors) is an open experimental parameter (§15 PARAM-06); it MUST be configurable by network governance, not hard-coded.  
  **Falsifier:** unclaimed Layer 1 flows to a placeholder have a single hard-coded destination with no governance path to change it.

---

*Living document. Current license text is `posts/OVN-License/OVN-license-0.1.md` (`LicenseRef-OVN-0.1`). The Drive draft remains a historical and counsel source. When that text freezes, update license identity/version strings here and coordinate LICENSE.md replacement. When the hardware module drafts, expand §8. Experimental parameters in §15 are hypotheses — do not harden them as compile-time constants without network governance.*
