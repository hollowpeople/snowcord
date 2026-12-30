use std::cell::OnceCell;
use std::collections::{BTreeSet, HashMap};
use std::ops::ControlFlow;

use iced_x86::{Decoder, DecoderOptions, Instruction, OpKind};

use crate::utils::flow::{self, Holder, Value};
use crate::utils::image::{Arm64Jumps, Arm64Rule, Callees, Follow, Image, Own, source_hash};
use crate::utils::ops::{self, Op, Target};

pub(super) const BL_CALLS: Callees = Callees {
    arm64: Arm64Rule {
        jumps: Arm64Jumps::Skipped,
        ..Callees::CALLS.arm64
    },
    ..Callees::CALLS
};

pub(super) const OUTSIDE_CALLS: Callees = Callees {
    own: Own::Dropped(Follow::Nothing),
    ..Callees::CALLS
};

pub(super) const OUTSIDE_DIRECT_AND_SLOT_CALLS: Callees = Callees {
    own: Own::Dropped(Follow::Nothing),
    ..Callees::DIRECT_AND_SLOT_CALLS
};

pub const FEW_CALLERS_SITES_MAX: u32 = 1024;

pub(super) fn read_u32(image: &Image, addr: usize) -> Option<u32> {
    Some(u32::from_le_bytes(image.read(addr, 4)?.try_into().ok()?))
}

pub(crate) fn functions_referencing(image: &Image, needle: &[u8]) -> BTreeSet<usize> {
    image
        .find(needle)
        .into_iter()
        .flat_map(|at| image.lea_refs(at))
        .filter_map(|site| image.function_start(site))
        .collect()
}

pub(super) fn x86_code(image: &Image, start: usize, end: usize) -> Vec<Instruction> {
    let Some(bytes) = end.checked_sub(start).and_then(|len| image.read(start, len)) else {
        return Vec::new();
    };
    Decoder::with_ip(64, bytes, start as u64, DecoderOptions::NONE)
        .into_iter()
        .collect()
}

/// The code the saved answers below come from. Changing any of it has them worked out again.
const RULES: [u32; 5] = [
    source_hash(include_bytes!("locate.rs")),
    source_hash(include_bytes!("../utils/flow.rs")),
    source_hash(include_bytes!("../utils/ops.rs")),
    source_hash(include_bytes!("../utils/arguments.rs")),
    source_hash(include_bytes!("../utils/arm64.rs")),
];

/// The two role views use the same BoxPool call sites. Resolve them before
/// the first hook goes in and reuse the answer for this image's attach.
#[derive(Default)]
pub(crate) struct RoleClickLookup(OnceCell<Option<RoleClick>>);

pub(super) struct RoleClick {
    pub make_mut: usize,
    pub callers: Vec<usize>,
    pub field: Result<usize, Vec<(usize, usize)>>,
}

impl RoleClickLookup {
    pub(super) fn get(&self, image: &Image) -> Option<&RoleClick> {
        self.0.get_or_init(|| {
            let (make_mut, callers) = box_pool_make_mut(image)?;
            // Walking the thousands of callers takes most of a second, and gives the same field for the same build.
            let name = format!("role click field {:x} {} {RULES:x?}", make_mut - image.base, callers.len());
            let mut unclear = Vec::new();
            let field = image
                .derived(&name, || match box_pool_click_field(image, make_mut, &callers) {
                    Ok(field) => Some(vec![u32::try_from(field).ok()?]),
                    Err(counted) => {
                        unclear = counted;
                        None
                    }
                })
                .and_then(|field| Some(*field.first()? as usize))
                .ok_or(unclear);
            Some(RoleClick { make_mut, callers, field })
        }).as_ref()
    }
}

/// Find callers that reach a different caller at exactly three call edges.
pub(super) fn adapter_candidates(image: &Image, downcast: usize, rule: Callees) -> BTreeSet<usize> {
    let name = format!("adapters {:x} {rule:?} {RULES:x?}", downcast - image.base);
    let found = image.derived(&name, || {
        let found = search_adapters(image, downcast, rule);
        found.into_iter().map(|at| u32::try_from(at - image.base).ok()).collect()
    });
    found.into_iter().flatten().map(|at| image.base + at as usize).collect()
}

fn search_adapters(image: &Image, downcast: usize, rule: Callees) -> BTreeSet<usize> {
    let callers = image.callers(downcast).into_iter().filter_map(|site| image.function_start(site)).collect();
    let mut decoded = HashMap::new();
    three_call_candidates(&callers, |at, next| {
        next.extend(decoded.entry(at).or_insert_with(|| image.callees(at, rule)).iter().copied());
    })
}

fn three_call_candidates(callers: &BTreeSet<usize>, mut add_edges: impl FnMut(usize, &mut BTreeSet<usize>)) -> BTreeSet<usize> {
    callers.iter().copied().filter(|&root| {
        let mut layer = BTreeSet::from([root]);
        for _ in 0..3 {
            let mut next = BTreeSet::new();
            for node in layer {
                add_edges(node, &mut next);
            }
            layer = next;
        }
        layer.iter().any(|target| *target != root && callers.contains(target))
    }).collect()
}

#[cfg(test)]
#[test]
fn adapter_search_preserves_depth_and_deduplicates_paths() {
    let callers = BTreeSet::from([1, 5, 6]);
    let found = three_call_candidates(&callers, |at, next| {
        let edges: &[usize] = match at {
            1 => &[2, 2, 3],
            2 | 3 => &[4],
            4 => &[5],
            6 => &[5],
            _ => &[],
        };
        next.extend(edges);
    });
    assert_eq!(found, BTreeSet::from([1]));
}

fn box_pool_make_mut(image: &Image) -> Option<(usize, Vec<usize>)> {
    image
        .functions_at_column(b"leyline/src/box_pool.rs", 47)
        .into_iter()
        .map(|(start, _)| (start, image.callers(start)))
        .max_by_key(|(start, callers)| (callers.len(), *start))
}

fn box_pool_click_field(
    image: &Image,
    make_mut: usize,
    callers: &[usize],
) -> Result<usize, Vec<(usize, usize)>> {
    let mut fields: HashMap<usize, usize> = HashMap::new();
    for &site in callers {
        let mut field = None;
        let mut mutable = if image.arm64 { None } else { Some(make_mut) };
        // Linux can load the message's vtable before the call.
        let start = if image.arm64 {
            site
        } else {
            image.function_start(site).unwrap_or(site)
        };
        let stored = flow::walk(image, start, site + 0x60, |insn, state| {
            if insn.at < site {
                return ControlFlow::Continue(());
            }
            if let Op::Call(Target::Direct(callee)) = insn.op
                && image.arm64
                && state.argument(0) == Value::Returned(Some(make_mut))
            {
                mutable = Some(callee);
            }
            let (Op::Load { mem, size, .. } | Op::Store { mem, size, .. }) = insn.op else {
                return ControlFlow::Continue(());
            };
            match (insn.op, field) {
                (Op::Load { pair: None, .. }, None) => {
                    if let Value::Loaded {
                        from: Holder::Returned(Some(callee)),
                        offset,
                        ..
                    } = state.load(mem, 0, size)
                        && Some(callee) == mutable
                    {
                        field = Some(offset);
                    }
                }
                (Op::Store { src, size: 8, .. }, Some(field))
                    if field > 0
                        && mem.accessed() == field + 8
                        && (image.arm64 || matches!(state.operand(src), Value::Address(_))) =>
                {
                    return ControlFlow::Break(field as usize);
                }
                _ => {}
            }
            ControlFlow::Continue(())
        });
        if let Some(field) = stored {
            *fields.entry(field).or_default() += 1;
        }
    }
    let mut counted: Vec<(usize, usize)> = fields.into_iter().map(|(field, count)| (count, field)).collect();
    counted.sort_unstable();
    match counted[..] {
        [.., (second, _), (first, field)] if first > 2 * second => Ok(field),
        [(first, field)] if first > 2 => Ok(field),
        _ => Err(counted),
    }
}

/// Follow up to 3 unconditional tail-jump thunks.
pub(crate) fn follow_tail_branches(image: &Image, mut func: usize) -> usize {
    for _ in 0..3 {
        let Some((start, end)) = image.function_bounds(func) else {
            break;
        };
        // Only follow pure thunk functions (very small body ending in a jump).
        match last_external_b(image, func) {
            Some(next) if end - start <= 0x20 => func = next,
            _ => break,
        }
    }
    func
}

pub(super) fn x86_body(image: &Image, func: usize) -> Option<((usize, usize), Vec<Instruction>)> {
    let (start, end) = image.function_bounds(func)?;
    Some(((start, end), x86_code(image, start, end)))
}

pub(super) fn x86_has_immediate(ins: &Instruction, value: u64) -> bool {
    (0..ins.op_count()).any(|op| {
        matches!(
            ins.op_kind(op),
            OpKind::Immediate8
                | OpKind::Immediate16
                | OpKind::Immediate32
                | OpKind::Immediate64
                | OpKind::Immediate8to16
                | OpKind::Immediate8to32
                | OpKind::Immediate8to64
                | OpKind::Immediate32to64
        ) && ins.immediate(op) == value
    })
}

pub(super) fn x86_entry(image: &Image, target: usize, arguments: usize) -> Result<usize, String> {
    if !image.arm64 {
        crate::utils::arguments::forwards(image, target, arguments)
            .map_err(|refusal| refusal.describe("hook target"))?;
    }
    Ok(target)
}

pub(super) const FMOV_S0_1_0: u32 = 0x1e2e_1000;

pub(super) fn caller_functions(image: &Image, func: usize) -> BTreeSet<usize> {
    let mut out = BTreeSet::new();
    for site in image.callers(func) {
        if let Some(caller) = image.function_start(site)
            && caller != func
        {
            out.insert(caller);
        }
    }
    for slot in image.pointer_refs(func) {
        for delta in [0usize, 8, 16, 24, 32] {
            let Some(vtable) = slot.checked_sub(delta) else {
                continue;
            };
            for site in image.lea_refs(vtable) {
                if let Some(caller) = image.function_start(site)
                    && caller != func
                {
                    out.insert(caller);
                }
            }
        }
    }
    out
}

pub(super) fn unique_caller_of(image: &Image, func: usize, label: &str) -> Result<usize, String> {
    let mut callers: Vec<usize> = image
        .call_refs(func)
        .into_iter()
        .filter_map(|site| image.function_start(site))
        .collect();
    callers.sort_unstable();
    callers.dedup();
    match callers[..] {
        [only] => Ok(only),
        _ => Err(format!("{label} not unique ({} matches)", callers.len())),
    }
}

pub(super) fn unique_caller(image: &Image, func: usize, label: &str) -> Result<usize, String> {
    if image.arm64 || !image.call_refs(func).is_empty() {
        return unique_caller_of(image, func, label);
    }
    let callers: BTreeSet<usize> = image
        .callers(func)
        .into_iter()
        .filter_map(|site| image.function_start(site))
        .collect();
    match callers.into_iter().collect::<Vec<_>>()[..] {
        [only] => Ok(only),
        ref all => Err(format!("{label} not unique ({} matches)", all.len())),
    }
}

#[derive(Debug, Clone, Copy)]
pub struct LivePatchTarget {
    pub site: usize,
    pub orig_word: u32,
    pub enabled_word: u32,
}

pub(super) fn external_callees_of(image: &Image, func: usize) -> Vec<usize> {
    let mut out = image.callees(func, Callees::OUTSIDE_DIRECT);
    out.sort_unstable();
    out.dedup();
    out
}

pub(super) fn last_external_b(image: &Image, func: usize) -> Option<usize> {
    let (s, e) = image.function_bounds(func)?;
    ops::code(image, s, e).into_iter().rev().find_map(|insn| match insn.op {
        Op::Jump(Target::Direct(target)) if !(s..e).contains(&target) => Some(target),
        _ => None,
    })
}
