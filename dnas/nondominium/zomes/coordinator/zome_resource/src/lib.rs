use hdk::prelude::*;
pub use nondominium_shared::errors::ResourceError;

pub mod economic_resource;
pub mod governance_rule;
pub mod license;
pub mod ndo_identity;
pub mod ndo_membership;
pub mod resource_specification;

pub use economic_resource::*;
pub use governance_rule::*;
pub use license::*;
pub use ndo_identity::*;
pub use ndo_membership::*;
pub use resource_specification::*;

#[allow(clippy::large_enum_variant)]
#[derive(Serialize, Deserialize, Debug)]
#[serde(tag = "type")]
pub enum Signal {
  LinkCreated {
    action: SignedActionHashed,
    link_type: zome_resource_integrity::LinkTypes,
  },
  LinkDeleted {
    action: SignedActionHashed,
    link_type: zome_resource_integrity::LinkTypes,
  },
  EntryCreated {
    action: SignedActionHashed,
    app_entry: zome_resource_integrity::EntryTypes,
  },
  EntryUpdated {
    action: SignedActionHashed,
    app_entry: zome_resource_integrity::EntryTypes,
    original_app_entry: zome_resource_integrity::EntryTypes,
  },
  EntryDeleted {
    action: SignedActionHashed,
    original_app_entry: zome_resource_integrity::EntryTypes,
  },
}

#[hdk_extern]
pub fn init(_: ()) -> ExternResult<InitCallbackResult> {
  Ok(InitCallbackResult::Pass)
}

#[hdk_extern(infallible)]
pub fn post_commit(committed_actions: Vec<SignedActionHashed>) {
  for action in committed_actions {
    if let Err(err) = signal_action(action) {
      error!("Error signaling new action: {:?}", err);
    }
  }
}

fn signal_action(action: SignedActionHashed) -> ExternResult<()> {
  use zome_resource_integrity::*;

  match action.hashed.content.data.clone() {
    ActionData::CreateLink(create_link) => {
      if let Ok(Some(link_type)) =
        LinkTypes::from_type(create_link.zome_index, create_link.link_type)
      {
        emit_signal(Signal::LinkCreated { action, link_type })?;
      }
      Ok(())
    }
    ActionData::DeleteLink(delete_link) => {
      let record = get(delete_link.link_add_address.clone(), GetOptions::default())?.ok_or(
        ResourceError::LinkOperationFailed("Failed to fetch CreateLink action".to_string()),
      )?;
      match &record.action().data {
        ActionData::CreateLink(create_link) => {
          if let Ok(Some(link_type)) =
            LinkTypes::from_type(create_link.zome_index, create_link.link_type)
          {
            emit_signal(Signal::LinkDeleted { action, link_type })?;
          }
          Ok(())
        }
        _ => Err(ResourceError::LinkOperationFailed("Create Link should exist".to_string()).into()),
      }
    }
    ActionData::Create(_create) => {
      if let Ok(Some(app_entry)) = get_entry_for_action(&action.hashed.hash) {
        emit_signal(Signal::EntryCreated { action, app_entry })?;
      }
      Ok(())
    }
    ActionData::Update(update) => {
      if let Ok(Some(app_entry)) = get_entry_for_action(&action.hashed.hash) {
        if let Ok(Some(original_app_entry)) = get_entry_for_action(&update.original_action_address)
        {
          emit_signal(Signal::EntryUpdated {
            action,
            app_entry,
            original_app_entry,
          })?;
        }
      }
      Ok(())
    }
    ActionData::Delete(delete) => {
      if let Ok(Some(original_app_entry)) = get_entry_for_action(&delete.deletes_address) {
        emit_signal(Signal::EntryDeleted {
          action,
          original_app_entry,
        })?;
      }
      Ok(())
    }
    _ => Ok(()),
  }
}

fn get_entry_for_action(
  action_hash: &ActionHash,
) -> ExternResult<Option<zome_resource_integrity::EntryTypes>> {
  use zome_resource_integrity::*;

  let record = match get_details(action_hash.clone(), GetOptions::default())? {
    Some(Details::Record(record_details)) => record_details.record,
    _ => {
      return Ok(None);
    }
  };
  let entry = match record.entry().as_option() {
    Some(entry) => entry,
    None => {
      return Ok(None);
    }
  };
  let (zome_index, entry_index) = match record.action().entry_type() {
    Some(EntryType::App(AppEntryDef {
      zome_index,
      entry_index,
      ..
    })) => (zome_index, entry_index),
    _ => {
      return Ok(None);
    }
  };
  EntryTypes::deserialize_from_type(*zome_index, *entry_index, entry)
}
