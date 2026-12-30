/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

import { Logger } from "@utils/Logger";

import { job } from "../_runtime/node";

// Starting Floe, its dialogs and installing it are the engine's (crates/equicord-loader/src/plugins/floe.rs), as a plugin
// has no processes. It can only be started for paths chosen in those dialogs.

const MAX_OUTPUT_LENGTH = 64 * 1024;
const READY_TIMEOUT_MS = 20_000;
const logger = new Logger("FloeP2PServiceNative");

export interface NativeResult<T> {
    success: boolean;
    data?: T;
    error?: string;
    cancelled?: boolean;
}

export interface FloeCommandResult {
    output: string;
}

export type FloeSessionKind = "send" | "receive";
export type FloeSessionStatus = "starting" | "waiting" | "running" | "completed" | "failed" | "cancelled";

export interface FloeSession {
    id: string;
    kind: FloeSessionKind;
    status: FloeSessionStatus;
    paths: string[];
    outputDir?: string;
    code?: string;
    link?: string;
    output: string;
    error?: string;
    exitCode?: number | null;
    startedAt: number;
    updatedAt: number;
}

interface InternalSession extends FloeSession {
    child: number;
    ended?: boolean;
}

interface ProcessResult {
    code: number | null;
    output: string;
}

const sessions = new Map<string, InternalSession>();
let latestSessionId: string | null = null;
let nextSessionId = 0;

export async function startSendFiles(_: unknown): Promise<NativeResult<FloeSession>> {
    try {
        return await chooseAndStartSend("files");
    } catch (error) {
        return fail(error instanceof Error ? error.message : "Could not start Floe send.");
    }
}

export async function startSendFolder(_: unknown): Promise<NativeResult<FloeSession>> {
    try {
        return await chooseAndStartSend("folder");
    } catch (error) {
        return fail(error instanceof Error ? error.message : "Could not start Floe send.");
    }
}

export async function chooseReceiveDirectory(_: unknown): Promise<NativeResult<string>> {
    try {
        const [outputDir] = await job("floePick", "receive") ?? [];

        if (!outputDir) return { success: false, cancelled: true };

        return { success: true, data: outputDir };
    } catch {
        return fail("Could not choose the download folder.");
    }
}

export async function startReceive(_: unknown, locator: unknown, outputDir: unknown): Promise<NativeResult<FloeSession>> {
    try {
        const cleanLocator = validateLocator(locator);
        if (!cleanLocator) return { success: false, error: "Enter a valid Floe code or link." };

        const targetDir = typeof outputDir === "string" ? outputDir : "";
        const session = startFloeSession("receive", ["receive", cleanLocator, targetDir], [], targetDir || "Downloads");
        await waitForSessionReady(session);

        return { success: true, data: toPublicSession(session) };
    } catch (error) {
        return fail(error instanceof Error ? error.message : "Could not start Floe receive.");
    }
}

export async function getLatestSession(_: unknown): Promise<NativeResult<FloeSession>> {
    if (!latestSessionId) return { success: false, error: "No Floe session has been started." };

    const session = sessions.get(latestSessionId);
    if (!session) return { success: false, error: "The last Floe session is no longer available." };

    return { success: true, data: toPublicSession(session) };
}

export async function cancelLatestSession(_: unknown): Promise<NativeResult<FloeSession>> {
    if (!latestSessionId) return { success: false, error: "No Floe session is running." };

    const session = sessions.get(latestSessionId);
    if (!session) return { success: false, error: "No Floe session is running." };

    cancelSession(session);
    return { success: true, data: toPublicSession(session) };
}

export async function cancelAllSessions(_: unknown): Promise<NativeResult<FloeSession[]>> {
    const runningSessions = Array.from(sessions.values()).filter(isSessionAlive);
    for (const session of runningSessions) cancelSession(session);

    return { success: true, data: runningSessions.map(toPublicSession) };
}

export async function installFloe(_: unknown): Promise<NativeResult<FloeCommandResult>> {
    try {
        const result = await job("floeInstall", false) as ProcessResult;

        return resultToNativeResult(result, "Could not install Floe.");
    } catch (error) {
        return fail(error instanceof Error ? error.message : "Could not install Floe.");
    }
}

export async function updateFloe(_: unknown): Promise<NativeResult<FloeCommandResult>> {
    try {
        const result = await job("floeInstall", true) as ProcessResult;

        return resultToNativeResult(result, "Could not update Floe.");
    } catch (error) {
        return fail(error instanceof Error ? error.message : "Could not update Floe.");
    }
}

export async function checkFloeUpdate(_: unknown): Promise<NativeResult<FloeCommandResult>> {
    try {
        const result = await job("floeRun", "check") as ProcessResult;

        return resultToNativeResult(result, "Could not check Floe updates.");
    } catch (error) {
        return fail(error instanceof Error ? error.message : "Could not check Floe updates.");
    }
}

export async function getFloeVersion(_: unknown): Promise<NativeResult<FloeCommandResult>> {
    try {
        const result = await job("floeRun", "version") as ProcessResult;

        return resultToNativeResult(result, "Could not read the Floe version.");
    } catch (error) {
        return fail(error instanceof Error ? error.message : "Could not read the Floe version.");
    }
}

async function chooseAndStartSend(kind: "files" | "folder"): Promise<NativeResult<FloeSession>> {
    const paths: string[] = await job("floePick", kind) ?? [];
    logger.info("Floe send picker closed.", { kind, cancelled: !paths.length });
    if (paths.length === 0) return { success: false, cancelled: true };

    const session = startFloeSession("send", ["send", paths], paths);
    await waitForSessionReady(session);

    if (session.status === "failed") {
        return { success: false, error: session.error ?? "Could not start Floe send.", data: toPublicSession(session) };
    }

    return { success: true, data: toPublicSession(session) };
}

function startFloeSession(kind: FloeSessionKind, args: unknown[], paths: string[], outputDir?: string): InternalSession {
    const id = `${Date.now().toString(36)}-${nextSessionId++}`;
    logger.info("Starting Floe session.", { id, kind });

    const child: number = (equicord.native as any).floeStart(...args);
    const session: InternalSession = {
        id,
        kind,
        status: "starting",
        paths,
        outputDir,
        output: "",
        child,
        startedAt: Date.now(),
        updatedAt: Date.now()
    };

    sessions.set(id, session);
    latestSessionId = id;

    const interval = setInterval(() => {
        let now: { output: string; done: boolean; code: number | null; };
        try {
            now = (equicord.native as any).floeOutput(child);
        } catch {
            session.ended = true;
            return clearInterval(interval);
        }
        if (now.output !== session.output) readOutput(session, now.output);
        if (!now.done) return;

        clearInterval(interval);
        (equicord.native as any).floeStop(child);
        closeSession(session, now.code);
    }, 200);

    return session;
}

function closeSession(session: InternalSession, code: number | null): void {
    const { id, kind } = session;
    logger.info("Floe process closed.", { id, kind, code, status: session.status });
    session.ended = true;
    session.exitCode = code;
    session.updatedAt = Date.now();

    if (session.status === "cancelled") return;
    if (session.status === "failed" && session.error) return;
    if (code === 0) {
        setSessionStatus(session, "completed", "Process exited with code 0.");
        return;
    }

    session.error = getFloeError(session.output, code);
    setSessionStatus(session, "failed", session.error);
    logger.warn("Floe session failed.", { id, kind, code });
}

function waitForSessionReady(session: InternalSession): Promise<void> {
    return new Promise(resolve => {
        const interval = setInterval(() => {
            if (session.code || session.link || session.status === "waiting" || session.status === "running" || !isSessionAlive(session)) {
                clearInterval(interval);
                clearTimeout(timeout);
                resolve();
            }
        }, 200);

        const timeout = setTimeout(() => {
            clearInterval(interval);
            resolve();
        }, READY_TIMEOUT_MS);
    });
}

function readOutput(session: InternalSession, output: string): void {
    session.output = output.slice(-MAX_OUTPUT_LENGTH);
    session.updatedAt = Date.now();

    const code = session.output.match(/(?:^|\n)\s*Code\s+([^\s]+)/);
    const link = session.output.match(/(?:^|\n)\s*Link\s+(https:\/\/floe\.one[^\s]+)/);
    if (code) session.code = code[1];
    if (link) session.link = link[1];

    if (/Waiting for peer/i.test(session.output)) setSessionStatus(session, "waiting", "Floe is waiting for a peer.");
    if (/Connected/i.test(session.output)) setSessionStatus(session, "running", "Floe connected to a peer.");
    if (/(?:^|\n)\s*Sent\s+/i.test(session.output) || /(?:^|\n)\s*Received\s+/i.test(session.output)) setSessionStatus(session, "completed", "Floe reported transfer completion.");
}

function cancelSession(session: InternalSession): void {
    if (!isSessionAlive(session)) return;

    logger.info("Cancelling Floe session.", { id: session.id, kind: session.kind });
    setSessionStatus(session, "cancelled", "Session cancelled by plugin.");
    session.updatedAt = Date.now();
    (equicord.native as any).floeStop(session.child);
}

function setSessionStatus(session: InternalSession, status: FloeSessionStatus, detail: string): void {
    if (session.status === status) return;

    logger.info("Floe session status changed.", { id: session.id, kind: session.kind, from: session.status, to: status, detail });
    session.status = status;
}

function isSessionAlive(session: InternalSession): boolean {
    return !session.ended && session.status !== "failed" && session.status !== "completed" && session.status !== "cancelled";
}

function toPublicSession(session: InternalSession): FloeSession {
    return {
        id: session.id,
        kind: session.kind,
        status: session.status,
        paths: session.paths,
        outputDir: session.outputDir,
        code: session.code,
        link: session.link,
        output: session.output,
        error: session.error,
        exitCode: session.exitCode,
        startedAt: session.startedAt,
        updatedAt: session.updatedAt
    };
}

function validateLocator(value: unknown): string | null {
    if (typeof value !== "string") return null;

    const locator = value.trim();
    if (!locator || locator.length > 2048 || /[\x00\r\n]/.test(locator)) return null;

    return locator;
}

function resultToNativeResult(result: ProcessResult, fallbackError: string): NativeResult<FloeCommandResult> {
    if (result.code === 0) return { success: true, data: { output: result.output || "Done." } };

    return {
        success: false,
        error: getLastOutputLine(result.output) || fallbackError,
        data: { output: result.output }
    };
}

function fail<T>(error: string): NativeResult<T> {
    return { success: false, error };
}

function getLastOutputLine(output: string): string {
    return output.split(/\r?\n/).map(line => line.trim()).filter(Boolean).at(-1) ?? "";
}

function getFloeError(output: string, code: number | null): string {
    const errorLine = output.split(/\r?\n/).map(line => line.trim()).find(line => line.startsWith("Error:"));
    if (errorLine) return errorLine;

    return getLastOutputLine(output) || `Floe exited before the transfer completed. Exit code: ${code ?? "unknown"}.`;
}
