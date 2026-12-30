// @ts-nocheck
const names = { ignoreSelf: 0 };
export default { shouldIgnore(message) { const plain = equicord.PlainSettings.plugins?.MessageLogger ?? {}; void names; const me = equicord.stores.me()?.id; const list = key => String(plain[key] ?? "").split(/[\s,]+/); return plain.ignoreBots && !!message.author?.bot || plain.ignoreSelf && message.author?.id === me || list("ignoreUsers").includes(message.author?.id) || list("ignoreChannels").includes(message.channel_id); } };
