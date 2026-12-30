/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

import { job } from "../../_runtime/node";

// The engine holds the connection, which only goes to Yandex or to a speaker at an address of the home network.

export interface SocketHandlers {
    onMessage(data: string): void;
    onClose(reason: string): void;
}

export interface SocketOptions {
    rejectUnauthorized?: boolean;
}

export class YnisonSocket {
    private closed = false;

    private constructor(private readonly id: number, private readonly handlers: SocketHandlers) {
        void this.listen();
    }

    static async connect(url: URL, protocols: string[], handlers: SocketHandlers, options: SocketOptions = {}): Promise<YnisonSocket> {
        const port = url.port ? Number(url.port) : 443;
        const id: number = await job("yandexConnect", url.hostname, port, `${url.pathname}${url.search}`, protocols, options.rejectUnauthorized === false);
        return new YnisonSocket(id, handlers);
    }

    get isOpen(): boolean {
        return !this.closed;
    }

    send(data: string): boolean {
        return this.isOpen && equicord.native.yandexSend!(this.id, data);
    }

    close(reason = "Client closed"): void {
        if (this.isOpen) equicord.native.yandexClose!(this.id);
        this.destroy(reason);
    }

    private destroy(reason: string): void {
        if (this.closed) return;
        this.closed = true;
        this.handlers.onClose(reason);
    }

    private async listen(): Promise<void> {
        for (; ;) {
            let next: { message?: string; closed?: string; };
            try {
                next = await job("yandexNext", this.id);
            } catch (error) {
                next = { closed: error instanceof Error ? error.message : String(error) };
            }
            if (next.message === undefined) return this.destroy(next.closed || "Socket closed");
            if (!this.closed) this.handlers.onMessage(next.message);
        }
    }
}
