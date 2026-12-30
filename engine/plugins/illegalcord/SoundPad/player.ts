/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

import { job, toBase64 } from "../_runtime/node";

// Phoenix has no page to play sounds to a chosen device, so the engine does that with Windows' own audio functions.

export interface SoundPadSound {
    id: string;
    name: string;
    size: number;
}

interface Playback {
    soundId: string;
    outputs: number[];
}

const sounds: SoundPadSound[] = [];
const playbacks = new Set<Playback>();
const listeners = new Set<() => void>();
let microphoneRequest: symbol | null = null;

function emitChange() {
    listeners.forEach(listener => listener());
}

function destroyPlayback(playback: Playback) {
    playback.outputs.forEach(output => equicord.native.stopSoundOn!(output));
    playbacks.delete(playback);
    emitChange();
}

/** "equicord:sound-ended" */
export function onEnded({ id, microphone, error }: { id?: number; microphone?: boolean; error?: string | null; }) {
    if (microphone) stopMicrophone();
    else for (const playback of [...playbacks]) if (playback.outputs[0] === id) destroyPlayback(playback);
    return error;
}

export function subscribe(listener: () => void) {
    listeners.add(listener);
    return () => {
        listeners.delete(listener);
    };
}

export function getSounds() {
    return sounds;
}

export function isPlaying(soundId: string) {
    return Array.from(playbacks).some(playback => playback.soundId === soundId);
}

export function isMicrophoneActive() {
    return microphoneRequest != null;
}

export async function startMicrophone(inputDeviceId: string, sinkId: string, volume: number) {
    stopMicrophone();
    const request = microphoneRequest = Symbol();
    emitChange();

    try {
        await job("passMicrophone", inputDeviceId, sinkId, volume / 100);
        return microphoneRequest === request;
    } catch (error) {
        if (microphoneRequest !== request) return false;
        stopMicrophone();
        throw error;
    }
}

export function setMicrophoneVolume(volume: number) {
    equicord.native.setMicrophoneVolume?.(volume / 100);
}

export function stopMicrophone() {
    microphoneRequest = null;
    equicord.native.stopMicrophone?.();
    emitChange();
}

export async function addSound(file: File) {
    const sound = { id: crypto.randomUUID(), name: file.name, size: file.size };
    equicord.native.addSound!(sound.id, toBase64(new Uint8Array(await file.arrayBuffer())));
    sounds.push(sound);
    emitChange();
    return sound;
}

export async function playSound(sound: SoundPadSound, sinkId: string, volume: number, monitorLocally: boolean) {
    const playback: Playback = { soundId: sound.id, outputs: [] };
    playbacks.add(playback);
    emitChange();

    try {
        playback.outputs.push(equicord.native.playSoundOn!(sound.id, sinkId, volume / 100));
        if (monitorLocally && sinkId !== "default") playback.outputs.push(equicord.native.playSoundOn!(sound.id, "default", volume / 100));
    } catch (error) {
        destroyPlayback(playback);
        throw error;
    }
}

export function stopSound(soundId: string) {
    Array.from(playbacks)
        .filter(playback => playback.soundId === soundId)
        .forEach(destroyPlayback);
}

export function removeSound(sound: SoundPadSound) {
    stopSound(sound.id);
    const index = sounds.indexOf(sound);
    if (index !== -1) sounds.splice(index, 1);
    equicord.native.removeSound?.(sound.id);
    emitChange();
}

export function stopAll() {
    Array.from(playbacks).forEach(destroyPlayback);
}

export function dispose() {
    stopMicrophone();
    stopAll();
    sounds.splice(0).forEach(sound => equicord.native.removeSound?.(sound.id));
    listeners.clear();
}
