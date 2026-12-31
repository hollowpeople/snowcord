//! What plugins cost, on the real plugin thread with made-up data. Measures only, so it is ignored in a normal run:
//! `scripts/engine.sh test --ignored --exact bridge::perf::costs --nocapture`, with
//! `PERF_ONLY` for names with a comma between, `PERF_PART` as `part/parts`, `PERF_TOGETHER=1` for all of them in one start.
use std::collections::BTreeMap;
use std::ffi::c_void;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use super::*;
use crate::api::settings_model::tests::{Home, swap_store};

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetCurrentThread() -> *mut c_void;
    fn GetCurrentThreadId() -> u32;
    fn OpenThread(access: u32, inherit: i32, id: u32) -> *mut c_void;
    fn CloseHandle(handle: *mut c_void) -> i32;
    fn QueryThreadCycleTime(thread: *mut c_void, cycles: *mut u64) -> i32;
}

fn cycles(thread: *mut c_void) -> u64 {
    let mut cycles = 0;
    // SAFETY: the handle is open and the output is one u64.
    unsafe { QueryThreadCycleTime(thread, &mut cycles) };
    cycles
}

fn cycles_per_ms() -> f64 {
    // SAFETY: the pseudo handle of this thread is always valid.
    let me = unsafe { GetCurrentThread() };
    let (began, before) = (Instant::now(), cycles(me));
    while began.elapsed() < Duration::from_millis(200) {
        std::hint::spin_loop();
    }
    (cycles(me) - before) as f64 / (began.elapsed().as_secs_f64() * 1000.0)
}

fn ready() -> Value {
    let id = |base: u64, n: u64| (base + n * 4_194_304).to_string();
    let guilds: Vec<Value> = (0..60)
        .map(|g| {
            let guild = id(700_000_000_000_000_000, g);
            let channels: Vec<Value> = (0..40)
                .map(|c| json!({ "id": id(710_000_000_000_000_000, g * 1000 + c), "guild_id": guild, "name": format!("general-chat-{c}"), "topic": "Talk about anything here", "type": if c % 9 == 0 { 2 } else { 0 }, "position": c, "permission_overwrites": [], "last_message_id": id(720_000_000_000_000_000, c) }))
                .collect();
            let roles: Vec<Value> = (0..30)
                .map(|r| json!({ "id": id(730_000_000_000_000_000, g * 1000 + r), "name": format!("role {r}"), "color": r * 1000, "position": r, "permissions": "104189505", "hoist": r % 5 == 0, "mentionable": false, "managed": false }))
                .collect();
            json!({ "id": guild, "properties": { "id": guild, "name": format!("Server {g}"), "owner_id": id(740_000_000_000_000_000, g), "icon": "a1b2c3d4e5f6a1b2c3d4e5f6a1b2c3d4" }, "channels": channels, "roles": roles, "emojis": [], "threads": [], "member_count": 900, "joined_at": "2024-01-01T00:00:00Z" })
        })
        .collect();
    let users: Vec<Value> = (0..400)
        .map(|n| json!({ "id": id(740_000_000_000_000_000, n), "username": format!("person{n}"), "global_name": format!("Person {n}"), "avatar": "a1b2c3d4e5f6a1b2c3d4e5f6a1b2c3d4", "discriminator": "0", "public_flags": 0 }))
        .collect();
    let friends: Vec<Value> = (0..100).map(|n| json!({ "id": id(740_000_000_000_000_000, n), "type": 1, "nickname": null, "since": "2024-01-01T00:00:00Z" })).collect();
    json!({ "v": 9, "user": { "id": "100000000000000000", "username": "me", "global_name": "Me", "premium_type": 0 }, "users": users, "relationships": friends, "private_channels": [], "guilds": guilds, "merged_members": [], "sessions": [], "session_id": "x", "read_state": { "entries": [] }, "user_guild_settings": { "entries": [] } })
}

/// What a few busy servers send, `n` counts up.
fn event(n: u64) -> (&'static str, Value) {
    let id = |base: u64, n: u64| (base + n * 4_194_304).to_string();
    let guild = id(700_000_000_000_000_000, n % 5);
    let channel = id(710_000_000_000_000_000, (n % 5) * 1000 + n % 7);
    let person = n % 90;
    let user = json!({ "id": id(740_000_000_000_000_000, person), "username": format!("person{person}"), "global_name": format!("Person {person}"), "avatar": "a1b2c3d4e5f6a1b2c3d4e5f6a1b2c3d4", "discriminator": "0", "public_flags": 0 });
    let message = |n: u64| id(750_000_000_000_000_000, n);
    match n % 20 {
        0..=7 => ("PRESENCE_UPDATE", json!({ "user": { "id": user["id"] }, "guild_id": guild, "status": "online", "client_status": { "desktop": "online" }, "activities": [{ "type": 0, "name": "A game", "id": "x", "created_at": 1, "details": "In a match", "state": "Playing" }] })),
        8..=12 => ("MESSAGE_CREATE", json!({ "id": message(n), "channel_id": channel, "guild_id": guild, "author": user, "member": { "roles": [], "nick": null, "joined_at": "2024-01-01T00:00:00Z" }, "content": format!("message number {n}, with some words and a link https://example.com/page?id={n}"), "timestamp": "2026-12-01T00:00:00.000000+00:00", "edited_timestamp": null, "tts": false, "mention_everyone": false, "mentions": [], "mention_roles": [], "attachments": [], "embeds": [], "pinned": false, "type": 0, "flags": 0 })),
        13 | 14 => ("TYPING_START", json!({ "channel_id": channel, "guild_id": guild, "user_id": user["id"], "timestamp": 1_798_000_000, "member": { "user": user, "roles": [] } })),
        15 => ("MESSAGE_UPDATE", json!({ "id": message(n - 5), "channel_id": channel, "guild_id": guild, "author": user, "content": "edited", "edited_timestamp": "2026-12-01T00:00:01.000000+00:00", "embeds": [], "attachments": [] })),
        16 => ("VOICE_STATE_UPDATE", json!({ "guild_id": guild, "channel_id": id(710_000_000_000_000_000, (n % 5) * 1000), "user_id": user["id"], "session_id": "s", "mute": false, "deaf": false, "self_mute": n % 40 == 16, "self_deaf": false, "self_video": false, "suppress": false, "member": { "user": user, "roles": [] } })),
        17 => ("MESSAGE_REACTION_ADD", json!({ "user_id": user["id"], "channel_id": channel, "guild_id": guild, "message_id": message(n - 7), "emoji": { "id": null, "name": "👍" }, "type": 0, "burst": false })),
        18 => ("GUILD_MEMBER_LIST_UPDATE", json!({ "guild_id": guild, "id": "everyone", "online_count": 200, "member_count": 900, "groups": [{ "id": "online", "count": 200 }], "ops": [{ "op": "UPDATE", "index": n % 90, "item": { "member": { "user": user, "roles": [], "presence": { "user": { "id": user["id"] }, "status": "idle", "client_status": {}, "activities": [] } } } }] })),
        _ => ("MESSAGE_DELETE", json!({ "id": message(n - 10), "channel_id": channel, "guild_id": guild })),
    }
}

fn frame(event: &str, seq: u64, data: &Value) -> Vec<u8> {
    serde_json::to_vec(&json!({ "op": 0, "s": seq, "t": event, "d": data })).unwrap()
}

fn deliver(frame: &[u8]) {
    if let Some(dispatch) = crate::api::gateway::inbound(frame) {
        dispatch.finish();
    }
}

fn until_idle() {
    while AFTER_QUEUED.load(Ordering::Relaxed) > 0 {
        std::thread::sleep(Duration::from_millis(1));
    }
    let _ = ask("PERF_SYNC", "{}");
}

fn measure(label: &str, sources: Vec<&'static str>, per_ms: f64) {
    let _home = Home::new("perf");
    let mut previous = BTreeMap::new();
    swap_store(&mut previous);
    crate::api::rest::set_test_mock(Some(|_: &Value| Ok(crate::api::rest::Response { status: 200, headers: BTreeMap::new(), bytes: b"{}".to_vec(), text: "{}".into() })));
    crate::api::state::reset();
    let mut names = Vec::new();
    for code in &sources {
        let source = parse(code, false).unwrap();
        settings_model::set(&format!("plugins.{}.enabled", source.name), true);
        names.push(source.name);
    }
    let (high_sender, high) = channel();
    let (sender, tasks) = channel();
    *HIGH_TASKS.lock().unwrap() = Some(high_sender);
    *TASKS.lock().unwrap() = Some(sender);
    let (started, start) = sync_channel(1);
    let (stopped, stop) = sync_channel(1);
    let worker = std::thread::Builder::new()
        .stack_size(8 << 20)
        .spawn(move || {
            let mut engine = engine::Engine::new().unwrap();
            // SAFETY: the thread is this one, and the handle is closed by the reader.
            let (me, before) = unsafe { (OpenThread(0x0800 | 0x0040, 0, GetCurrentThreadId()), cycles(GetCurrentThread())) };
            for code in sources {
                engine.load(parse(code, false).unwrap());
            }
            started.send((me as usize, cycles(me) - before, engine.memory())).unwrap();
            engine.run_prioritized(&high, &tasks);
            stopped.send(engine.memory()).unwrap();
        })
        .unwrap();
    let (js, start_cycles, start_memory) = start.recv().unwrap();
    let js = js as *mut c_void;
    // SAFETY: the pseudo handle of this thread is always valid.
    let me = unsafe { GetCurrentThread() };
    std::thread::sleep(Duration::from_millis(500));

    let hello = frame("READY", 1, &ready());
    let before = (cycles(js), cycles(me), Instant::now());
    deliver(&hello);
    until_idle();
    let ready = ((cycles(js) - before.0) as f64 / per_ms, (cycles(me) - before.1) as f64 / per_ms);
    std::thread::sleep(Duration::from_millis(700));

    let before = (cycles(js), engine::CALLS.load(Ordering::Relaxed), Instant::now());
    std::thread::sleep(Duration::from_secs(3));
    let idle_seconds = before.2.elapsed().as_secs_f64();
    let idle = (cycles(js) - before.0) as f64 / per_ms / idle_seconds;
    let idle_calls = (engine::CALLS.load(Ordering::Relaxed) - before.1) as f64 / idle_seconds;

    let events: u64 = std::env::var("PERF_EVENTS").ok().and_then(|n| n.parse().ok()).unwrap_or(1000);
    let frames: Vec<Vec<u8>> = (0..events).map(|n| (n, event(n + 100))).map(|(n, (name, data))| frame(name, n + 2, &data)).collect();
    let before = (cycles(js), cycles(me), Instant::now());
    for frame in &frames {
        deliver(frame);
    }
    let gateway_wall = before.2.elapsed();
    until_idle();
    let per = |cycles: u64| cycles as f64 / per_ms * 1000.0 / events as f64;
    let row = json!({
        "plugin": label, "start_ms": start_cycles as f64 / per_ms, "memory_kb": start_memory / 1024,
        "ready_js_ms": ready.0, "ready_gateway_ms": ready.1, "idle_ms_per_s": idle, "idle_calls_per_s": idle_calls,
        "event_js_us": per(cycles(js) - before.0), "event_gateway_us": per(cycles(me) - before.1),
        "event_gateway_wall_us": gateway_wall.as_secs_f64() * 1e6 / events as f64,
    });
    *TASKS.lock().unwrap() = None;
    *HIGH_TASKS.lock().unwrap() = None;
    let end_memory = stop.recv_timeout(Duration::from_secs(20)).unwrap_or_default();
    // SAFETY: the worker opened it for this thread.
    unsafe { CloseHandle(js) };
    let _ = worker.join();
    let mut row = row;
    row["memory_after_kb"] = json!(end_memory / 1024);
    println!("PERF {row}");
    for name in names {
        plugins::unregister(&name);
    }
    crate::api::rest::clear_test_mock();
    swap_store(&mut previous);
}

#[test]
#[ignore = "measures, it checks nothing"]
fn costs() {
    let per_ms = cycles_per_ms();
    let only = std::env::var("PERF_ONLY").ok();
    let (part, parts) = std::env::var("PERF_PART")
        .ok()
        .and_then(|part| part.split_once('/').map(|(a, b)| (a.parse().unwrap(), b.parse().unwrap())))
        .unwrap_or((0usize, 1usize));
    let chosen: Vec<(String, &'static str)> = BUILTIN
        .iter()
        .map(|&(_, code)| (parse(code, false).unwrap().name, code))
        .filter(|(name, _)| only.as_ref().is_none_or(|only| only.split(',').any(|other| other == name)))
        .collect();
    if std::env::var_os("PERF_TOGETHER").is_some() {
        return measure("together", chosen.into_iter().map(|(_, code)| code).collect(), per_ms);
    }
    if part == 0 {
        measure("none", Vec::new(), per_ms);
    }
    for (_, (name, code)) in chosen.into_iter().enumerate().filter(|(n, _)| n % parts == part) {
        measure(&name, vec![code], per_ms);
    }
}
