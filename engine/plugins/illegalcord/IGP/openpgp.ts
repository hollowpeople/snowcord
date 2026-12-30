/*
 * Vencord, a Discord client mod
 * Copyright (c) 2025 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

import { job } from "../_runtime/node";

// The parts of openpgp.js this plugin calls. The engine does the work, in Rust and off the main thread, because a script
// here would take seconds for one message. Keys stay armored text, and a private key carries the passphrase it opened with.

interface Key {
    armored: string;
    passphrase: string;
    isDecrypted(): boolean;
    getFingerprint(): string;
    getUserIDs(): string[];
}
interface Result { data: string; signatures: { keyID: string; valid: boolean; }[]; }

async function read(armored: string, passphrase: string | null = null): Promise<Key> {
    const { fingerprint, userIDs, locked } = await job("pgpKey", armored, passphrase);
    return {
        armored, passphrase: passphrase ?? "",
        isDecrypted: () => !locked || passphrase !== null,
        getFingerprint: () => fingerprint,
        getUserIDs: () => userIDs
    };
}
const armored = (keys: Key[] = []) => keys.map(key => key.armored);
const result = ({ data, signatures }: Result) => ({
    data,
    signatures: signatures.map(({ keyID, valid }) => {
        const verified = valid ? Promise.resolve(true) : Promise.reject(new Error("The signature does not match a known key."));
        verified.catch(() => { });
        return { keyID: { toHex: () => keyID }, verified };
    })
});

export const generateKey = ({ type, userIDs: [{ name, email }], passphrase }: { type: string; userIDs: { name: string; email: string; }[]; passphrase: string; }) =>
    job("pgpGenerate", name, email, passphrase, type);
export const readKey = ({ armoredKey }: { armoredKey: string; }) => read(armoredKey);
export const readPrivateKey = readKey;
export const decryptKey = ({ privateKey, passphrase }: { privateKey: Key; passphrase: string; }) => read(privateKey.armored, passphrase);

export const createMessage = async ({ text }: { text: string; }) => text;
export const createCleartextMessage = createMessage;
export const readMessage = async ({ armoredMessage }: { armoredMessage: string; }) => armoredMessage;
export async function readCleartextMessage({ cleartextMessage }: { cleartextMessage: string; }) {
    const { data }: Result = await job("pgpVerify", cleartextMessage, []);
    return { armored: cleartextMessage, getText: () => data };
}

export const encrypt = ({ message, encryptionKeys, signingKeys }: { message: string; encryptionKeys: Key[]; signingKeys?: Key[]; }) =>
    job("pgpEncrypt", message, armored(encryptionKeys), signingKeys?.[0].armored ?? null, signingKeys?.[0].passphrase ?? "");
export const decrypt = async ({ message, decryptionKeys: [key], verificationKeys }: { message: string; decryptionKeys: Key[]; verificationKeys?: Key[]; }) =>
    result(await job("pgpDecrypt", message, key.armored, key.passphrase, armored(verificationKeys)));
export const sign = ({ message, signingKeys }: { message: string; signingKeys: Key; }) => job("pgpSign", message, signingKeys.armored, signingKeys.passphrase);
export const verify = async ({ message, verificationKeys }: { message: string | { armored: string; }; verificationKeys: Key[]; }) =>
    result(await job("pgpVerify", typeof message === "string" ? message : message.armored, armored(verificationKeys)));
