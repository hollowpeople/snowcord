//! `ui.add-completions`: plugins' rows in the message box's `:` autocomplete.

use wasmtime::component::Resource;

use crate::{
   Completion,
   WasmCompletions,
   wasm::{
      Guest,
      bindings::sunbird::plugin::ui,
      imports::{
         next_id,
         refusal,
      },
   },
};

/// A plugin's autocomplete rows, which it takes down when dropped.
pub struct Completions(u64);

impl Drop for Completions {
   fn drop(&mut self) {
      if let Some(platform) = crate::platform() {
         platform.completions_removed(self.0);
      }
   }
}

impl ui::HostCompletions for Guest {
   fn drop(&mut self, completions: Resource<Completions>) -> wasmtime::Result<()> {
      self.table.delete(completions)?;
      Ok(())
   }
}

impl Guest {
   pub(crate) fn add_completions(
      &mut self,
      rows: Vec<ui::Completion>,
   ) -> Result<Resource<Completions>, ui::UiError> {
      let platform = crate::platform().ok_or(ui::UiError::NotOnThisPlatform)?;
      if rows.is_empty()
         || rows.len() > 1024
         || rows
            .iter()
            .any(|row| row.name.is_empty() || row.name.len() > 256 || row.insert.len() > 2048)
      {
         return Err(ui::UiError::Refused);
      }
      let id = next_id();
      let completions = WasmCompletions {
         filter: None,
         id,
         plugin: self.plugin.name.clone(),
         rows: rows
            .into_iter()
            .map(|row| {
               Completion {
                  name:   row.name,
                  insert: row.insert,
               }
            })
            .collect(),
      };
      platform.completions_added(completions).map_err(refusal)?;
      self
         .table
         .push(Completions(id))
         .map_err(|_| ui::UiError::Failed)
   }
   pub(crate) fn filter_emoji_completions(&mut self, channel: Option<u64>, mut custom_ids: Vec<u64>) -> Result<Resource<Completions>, ui::UiError> {
      if custom_ids.len() > 10000 || custom_ids.contains(&0) { return Err(ui::UiError::Refused); }
      custom_ids.sort_unstable();
      custom_ids.dedup();
      let platform = crate::platform().ok_or(ui::UiError::NotOnThisPlatform)?;
      let id = next_id();
      platform.completions_added(WasmCompletions { id, plugin: self.plugin.name.clone(), rows: Vec::new(), filter: Some((channel, custom_ids)) }).map_err(refusal)?;
      self.table.push(Completions(id)).map_err(|_| ui::UiError::Failed)
   }

}
