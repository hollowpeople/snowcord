// @ts-nocheck
export { SpotifyStore } from "./stores";
export const settings = { get plain() { return equicord.PlainSettings.plugins?.MusicControls ?? {}; } };
