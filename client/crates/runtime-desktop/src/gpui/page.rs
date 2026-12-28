//! The Sunbird page shell: the content column, the hero card, the tab bar,
//! and the toolbar shared by the plugins and catalog tabs.

use std::{
   collections::HashSet,
   ffi::c_void,
};

use phoenix_runtime::{
   PluginInfo,
   update,
};

use super::{
   Action,
   BtnSize,
   BtnVariant,
   Builder,
   RawAnyElement,
   RawDiv,
   SELECT_FN_VTBL,
   Tab,
   UiState,
   W_FULL,
   catalog,
   chrome,
   general,
   gpui_px,
   legal,
   native_select,
   plugins,
   register_action,
   themes,
};
use crate::modal::PageField;

/// Draws the whole page into `sret`, centred in Discord's settings pane.
pub(super) fn render(
   b: &Builder,
   ui: &UiState,
   all: &[PluginInfo],
   sret: *mut RawAnyElement,
   window: *mut c_void,
   app: *mut c_void,
) {
   const ALIGN_CENTER: u8 = 4;
   let mut page = b.v_stack(0.0);
   b.style_div(&mut page, |s| {
      s.length(s.at.size[0], W_FULL);
      s.set(s.at.align_items, ALIGN_CENTER);
      s.pad_xy(20.0, 24.0);
      s.solid_background(b.theme.canvas);
   });
   let mut column = b.v_stack(20.0);
   b.style_div(&mut column, |s| {
      s.length(s.at.size[0], W_FULL);
      s.length(s.at.max_size[0], gpui_px(chrome::CONTENT_WIDTH));
   });

   column = b.push_div(column, header(b, ui.tab, all));
   if let Some(chips) = chips(b) {
      column = b.push_div(column, chips);
   }
   if !crate::settings::has_sidebar_pages() {
      column = b.push_div(column, tabs(b, ui));
      column = b.push_div(column, b.divider());
   }

   column = match ui.tab {
      Tab::Plugins => {
         let search = crate::modal::search_field(app, window, "Search for a plugin...");
         plugins::render_tab(b, column, all, ui, search)
      },
      Tab::Catalog => {
         let search = crate::modal::search_field(app, window, "Search for a plugin...");
         let installed: HashSet<String> = all.iter().map(|plugin| plugin.name.clone()).collect();
         catalog::render_tab(b, column, &installed, ui, search)
      },
      Tab::Themes => {
         let search = crate::modal::search_field(app, window, "Search for a theme...");
         themes::render_tab(b, column, ui, search)
      },
      Tab::General => legal::render_home(b, column, all),
      Tab::Changelog => legal::render_changes(b, column, all),
      Tab::Cloud => legal::render_cloud(b, column),
      Tab::Backup => legal::render_backup(b, column),
      Tab::Diagnostics => legal::render_diagnostics(b, column, all),
      Tab::ProfileSets
      | Tab::Hardened
      | Tab::Osint
      | Tab::Mutual
      | Tab::Presence
      | Tab::Trail => legal::hosted::render_tab(b, column, ui.tab, window, app),
      Tab::Updater => general::render_updater(b, column),
   };

   page = b.push_div(page, column);
   b.write_any(page, sret);
}

/// A compact brand header shared by every settings page.
fn header(b: &Builder, tab: Tab, all: &[PluginInfo]) -> RawDiv {
   let enabled = all.iter().filter(|plugin| plugin.state.is_on()).count();
   let mut header = b.card(12.0, 20.0, 12.0, 0.18);
   let mut top = b.h_row(14.0, false);
   if let Some(mut mark) = super::image_any(crate::icons::SNOWCORD_MARK, 52.0, 52.0, 10.0) {
      b.push_any(&mut top, &mut mark);
   }
   let mut names = b.v_stack(4.0);
   b.style_div(&mut names, |s| {
      s.length(s.at.min_size[0], gpui_px(0.0));
      s.length(s.at.size[0], W_FULL);
      s.float(s.at.flex_shrink, 1.0);
   });
   if let Some(brand) = b.text_line_weighted("SNOWCORD", b.theme.accent, 12.0, Some(600.0)) {
      names = b.push_div(names, brand);
   }
   let title = if tab == Tab::General { "Personalise your client" } else { tab.title() };
   let subtitle = match tab {
      Tab::General => "Your plugins, your themes, your Snowcord.",
      Tab::Plugins => "Find your favourites and make Discord work for you.",
      Tab::Themes => "A new look, with your own colours and finishing touches.",
      Tab::Updater => "Keep your plugins and client up to date.",
      Tab::Changelog => "What's new and what's changed in Snowcord.",
      Tab::Cloud => "Keep your settings in sync through a folder you choose.",
      Tab::Backup => "Save your setup or bring an existing one with you.",
      Tab::Diagnostics => "See what your client and plugins use on this computer.",
      Tab::ProfileSets => "Keep your profile styles together.",
      Tab::Hardened => "Choose what your client should trust.",
      Tab::Osint => "Public information tools and service lookups.",
      Tab::Mutual => "This plugin has been retired from current Snowcord builds.",
      Tab::Presence => "Try presence ideas in a local sandbox.",
      Tab::Trail => "Review your activity from this session.",
      Tab::Catalog => "Browse the Sunbird plugin catalog.",
   };
   match (
      b.text_line_weighted(title, b.theme.text, 24.0, Some(600.0)),
      b.text_line(subtitle, b.theme.muted, 13.0),
   ) {
      (Some(title), Some(subtitle)) => {
         names = b.push_div(names, title);
         names = b.push_div(names, subtitle);
      },
      _ => names = b.push_div(names, b.text_block(title, subtitle)),
   }
   header = b.push_div(header, b.push_div(top, names));
   if let Some(counts) = b.text_line(
      &format!("{enabled} of {} plugins enabled", all.len()), b.theme.accent, 12.0,
   ) {
      header = b.push_div(header, counts);
   }
   if tab == Tab::Catalog {
      let mut actions = b.h_row(8.0, false);
      for (id, label, action) in [
         ("sunbird-header-reload", "Reload All", Action::ReloadAll),
         ("sunbird-header-devtools", "DevTools", Action::OpenDevTools),
      ] {
         actions = b.push_button(actions, id, label, BtnVariant::Secondary, BtnSize::Medium, action);
      }
      header = b.push_div(header, actions);
   }
   header
}

/// Chips for what needs a look, if anything does.
fn chips(b: &Builder) -> Option<RawDiv> {
   // What is wrong or waiting. A healthy, current build shows no chips.
   let mut chips = b.h_row(8.0, false);
   let mut shown = false;
   let failed = crate::health::snapshot().feature_failures().len();
   if failed > 0 {
      let plural = if failed == 1 { "patch" } else { "patches" };
      let label = format!("{failed} {plural} off on this Discord build");
      if let Some(chip) = b.chip(&label, b.theme.danger, 0.16) {
         chips = b.push_div(chips, chip);
         shown = true;
      }
   }
   if crate::safe_mode::reason().is_some()
      && let Some(chip) = b.chip("Safe mode: plugins off", b.theme.danger, 0.16)
   {
      chips = b.push_div(chips, chip);
      shown = true;
   }
   if let Some(found) = update::found()
      && let Some(chip) = b.chip(
         if crate::update_is_staged(&found) {
            "Restart to apply"
         } else {
            "Update available"
         },
         b.theme.positive,
         0.16,
      )
   {
      chips = b.push_div(chips, chip);
      shown = true;
   }
   shown.then_some(chips)
}

/// The search box over the whole width, then the pickers side by side. Returns what the box holds.
pub(super) fn filters(
   b: &Builder,
   mut root: RawDiv,
   search: Option<PageField>,
   pickers: &[(&str, Dropdown)],
) -> (RawDiv, String) {
   let mut query = String::new();
   if let Some(mut field) = search {
      let mut wrap = b.raw_div();
      b.style_div(&mut wrap, |s| s.length(s.at.size[0], W_FULL));
      if b.push_any(&mut wrap, &mut field.element) {
         root = b.push_div(root, wrap);
         query = field.text;
      }
   }
   let mut row = b.h_row(12.0, false);
   let mut menus = Vec::new();
   for (id, dropdown) in pickers {
      let names: Vec<&str> = dropdown.options.iter().map(|&(label, ..)| label).collect();
      let chosen = dropdown.options.iter().position(|&(_, chosen, _)| chosen);
      let choose = register_action(Action::Choose(
         dropdown.options.iter().map(|(.., action)| action.clone()).collect(),
      ));
      let mut half = b.raw_div();
      b.style_div(&mut half, |s| {
         s.length(s.at.size[0], super::fraction(0.5));
         s.length(s.at.min_size[0], gpui_px(0.0));
      });
      if let Some(mut select) = native_select(id, &names, chosen, &raw const SELECT_FN_VTBL, choose)
         && b.push_any(&mut half, &mut select)
      {
         row = b.push_div(row, half);
         continue;
      }
      let labels: Vec<(&str, bool)> =
         dropdown.options.iter().map(|&(label, chosen, _)| (label, chosen)).collect();
      let (picker, menu) = b.dropdown(dropdown.label, dropdown.open, &labels, false, |div, at| {
         b.clickable(
            div,
            at.map_or_else(|| dropdown.toggle.clone(), |at| dropdown.options[at].2.clone()),
         )
      });
      row = b.push_div(row, picker);
      menus.extend(menu);
   }
   root = b.push_div(root, row);
   for menu in menus {
      root = b.push_div(root, menu);
   }
   (root, query)
}

/// The tab rows shown when the native sidebar cannot host Sunbird's pages.
fn tabs(b: &Builder, ui: &UiState) -> RawDiv {
   let mut bar = b.v_stack(8.0);
   for some in Tab::ALL.chunks(6) {
      let mut row = b.h_row(8.0, false);
      for &tab in some {
         let variant = if ui.tab == tab {
            BtnVariant::Primary
         } else {
            BtnVariant::Secondary
         };
         row = b.push_button(
            row,
            tab.id(),
            tab.title(),
            variant,
            BtnSize::Small,
            Action::SetTab(tab),
         );
      }
      bar = b.push_div(bar, row);
   }
   bar
}

/// A dropdown above the grid: its label, whether its menu shows, and each
/// option with whether it is the chosen one.
pub(super) struct Dropdown {
   pub(super) label:   &'static str,
   pub(super) open:    bool,
   pub(super) toggle:  Action,
   pub(super) options: Vec<(&'static str, bool, Action)>,
}

/// The toolbar: search, then the filter picker with `actions` beside it.
/// Returns what the search box holds.
pub(super) fn toolbar(
   b: &Builder,
   root: RawDiv,
   search: Option<PageField>,
   dropdown: &Dropdown,
   actions: RawDiv,
) -> (RawDiv, String) {
   let mut bar = b.card(10.0, 12.0, 10.0, 0.22);
   let mut query = String::new();
   if let Some(mut field) = search {
      let mut wrap = b.raw_div();
      b.style_div(&mut wrap, |s| s.length(s.at.size[0], W_FULL));
      if b.push_any(&mut wrap, &mut field.element) {
         bar = b.push_div(bar, wrap);
         query = field.text;
      }
   }

   let mut row = b.h_row(10.0, true);
   // Discord's own select, where this build has one.
   let mut native = false;
   let names: Vec<&str> = dropdown.options.iter().map(|&(label, ..)| label).collect();
   let chosen = dropdown.options.iter().position(|&(_, chosen, _)| chosen);
   let choose = register_action(Action::Choose(
      dropdown
         .options
         .iter()
         .map(|(.., action)| action.clone())
         .collect(),
   ));
   let id = match dropdown.toggle {
      Action::ToggleCatalogFilterMenu => "sunbird-catalog-filter",
      _ => "sunbird-plugin-filter",
   };
   if b.sym.div_push_any.is_some()
      && let Some(mut select) = native_select(id, &names, chosen, &raw const SELECT_FN_VTBL, choose)
   {
      let mut wrap = b.raw_div();
      b.style_div(&mut wrap, |s| s.length(s.at.size[0], gpui_px(190.0)));
      if b.push_any(&mut wrap, &mut select) {
         row = b.push_div(row, wrap);
         native = true;
      }
   }
   let menu = if native {
      None
   } else {
      let labels: Vec<(&str, bool)> = dropdown
         .options
         .iter()
         .map(|&(label, chosen, _)| (label, chosen))
         .collect();
      let (mut picker, picker_menu) =
         b.dropdown(dropdown.label, dropdown.open, &labels, false, |div, at| {
            let action = at.map_or_else(
               || dropdown.toggle.clone(),
               |at| dropdown.options[at].2.clone(),
            );
            b.clickable(div, action)
         });
      b.style_div(&mut picker, |s| s.length(s.at.size[0], gpui_px(190.0)));
      row = b.push_div(row, picker);
      picker_menu
   };
   row = b.push_div(row, actions);
   bar = b.push_div(bar, row);

   if let Some(mut menu) = menu {
      b.style_div(&mut menu, |s| s.length(s.at.size[0], gpui_px(190.0)));
      bar = b.push_div(bar, menu);
   }
   (b.push_div(root, bar), query)
}
