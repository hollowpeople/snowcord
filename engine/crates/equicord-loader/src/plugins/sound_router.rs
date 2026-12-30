//! SoundPad's half of the system: the audio devices, sounds played to one of them, and the microphone passed on to one.
//! Only works while SoundPad is on. Nothing that is heard goes to a plugin or to a file.

use std::collections::HashMap;
use std::ffi::c_void;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, LazyLock, Mutex, MutexGuard};

use serde_json::{Value, json};

use super::illegalcord::{bytes, spawn, windows::read_text};

type Handle = *mut c_void;

const ENDED: &str = "equicord:sound-ended";
const MAPPER: u32 = u32::MAX;
const EVENT: u32 = 0x0005_0000;
const DONE: u32 = 1;
const RATE: u32 = 48_000;
/// 20 ms of two channels.
const PIECE: usize = RATE as usize / 50 * 2;
const PIECES: usize = 6;
const LARGEST: usize = 64 * 1024 * 1024;

#[repr(C, packed)]
struct Format {
    tag: u16,
    channels: u16,
    rate: u32,
    bytes_per_second: u32,
    frame: u16,
    bits: u16,
    extra: u16,
}

#[repr(C)]
struct Header {
    data: *mut i16,
    len: u32,
    recorded: u32,
    user: usize,
    flags: u32,
    loops: u32,
    next: *mut Header,
    reserved: usize,
}

#[repr(C, packed)]
struct OutCaps {
    maker: u16,
    product: u16,
    version: u32,
    name: [u16; 32],
    formats: u32,
    channels: u16,
    reserved: u16,
    support: u32,
}

#[repr(C, packed)]
struct InCaps {
    maker: u16,
    product: u16,
    version: u32,
    name: [u16; 32],
    formats: u32,
    channels: u16,
    reserved: u16,
}

#[link(name = "winmm")]
unsafe extern "system" {
    fn waveOutGetNumDevs() -> u32;
    fn waveInGetNumDevs() -> u32;
    fn waveOutGetDevCapsW(device: usize, caps: *mut OutCaps, size: u32) -> u32;
    fn waveInGetDevCapsW(device: usize, caps: *mut InCaps, size: u32) -> u32;
    fn waveOutMessage(device: usize, message: u32, first: usize, second: usize) -> u32;
    fn waveInMessage(device: usize, message: u32, first: usize, second: usize) -> u32;
    fn waveOutOpen(out: *mut Handle, device: u32, format: *const Format, event: Handle, data: usize, flags: u32) -> u32;
    fn waveOutPrepareHeader(out: Handle, header: *mut Header, size: u32) -> u32;
    fn waveOutUnprepareHeader(out: Handle, header: *mut Header, size: u32) -> u32;
    fn waveOutWrite(out: Handle, header: *mut Header, size: u32) -> u32;
    fn waveOutReset(out: Handle) -> u32;
    fn waveOutClose(out: Handle) -> u32;
    fn waveInOpen(input: *mut Handle, device: u32, format: *const Format, event: Handle, data: usize, flags: u32) -> u32;
    fn waveInPrepareHeader(input: Handle, header: *mut Header, size: u32) -> u32;
    fn waveInUnprepareHeader(input: Handle, header: *mut Header, size: u32) -> u32;
    fn waveInAddBuffer(input: Handle, header: *mut Header, size: u32) -> u32;
    fn waveInStart(input: Handle) -> u32;
    fn waveInReset(input: Handle) -> u32;
    fn waveInClose(input: Handle) -> u32;
}
#[link(name = "kernel32")]
unsafe extern "system" {
    fn CreateEventW(security: Handle, manual: i32, set: i32, name: *const u16) -> Handle;
    fn WaitForSingleObject(handle: Handle, milliseconds: u32) -> u32;
    fn CloseHandle(handle: Handle) -> i32;
}

const HEADER: u32 = size_of::<Header>() as u32;

struct Playing {
    stop: Arc<AtomicBool>,
}

struct Microphone {
    stop: Arc<AtomicBool>,
    volume: Arc<AtomicU32>,
}

#[derive(Default)]
struct State {
    sounds: HashMap<String, PathBuf>,
    playing: HashMap<u64, Playing>,
    microphone: Option<Microphone>,
}

static STATE: LazyLock<Mutex<State>> = LazyLock::new(Mutex::default);

fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|err| err.into_inner())
}

fn check() -> Result<(), String> {
    if crate::api::settings_model::get_or("plugins.SoundPad.enabled", false) || cfg!(test) {
        Ok(())
    } else {
        Err("SoundPad is off".into())
    }
}

fn format(rate: u32, channels: u16) -> Format {
    Format {
        tag: 1,
        channels,
        rate,
        bytes_per_second: rate * u32::from(channels) * 2,
        frame: channels * 2,
        bits: 16,
        extra: 0,
    }
}

fn text(wide: &[u16]) -> String {
    String::from_utf16_lossy(&wide[..wide.iter().position(|&unit| unit == 0).unwrap_or(wide.len())])
}

/// Windows' lasting id of a device, `{0.0.0.00000000}.{...}`.
fn lasting_id(ask: unsafe extern "system" fn(usize, u32, usize, usize) -> u32, device: usize) -> Option<String> {
    const ID: u32 = 0x0811;
    const ID_SIZE: u32 = 0x0812;
    let mut size = 0u32;
    // SAFETY: the size is written to a u32, the id to a buffer of that size.
    unsafe {
        if ask(device, ID_SIZE, (&raw mut size) as usize, 0) != 0 || !(2..=1024).contains(&size) {
            return None;
        }
        let mut id = vec![0u16; size as usize / 2 + 1];
        (ask(device, ID, id.as_mut_ptr() as usize, size as usize) == 0).then(|| text(&id))
    }
}

/// The whole name. The wave functions cut it at 31 characters.
fn whole_name(id: &str, short: &str) -> String {
    const MACHINE: isize = 0x8000_0002_u32 as i32 as isize;
    let kind = if id.starts_with("{0.0.1.") { "Capture" } else { "Render" };
    let Some((_, guid)) = id.split_once("}.") else {
        return short.to_owned();
    };
    let path = format!(r"SOFTWARE\Microsoft\Windows\CurrentVersion\MMDevices\Audio\{kind}\{guid}\Properties");
    let name = read_text(MACHINE, &path, "{a45c254e-df1c-4efd-8020-67d146a850e0},2");
    let maker = read_text(MACHINE, &path, "{b3f8fa53-0004-438e-9003-51a46e139bfc},6");
    match (name, maker) {
        (Some(name), Some(maker)) if format!("{name} ({maker})").starts_with(short) => format!("{name} ({maker})"),
        _ => short.to_owned(),
    }
}

fn devices(output: bool) -> Vec<(u32, String, String)> {
    // SAFETY: each call gets a structure of the size it is told.
    let count = unsafe { if output { waveOutGetNumDevs() } else { waveInGetNumDevs() } };
    (0..count)
        .filter_map(|device| {
            let at = device as usize;
            let name = if output {
                // SAFETY: plain numbers, for which zeros are fine.
                let mut caps: OutCaps = unsafe { std::mem::zeroed() };
                // SAFETY: as above.
                (unsafe { waveOutGetDevCapsW(at, &mut caps, size_of::<OutCaps>() as u32) } == 0).then_some({ caps.name })
            } else {
                // SAFETY: as above.
                let mut caps: InCaps = unsafe { std::mem::zeroed() };
                // SAFETY: as above.
                (unsafe { waveInGetDevCapsW(at, &mut caps, size_of::<InCaps>() as u32) } == 0).then_some({ caps.name })
            };
            let short = text(&name?);
            let id = lasting_id(if output { waveOutMessage } else { waveInMessage }, at);
            let id = id.unwrap_or_else(|| short.clone());
            Some((device, whole_name(&id, &short), id))
        })
        .collect()
}

fn find(output: bool, id: &str) -> Result<u32, String> {
    if id == "default" || id.is_empty() {
        return Ok(MAPPER);
    }
    devices(output)
        .into_iter()
        .find(|(_, _, other)| other == id)
        .map(|(device, ..)| device)
        .ok_or_else(|| "That audio device is not connected".into())
}

/// `audioDevices()`: what a page gets from `navigator.mediaDevices.enumerateDevices()`.
fn audio_devices(_: &Value) -> Result<Value, String> {
    check()?;
    let list = [(true, "audiooutput"), (false, "audioinput")].into_iter().flat_map(|(output, kind)| {
        devices(output)
            .into_iter()
            .map(move |(_, name, id)| json!({ "kind": kind, "label": name, "deviceId": id, "groupId": "" }))
    });
    Ok(list.collect())
}

fn folder() -> PathBuf {
    crate::home().join("cache").join("soundpad")
}

/// `addSound(id, audio)`: keeps a sound until SoundPad lets go of it.
fn add_sound(args: &Value) -> Result<Value, String> {
    static CLEANED: AtomicBool = AtomicBool::new(false);
    check()?;
    let id = args[0]
        .as_str()
        .filter(|id| (1..=64).contains(&id.len()) && id.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'-'))
        .ok_or("addSound expects an id")?
        .to_owned();
    let data = bytes(&args[1], "The sound")?;
    if data.is_empty() || data.len() > LARGEST {
        return Err("The sound must be smaller than 64 MB".into());
    }
    let folder = folder();
    if !CLEANED.swap(true, Ordering::Relaxed) {
        // What the last start of Discord left behind.
        let _ = std::fs::remove_dir_all(&folder);
    }
    let path = folder.join(format!("{id}.audio"));
    std::fs::create_dir_all(&folder)
        .and_then(|()| std::fs::write(&path, data))
        .map_err(|err| format!("The sound could not be kept: {err}"))?;
    state().sounds.insert(id, path);
    Ok(true.into())
}

/// `removeSound(id)`
fn remove_sound(args: &Value) -> Result<Value, String> {
    let gone = args[0].as_str().and_then(|id| state().sounds.remove(id));
    if let Some(path) = &gone {
        let _ = std::fs::remove_file(path);
    }
    Ok(gone.is_some().into())
}

/// One or two channels of 16 bits, from the 32 bit WAV the decoder gives.
fn samples(wav: &[u8], volume: f32) -> Option<(u32, u16, Vec<i16>)> {
    let half = |at: usize| Some(u16::from_le_bytes(wav.get(at..at + 2)?.try_into().ok()?));
    let channels = usize::from(half(22)?);
    let rate = u32::from_le_bytes(wav.get(24..28)?.try_into().ok()?);
    if channels == 0 || !(4_000..=384_000).contains(&rate) {
        return None;
    }
    let kept = channels.min(2);
    let mut out = Vec::with_capacity(wav.len() / 4 / channels * kept);
    for frame in wav.get(44..)?.chunks_exact(channels * 4) {
        for sample in frame.chunks_exact(4).take(kept) {
            let sample = f32::from_le_bytes(sample.try_into().ok()?);
            out.push((sample * volume * 32_767.0).clamp(-32_768.0, 32_767.0) as i16);
        }
    }
    (!out.is_empty()).then_some((rate, kept as u16, out))
}

struct Event(Handle);

impl Event {
    fn new() -> Result<Event, String> {
        // SAFETY: an event of this process without a name.
        let event = unsafe { CreateEventW(std::ptr::null_mut(), 0, 0, std::ptr::null()) };
        if event.is_null() { Err("Windows gave no event".into()) } else { Ok(Event(event)) }
    }

    fn wait(&self) {
        // SAFETY: the event lives as long as self.
        unsafe { WaitForSingleObject(self.0, 30) };
    }
}

impl Drop for Event {
    fn drop(&mut self) {
        // SAFETY: nothing uses the event after this.
        unsafe { CloseHandle(self.0) };
    }
}

struct Output {
    out: Handle,
    // Closed after the device that sets it.
    event: Event,
}

impl Output {
    fn open(device: u32, rate: u32, channels: u16) -> Result<Output, String> {
        let event = Event::new()?;
        let mut out = std::ptr::null_mut();
        // SAFETY: the format is copied, the event lives as long as the device is open.
        let code = unsafe { waveOutOpen(&mut out, device, &format(rate, channels), event.0, 0, EVENT) };
        if code != 0 {
            return Err(format!("The audio output could not be opened ({code})"));
        }
        Ok(Output { out, event })
    }
}

impl Drop for Output {
    fn drop(&mut self) {
        // SAFETY: reset gives every buffer back before the device closes.
        unsafe {
            waveOutReset(self.out);
            waveOutClose(self.out);
        }
    }
}

fn header(data: &mut [i16]) -> Header {
    Header {
        data: data.as_mut_ptr(),
        len: size_of_val(data) as u32,
        recorded: 0,
        user: 0,
        flags: 0,
        loops: 0,
        next: std::ptr::null_mut(),
        reserved: 0,
    }
}

fn is_done(header: &Header) -> bool {
    // SAFETY: Windows writes this while the sound plays.
    unsafe { std::ptr::read_volatile(&raw const header.flags) & DONE != 0 }
}

fn play_all(output: &Output, data: &mut [i16], stop: &AtomicBool) -> Result<(), String> {
    let mut header = header(data);
    // SAFETY: the samples and the header stay where they are until Windows gave them back, which reset makes it do.
    unsafe {
        if waveOutPrepareHeader(output.out, &mut header, HEADER) != 0 {
            return Err("The sound could not be prepared".into());
        }
        let written = waveOutWrite(output.out, &mut header, HEADER);
        while written == 0 && !is_done(&header) && !stop.load(Ordering::Relaxed) {
            output.event.wait();
        }
        waveOutReset(output.out);
        waveOutUnprepareHeader(output.out, &mut header, HEADER);
        if written == 0 { Ok(()) } else { Err("The sound could not be played".into()) }
    }
}

fn volume(value: &Value) -> f32 {
    value.as_f64().unwrap_or(1.0).clamp(0.0, 1.0) as f32
}

/// `playSoundOn(id, device, volume)`: gives back a number. "equicord:sound-ended" tells when it is over.
fn play_sound(args: &Value) -> Result<Value, String> {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    const MOST: usize = 32;
    check()?;
    let path = args[0].as_str().and_then(|id| state().sounds.get(id).cloned()).ok_or("There is no such sound")?;
    let device = find(true, args[1].as_str().unwrap_or("default"))?;
    let volume = volume(&args[2]);
    let number = NEXT.fetch_add(1, Ordering::Relaxed);
    let stop = Arc::new(AtomicBool::new(false));
    {
        let mut state = state();
        if state.playing.len() >= MOST {
            return Err("Too many sounds are playing".into());
        }
        state.playing.insert(number, Playing { stop: stop.clone() });
    }
    let started = std::thread::Builder::new().name("equicord-soundpad".into()).spawn(move || {
        let played = crate::plugin_api::audio_player::decode_file(&path).and_then(|wav| {
            let (rate, channels, mut data) = samples(&wav, volume).ok_or("The sound is empty")?;
            drop(wav);
            play_all(&Output::open(device, rate, channels)?, &mut data, &stop)
        });
        state().playing.remove(&number);
        crate::bridge::dispatch_event(ENDED, json!({ "id": number, "error": played.err() }));
    });
    if let Err(err) = started {
        state().playing.remove(&number);
        return Err(err.to_string());
    }
    Ok(number.into())
}

/// `stopSoundOn(number)`, or every sound without a number.
fn stop_sound(args: &Value) -> Result<Value, String> {
    let wanted = args[0].as_u64();
    for (number, playing) in &state().playing {
        if wanted.is_none_or(|wanted| wanted == *number) {
            playing.stop.store(true, Ordering::Relaxed);
        }
    }
    Ok(true.into())
}

struct Input {
    input: Handle,
    event: Event,
}

impl Input {
    fn open(device: u32) -> Result<Input, String> {
        let event = Event::new()?;
        let mut input = std::ptr::null_mut();
        // SAFETY: as for the output.
        let code = unsafe { waveInOpen(&mut input, device, &format(RATE, 2), event.0, 0, EVENT) };
        if code != 0 {
            return Err(format!("The microphone could not be opened ({code})"));
        }
        Ok(Input { input, event })
    }
}

impl Drop for Input {
    fn drop(&mut self) {
        // SAFETY: as for the output.
        unsafe {
            waveInReset(self.input);
            waveInClose(self.input);
        }
    }
}

fn pass_on(input: &Input, output: &Output, stop: &AtomicBool, volume: &AtomicU32) -> Result<(), String> {
    let mut heard = vec![[0i16; PIECE]; PIECES];
    let mut said = vec![[0i16; PIECE]; PIECES];
    let mut ins: Vec<Header> = heard.iter_mut().map(|piece| header(piece)).collect();
    let mut outs: Vec<Header> = said.iter_mut().map(|piece| header(piece)).collect();
    // SAFETY: neither list changes its size, so buffers and headers stay where they are until both devices were reset.
    unsafe {
        let mut ready = true;
        for header in &mut ins {
            ready &= waveInPrepareHeader(input.input, header, HEADER) == 0;
            ready &= waveInAddBuffer(input.input, header, HEADER) == 0;
        }
        for header in &mut outs {
            ready &= waveOutPrepareHeader(output.out, header, HEADER) == 0;
            header.flags |= DONE;
        }
        ready = ready && waveInStart(input.input) == 0;
        let mut at = 0;
        while ready && !stop.load(Ordering::Relaxed) {
            if !is_done(&ins[at]) {
                input.event.wait();
                continue;
            }
            // A device that is behind misses a piece rather than falling further behind.
            if let Some(free) = outs.iter().position(is_done) {
                let volume = f32::from_bits(volume.load(Ordering::Relaxed));
                let len = (ins[at].recorded as usize / 2).min(PIECE);
                for sample in 0..len {
                    let value = f32::from(ins[at].data.add(sample).read());
                    outs[free].data.add(sample).write((value * volume) as i16);
                }
                outs[free].len = (len * 2) as u32;
                outs[free].flags &= !DONE;
                ready &= len == 0 || waveOutWrite(output.out, &mut outs[free], HEADER) == 0;
                if len == 0 {
                    outs[free].flags |= DONE;
                }
            }
            ins[at].flags &= !DONE;
            ready &= waveInAddBuffer(input.input, &mut ins[at], HEADER) == 0;
            at = (at + 1) % PIECES;
        }
        waveInReset(input.input);
        waveOutReset(output.out);
        for header in &mut ins {
            waveInUnprepareHeader(input.input, header, HEADER);
        }
        for header in &mut outs {
            waveOutUnprepareHeader(output.out, header, HEADER);
        }
        if ready { Ok(()) } else { Err("The microphone was disconnected".into()) }
    }
}

/// `passMicrophone(input, output, volume)`: a job that is done once both devices are open.
fn pass_microphone(args: &Value) -> Result<Value, String> {
    check()?;
    stop_microphone(&Value::Null)?;
    let input = find(false, args[0].as_str().unwrap_or("default"))?;
    let output = find(true, args[1].as_str().unwrap_or("default"))?;
    let stop = Arc::new(AtomicBool::new(false));
    let volume = Arc::new(AtomicU32::new(volume(&args[2]).to_bits()));
    state().microphone = Some(Microphone { stop: stop.clone(), volume: volume.clone() });
    spawn(move || {
        let (opened, answer) = std::sync::mpsc::sync_channel(1);
        std::thread::Builder::new()
            .name("equicord-soundpad-mic".into())
            .spawn(move || {
                let devices = Input::open(input).and_then(|input| Ok((input, Output::open(output, RATE, 2)?)));
                let (input, output) = match devices {
                    Ok(devices) => {
                        let _ = opened.send(Ok(()));
                        devices
                    }
                    Err(err) => {
                        let _ = opened.send(Err(err));
                        return;
                    }
                };
                if let Err(err) = pass_on(&input, &output, &stop, &volume) {
                    crate::bridge::dispatch_event(ENDED, json!({ "microphone": true, "error": err }));
                }
            })
            .map_err(|err| err.to_string())?;
        answer.recv().map_err(|err| err.to_string())??;
        Ok(true.into())
    })
}

/// `setMicrophoneVolume(volume)`
fn set_microphone_volume(args: &Value) -> Result<Value, String> {
    if let Some(microphone) = &state().microphone {
        microphone.volume.store(volume(&args[0]).to_bits(), Ordering::Relaxed);
    }
    Ok(true.into())
}

/// `stopMicrophone()`
fn stop_microphone(_: &Value) -> Result<Value, String> {
    if let Some(microphone) = state().microphone.take() {
        microphone.stop.store(true, Ordering::Relaxed);
    }
    Ok(true.into())
}

pub fn register() {
    use super::natives::register;

    // Off means silent, whatever became of the plugin.
    crate::api::settings_model::on_change(|key| {
        if key == "plugins.SoundPad.enabled" && !crate::api::settings_model::get_or(key, false) {
            let _ = stop_sound(&Value::Null);
            let _ = stop_microphone(&Value::Null);
        }
    });
    register("audioDevices", audio_devices);
    register("addSound", add_sound);
    register("removeSound", remove_sound);
    register("playSoundOn", play_sound);
    register("stopSoundOn", stop_sound);
    register("passMicrophone", pass_microphone);
    register("setMicrophoneVolume", set_microphone_volume);
    register("stopMicrophone", stop_microphone);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn structures_have_the_sizes_windows_expects() {
        assert_eq!(size_of::<Format>(), 18);
        assert_eq!(size_of::<Header>(), 48);
        assert_eq!(size_of::<OutCaps>(), 84);
        assert_eq!(size_of::<InCaps>(), 80);
    }

    #[test]
    fn devices_are_listed_with_an_id_each() {
        // Only asks which devices there are. None is opened.
        for output in [true, false] {
            for (device, name, id) in devices(output) {
                assert!(!name.is_empty() && !id.is_empty());
                assert_eq!(find(output, &id), Ok(device));
            }
        }
        assert_eq!(find(true, "default"), Ok(MAPPER));
        assert!(find(true, "{0.0.0.00000000}.{none}").is_err());
    }

    #[test]
    fn a_wav_becomes_quieter_stereo() {
        let mut wav = vec![0; 44];
        wav[22] = 3;
        wav[24..28].copy_from_slice(&44_100u32.to_le_bytes());
        for sample in [0.5f32, -1.0, 0.25, 2.0, 0.0, 0.25] {
            wav.extend(sample.to_le_bytes());
        }
        let (rate, channels, data) = samples(&wav, 0.5).unwrap();
        assert_eq!((rate, channels), (44_100, 2));
        assert_eq!(data, [8191, -16383, 32767, 0]);
        assert!(samples(&wav[..44], 1.0).is_none());
        assert!(samples(&[], 1.0).is_none());
    }
}
