import type { ActionHash, DnaHash, AgentPubKey, Timestamp } from '@holochain/client';

export interface LobbyAgentProfile {
  handle: string;
  avatar_url?: string;
  bio?: string;
  lobby_pubkey: AgentPubKey;
  created_at: Timestamp;
}

export interface LobbyAgentProfileInput {
  handle: string;
  avatar_url?: string;
  bio?: string;
}

/// Registry entry for a group cloned cell in the Lobby DHT.
/// Follows the Lobby → Groups → NDOs hierarchy: Lobby hosts groups; groups host NDOs.
export interface GroupAnnouncement {
  group_name: string;
  group_dna_hash: DnaHash;
  network_seed: string;
  description?: string;
  registered_by: AgentPubKey;
}

export interface AnnounceGroupInput {
  group_name: string;
  group_dna_hash: DnaHash;
  network_seed: string;
  description?: string;
}

export interface GroupDescriptorStub {
  id: string;
  name: string;
  description?: string;
  is_solo?: boolean;
}

/** Payload encoded in group invite links (base64 JSON in `?group=` query param). */
export interface GroupInvitePayload {
  network_seed: string;
  /** Base64-encoded DnaHash of the cloned group cell. */
  group_dna_hash: string;
  group_name: string;
  description?: string;
  /**
   * Base64 ActionHash of the group's GroupProfile entry. Lets a joining agent
   * call `join_group` immediately (without waiting for the profile to gossip
   * into the freshly-cloned cell), so membership is committed at join time.
   * Optional for backward compatibility with invites predating this field.
   */
  group_hash?: string;
}

export interface NdoHardLink {
  from_ndo_identity_hash: ActionHash;
  to_ndo_dna_hash: DnaHash;
  to_ndo_identity_hash: ActionHash;
  link_type: NdoLinkType;
  // REQUIRED for lineage/composition links (Component/DerivedFrom/Supersedes);
  // null for dependency links (ProtocolDependency/FirstLayerDependency) created
  // at NDO-create time (REQ-OVN-L-08, REQ-OVN-PROTO-03).
  fulfillment_hash: ActionHash | null;
  created_by: AgentPubKey;
  created_at: Timestamp;
}

export type NdoLinkType =
  | 'Component'
  | 'DerivedFrom'
  | 'Supersedes'
  | 'ProtocolDependency'
  | 'FirstLayerDependency';

export interface CreateNdoHardLinkInput {
  from_ndo_identity_hash: ActionHash;
  to_ndo_dna_hash: DnaHash;
  to_ndo_identity_hash: ActionHash;
  link_type: NdoLinkType;
  fulfillment_hash?: ActionHash | null;
}
