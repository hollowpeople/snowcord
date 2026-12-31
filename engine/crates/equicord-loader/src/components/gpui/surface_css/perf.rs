//! What a stylesheet costs in one drawn frame, on a made-up window with about as many elements as Discord's.
//! `scripts/engine.sh test --ignored --exact components::gpui::surface_css::perf::frames --nocapture`
use std::time::Instant;

use super::*;

struct Node {
    id: String,
    key: Option<u64>,
    children: Vec<Node>,
}

fn node(id: impl Into<String>, children: Vec<Node>) -> Node {
    Node { id: id.into(), key: None, children }
}

fn many(count: usize, make: impl Fn(usize) -> Node) -> Vec<Node> {
    (0..count).map(make).collect()
}

fn keyed(key: usize, children: Vec<Node>) -> Node {
    Node { id: "el".into(), key: Some(key as u64), children }
}

fn chain(depth: usize, last: Vec<Node>) -> Node {
    (0..depth).fold(node("", last), |inner, _| node("", vec![inner]))
}

fn window() -> Node {
    let rail = many(60, |n| node(format!("guild-{n}"), vec![chain(2, vec![node("guild-icon", vec![])]), node("", vec![])]));
    let channels = many(45, |n| node(format!("channel-row-{n}"), vec![node("", vec![node("channel-icon", vec![]), chain(1, vec![node("mana-node", vec![])])]), node("", vec![node("mana-tracked-hover", vec![])])]));
    let messages = many(40, |n| {
        let toolbar = keyed(n * 10 + 1, many(5, |b| node(format!("btn-{b}"), vec![node("", vec![])])));
        let body = node(format!("message-content-{n}"), vec![node("", vec![keyed(n * 10 + 2, vec![]), keyed(n * 10 + 3, vec![node("", vec![])])])]);
        let header = node("", vec![node("mana-node", vec![node("", vec![])]), node("member-tag", vec![]), node("", vec![])]);
        node("msg", vec![keyed(n * 10, vec![node("", vec![node("avatar", vec![node("", vec![])]), chain(1, vec![header, body])]), toolbar])])
    });
    let members = many(45, |n| node(format!("member-row-{n}"), vec![chain(1, vec![node("avatar", vec![node("", vec![])]), chain(1, vec![node("mana-node", vec![]), node("member-tag", vec![])])]), node("", vec![])]));
    let user = node("account-row", vec![node("account-trigger", vec![chain(2, vec![node("mana-node", vec![])])]), node("mute-button", vec![node("", vec![])]), node("settings-button", vec![node("", vec![])])]);
    node("", vec![
        node("app-title", vec![node("window-controls", many(3, |_| node("", vec![])))]),
        node("workspace", vec![
            node("rail-nav", vec![node("", rail)]),
            node("sidebar-nav", vec![node("channel-list", channels), user]),
            node("", vec![node("channel-header", many(8, |n| node(format!("header-{n}"), vec![node("", vec![])]))), node("chat", vec![chain(2, messages)]), node("composer-scroller", vec![chain(3, vec![node("composer", vec![])])])]),
            node("side-panel-members", vec![node("member-list", members)]),
        ]),
    ])
}

fn count(node: &Node) -> usize {
    1 + node.children.iter().map(count).sum::<usize>()
}

/// One phase of a frame: what `css_ancestor` and `resolve_style` ask for on each Div.
fn phase(node: &Node, applied: &mut usize) {
    let identity = std::ptr::from_ref(node) as usize;
    let _scope = needs_ancestry().then(|| {
        enter(identity, &node.id, identity, &[], |into| into.extend(node.children.iter().map(|child| std::ptr::from_ref(child) as usize)))
    });
    if crate::plugin_api::surface_classes::active() {
        apply(identity, &node.id, State { native_key: node.key, ..State::default() }, |_, _| *applied += 1);
    }
    for child in &node.children {
        phase(child, applied);
    }
}

const REPLY: &str = "#el[data-native-key] > div:not([id]) > #el[data-native-key]:not(:nth-child(odd)):not(:nth-child(even)) { padding-right: 2px; }";
const HIDE: &str = "#dm-shop-link, #dm-nitro-link, #dm-family-center-link, #boost-goal-row, #acct-status-caution, #mute-chevron, #deafen-chevron, #gift-button, #sticker-button { display: none; }";
const TAGS: &str = "#member-tag { visibility: hidden; opacity: 0; pointer-events: none; }
#profile-tag { visibility: hidden; opacity: 0; pointer-events: none; }
#msg #mana-tracked-hover, #msg #el[data-native-hover-content] { visibility: hidden; opacity: 0; pointer-events: none; }
#profile-modal #el > * > #mana-tracked-hover, #profile-modal #el > * > #el[data-native-hover-content] { visibility: hidden; opacity: 0; pointer-events: none; }
#member-list #el[data-native-absolute] { height: 0px; }
#composer-scroller > div > div:nth-child(3) > div:first-child:nth-last-child(5) { position: absolute; transform: translateY(200%); visibility: hidden; pointer-events: none; }
#profile-modal #profile-frame-overlay { transform: translateY(-200%); }";
const PFP: &str = "#call-tile-avatar, #call-tile-avatar-*, #tile-avatar-leaf, #call-tile-avatar-* Avatar > div { width: 100%; height: 100%; border-radius: 0px; }
#call-tile-avatar-* > node { width: 100%; height: 100%; }
#call-tile-avatar::image, #call-tile-avatar-*::image, #tile-avatar-leaf::image { border-radius: 0px; }";

fn theme() -> String {
    let mut css = String::from(":root { --accent: #5865f2; --space: 8px; --panel: rgba(20, 20, 30, 0.6); }\n#workspace { --panel-radius: 12px; }\n#member-list { --row: var(--space); }\n");
    let ids = ["rail-nav", "sidebar-nav", "channel-list", "side-panel-members", "app-title", "channel-header", "account-row", "msg", "composer", "avatar", "member-list", "chat"];
    for (n, id) in ids.iter().enumerate() {
        css.push_str(&format!("#{id} {{ background: var(--panel); border-radius: var(--panel-radius, 8px); }}\n#{id}:hover {{ background: #{n:x}{n:x}2233; }}\n#{id} > div {{ padding-left: {n}px; }}\n"));
    }
    for n in 0..40 {
        css.push_str(&format!("#extra-{n}, #extra-{n}-* {{ opacity: 0.{n}; }}\n"));
    }
    css
}

#[test]
#[ignore = "measures, it checks nothing"]
fn frames() {
    let tree = window();
    let elements = count(&tree);
    let theme = theme();
    let all = [REPLY, HIDE, TAGS, PFP].join("\n");
    for (name, css) in [("nothing", ""), ("MessageLogger", REPLY), ("EquiTweaks", HIDE), ("Declutter", TAGS), ("FullVCPFP", PFP), ("these four", &all), ("a theme", &theme)] {
        crate::api::styles::register_style("perf", "perf", css).unwrap();
        refresh(REVISION.load(Ordering::Acquire) + 1);
        let mut applied = 0;
        let mut times: Vec<f64> = (0..40)
            .map(|_| {
                let began = Instant::now();
                for _ in 0..3 {
                    phase(&tree, &mut applied);
                }
                began.elapsed().as_secs_f64() * 1000.0
            })
            .collect();
        times.sort_by(f64::total_cmp);
        println!("FRAME {name}: {:.3} ms a frame, {elements} elements, {} values applied", times[times.len() / 2], applied / 40);
    }
    crate::api::styles::unregister_style("perf", "perf");
    refresh(REVISION.load(Ordering::Acquire) + 1);
}
