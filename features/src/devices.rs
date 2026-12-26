//! BetterSessions' read-only device list and account-scoped local names.

use crate::{net, pages::{self, Act, Item}, state::{self, id, list, me, short, with, word}, sunbird::plugin::json::Value};

#[derive(Clone)]
pub struct Device {
    pub key: String,
    pub title: String,
    pub detail: String,
}

fn names() -> Value {
    state::kept(&format!("device-names-{}", me())).unwrap_or_else(|| Value::parse("{}").expect("valid JSON"))
}

pub async fn show() -> Result<(), String> {
    let user = me();
    if user == 0 { return Err("Sign in before opening devices".into()) }
    let response = net::read("/auth/sessions").await?;
    if me() != user { return Err("The account changed. Open /sessions again".into()) }
    let data = response.get("user_sessions").ok_or("Discord did not return a device list")?;
    let devices = data.items().iter().filter_map(|session| {
        let key = word(session, "id_hash")?;
        let info = session.get("client_info");
        let field = |key| info.as_ref().and_then(|info| word(info, key)).unwrap_or_else(|| "Unknown".into());
        let title = format!("{} · {}", field("os"), field("platform"));
        let time = word(session, "approx_last_used_time").unwrap_or_else(|| "Unknown".into());
        Some(Device { key, title, detail: format!("{} · Reported last active: {time}", field("location")) })
    }).collect::<Vec<_>>();
    with(|state| { state.device_user = user; state.devices = devices; });
    draw()
}

fn draw() -> Result<(), String> {
    if with(|state| state.device_user) != me() { return Err("The account changed. Open /sessions again".into()) }
    let names = names();
    let mut items = vec![Item::Line("Names are saved only on this computer. Use Sunbird's session-notifier for new-session alerts. Discord's own Devices page stays unchanged.".into())];
    for device in with(|state| state.devices.clone()) {
        let title = word(&names, &device.key).map(|name| format!("{name}*")).unwrap_or(device.title);
        items.push(Item::Row(title, vec![("Rename", Act::DeviceName(device.key))]));
        items.push(Item::Line(device.detail));
    }
    if items.len() == 1 { items.push(Item::Line("No devices returned".into())); }
    pages::open("Your Devices", items);
    Ok(())
}

pub async fn rename(key: String, typed: Option<String>) -> Result<(), String> {
    if with(|state| state.device_user) != me() { return Err("The account changed. Open /sessions again".into()) }
    let device = with(|state| state.devices.iter().find(|device| device.key == key).cloned()).ok_or("Open /sessions again")?;
    let names = names();
    match typed {
        Some(name) => {
            let name = short(name.trim(), 100);
            // An empty name restores the original device label.
            names.set(&key, &state::quoted(&name));
            state::keep(&format!("device-names-{}", me()), &names.to_text());
            draw()?;
        }
        None => pages::open("Rename Device", vec![
            Item::Line(device.title),
            Item::Type { initial: word(&names, &key).unwrap_or_default(), hint: "New device name (leave empty to reset)", act: Act::DeviceName(key) },
        ]),
    }
    Ok(())
}
