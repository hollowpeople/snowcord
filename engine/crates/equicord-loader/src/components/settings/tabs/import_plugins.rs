// The Import button on the Plugins page and the dialog it opens.

use std::path::Path;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use super::backup_restore::{pick_json_path, read_json};
use super::plugins::{MUTED, ONE_BY_ONE, RESTART, SPACE_BETWEEN, START, SURFACE, TEXT, row};
use crate::api::client_import::{self, Plan};
use crate::components::gpui::{Div, Gpui, MODAL_SIZE_MD, Places, open_custom_view_modal, redraw_view};
use crate::patches::relaunch;
use crate::plugins;

const PRIMARY: u8 = 0;
const SECONDARY: u8 = 1;
const TITLE: &str = "Import Plugins";
const MOST_CLIENTS: usize = 32;
// Some clients have hundreds of plugins of their own.
const MOST_NAMES: usize = 60;

struct Found {
    client: client_import::Client,
    turn_on: usize,
    already: usize,
}

struct Shown {
    // None while looking.
    found: Option<Vec<Found>>,
    result: Vec<String>,
}

static SHOWN: Mutex<Shown> = Mutex::new(Shown {
    found: None,
    result: Vec::new(),
});
static BUSY: AtomicBool = AtomicBool::new(false);
static PLACES: Places<MOST_CLIENTS> = Places::new();

fn change(change: impl FnOnce(&mut Shown)) {
    change(&mut SHOWN.lock().unwrap_or_else(|err| err.into_inner()));
    let _ = redraw_view();
}

fn plan(path: &Path) -> Result<Plan, String> {
    client_import::plan(&read_json(path)?, &plugins::all(), &ONE_BY_ONE)
        .ok_or_else(|| "That file has no list of plugins.".to_owned())
}

fn look() -> Vec<Found> {
    client_import::clients(&client_import::roots(), &crate::home())
        .into_iter()
        .filter_map(|client| {
            let plan = plan(&client.path).ok()?;
            Some(Found {
                client,
                turn_on: plan.turn_on.len(),
                already: plan.already,
            })
        })
        .take(MOST_CLIENTS)
        .collect()
}

fn counted(count: usize) -> String {
    match count {
        1 => "1 plugin".to_owned(),
        _ => format!("{count} plugins"),
    }
}

fn told(plan: &Plan, from: &str) -> Vec<String> {
    let mut lines = vec![match plan.turn_on.len() {
        0 => format!("There was nothing new to turn on from {from}."),
        count => format!("Turned on {} from {from}.", counted(count)),
    }];
    match plan.already {
        0 => {}
        1 => lines.push("1 was on already and kept its settings.".to_owned()),
        count => lines.push(format!("{count} were on already and kept their settings.")),
    }
    if !plan.left_off.is_empty() {
        lines.push(format!("Left off, turn on yourself if you want: {}", plan.left_off.join(", ")));
    }
    if !plan.missing.is_empty() {
        let named = plan.missing.len().min(MOST_NAMES);
        let mut line = format!("Not available in Snowcord: {}", plan.missing[..named].join(", "));
        if plan.missing.len() > named {
            line += &format!(" and {} more", plan.missing.len() - named);
        }
        lines.push(line);
    }
    lines
}

fn import(path: &Path, from: &str) {
    let result = plan(path).and_then(|plan| {
        if !plan.turn_on.is_empty() {
            plan.apply().map_err(|err| err.to_string())?;
            // Some plugins take over their older settings only when they load.
            RESTART.store(true, Ordering::Relaxed);
        }
        crate::log(&format!("settings: imported {} from {from}", counted(plan.turn_on.len())));
        Ok(told(&plan, from))
    });
    let result = result.unwrap_or_else(|err| vec![format!("Could not import: {err}")]);
    let found = look();
    change(|shown| {
        shown.result = result;
        shown.found = Some(found);
    });
}

// Files are read and dialogs are shown off the GPUI thread, one at a time.
fn work(work: impl FnOnce() + Send + 'static) {
    if BUSY.swap(true, Ordering::AcqRel) {
        return;
    }
    std::thread::spawn(move || {
        work();
        BUSY.store(false, Ordering::Release);
    });
}

fn import_client(place: &'static str) {
    let shown = SHOWN.lock().unwrap_or_else(|err| err.into_inner());
    let index = place.rsplit('-').next().and_then(|index| index.parse::<usize>().ok());
    let picked = index
        .and_then(|index| shown.found.as_ref()?.get(index))
        .map(|found| (found.client.path.clone(), found.client.name.clone()));
    drop(shown);
    if let Some((path, name)) = picked {
        work(move || import(&path, &name));
    }
}

fn import_file(_: &'static str) {
    work(|| {
        if let Some(path) = pick_json_path(None) {
            import(&path, "that file");
        }
    });
}

fn open() {
    if !open_custom_view_modal(TITLE, MODAL_SIZE_MD, modal) {
        // Without the dialog, a file can still be picked.
        return import_file("");
    }
    if !BUSY.load(Ordering::Acquire) {
        change(|shown| *shown = Shown { found: None, result: Vec::new() });
    }
    work(|| {
        let found = look();
        change(|shown| shown.found = Some(found));
    });
}

// Text that wraps, with a button to its right.
fn line(g: &Gpui, title: &str, text: &str, button: impl FnOnce(Div) -> Div) -> Div {
    let words = g.style(g.stack(2.0), |style| {
        style.flex_grow(1.0);
        style.flex_shrink(1.0);
        style.px::<1>(style.layout.min_size, 0.0);
    });
    let words = g.child(g.child(words, g.text(title, 16.0, 600.0, TEXT)), g.text(text, 14.0, 0.0, MUTED));
    let side = g.style(row(g, 0.0, START), |style| style.flex_shrink(0.0));
    let content = g.child(g.child(row(g, 12.0, SPACE_BETWEEN), words), button(side));
    g.child(g.card(0.0, 14.0, SURFACE, true), content)
}

fn modal(g: &Gpui, _: &str) -> Div {
    let shown = SHOWN.lock().unwrap_or_else(|err| err.into_inner());
    let mut body = g.child(
        g.stack(12.0),
        g.text(
            "Turns on the plugins you had on in another client, with their settings. Nothing here is turned off, and plugins that are on already stay as they are.",
            14.0,
            0.0,
            MUTED,
        ),
    );
    if !shown.result.is_empty() {
        let mut card = g.card(6.0, 14.0, SURFACE, true);
        for (index, text) in shown.result.iter().enumerate() {
            card = g.child(card, match index {
                0 => g.text(text, 16.0, 600.0, TEXT),
                _ => g.text(text, 14.0, 0.0, MUTED),
            });
        }
        if RESTART.load(Ordering::Relaxed) {
            card = g.child(card, g.button(row(g, 0.0, START), "Restart Discord", PRIMARY, relaunch::request));
        }
        body = g.child(body, card);
    }
    match shown.found.as_deref() {
        None => body = g.child(body, g.text("Looking for other clients...", 14.0, 0.0, MUTED)),
        Some([]) => body = g.child(body, g.text("No other client was found on this computer.", 14.0, 0.0, MUTED)),
        Some(found) => {
            for (index, found) in found.iter().enumerate() {
                let text = match (found.turn_on, found.already) {
                    (0, 0) => "No plugins on that Snowcord has".to_owned(),
                    (0, _) => "Everything Snowcord has is on already".to_owned(),
                    (count, _) => format!("{} to turn on", counted(count)),
                };
                let place = PLACES.get(index, || format!("import-client-{index}"));
                body = g.child(body, line(g, &found.client.name, &text, |side| match place {
                    Some(place) if found.turn_on > 0 => g.button_for(side, place, "Import", PRIMARY, import_client),
                    _ => side,
                }));
            }
        }
    }
    let file = line(
        g,
        "From a file",
        "A settings backup from Vencord, Equicord, Illegalcord or a client built on them, or BetterDiscord's plugins.json",
        |side| g.button_for(side, "import-file", "Choose File", SECONDARY, import_file),
    );
    g.child(body, file)
}

pub(super) fn card(g: &Gpui) -> Div {
    line(
        g,
        "Coming from another client?",
        "Turn on the plugins you had in Equicord, Illegalcord, Vencord, Nightcord, BetterDiscord and others",
        |side| g.button(side, TITLE, PRIMARY, open),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_result_says_what_did_and_did_not_come_over() {
        static ON: plugins::Plugin = plugins::Plugin::DEFAULT;
        let mut plan = Plan::default();
        assert_eq!(told(&plan, "Vencord"), ["There was nothing new to turn on from Vencord."]);
        plan.turn_on = vec![&ON, &ON];
        plan.already = 1;
        plan.left_off = vec!["DiscordLock"];
        plan.missing = vec!["A".to_owned(), "B".to_owned()];
        assert_eq!(
            told(&plan, "Vencord"),
            [
                "Turned on 2 plugins from Vencord.",
                "1 was on already and kept its settings.",
                "Left off, turn on yourself if you want: DiscordLock",
                "Not available in Snowcord: A, B",
            ]
        );
        plan.missing = vec!["A".to_owned(); MOST_NAMES + 2];
        assert!(told(&plan, "Vencord")[3].ends_with("A, A and 2 more"));
    }
}
