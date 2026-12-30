/*
 * Vencord, a Discord client mod
 * Copyright (c) 2024 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

import { saveFile } from "@utils/web";

import { coverPicture } from "../_runtime/node";
import { File } from "../_runtime/dom";

export const PREVIEW_WIDTH = 1280;
export const PREVIEW_HEIGHT = 720;
const PREVIEW_QUALITY = 0.7;
const THUMB_WIDTH = 384;
const THUMB_HEIGHT = 216;
const THUMB_QUALITY = 0.82;
const UPLOAD_MAX_WIDTH = 512;
const UPLOAD_MAX_HEIGHT = 288;

export const ACCEPTED_TYPES = ["image/png", "image/jpeg", "image/webp"];
const MAX_FILE_SIZE = 8 * 1024 * 1024;

export function isAcceptedFile(file: File): boolean {
    return ACCEPTED_TYPES.includes(file.type) && file.size <= MAX_FILE_SIZE;
}

async function renderCover(source: Blob, width: number, height: number, quality: number): Promise<Blob> {
    return (await coverPicture(source, width, height, quality, false)).blob;
}

export function toPreviewImage(file: Blob): Promise<Blob> {
    return renderCover(file, PREVIEW_WIDTH, PREVIEW_HEIGHT, PREVIEW_QUALITY);
}

export function makeThumbnail(image: Blob): Promise<Blob> {
    return renderCover(image, THUMB_WIDTH, THUMB_HEIGHT, THUMB_QUALITY);
}

export function discordPreviewSize(width: number, height: number) {
    const scale = Math.min(UPLOAD_MAX_WIDTH / width, UPLOAD_MAX_HEIGHT / height);
    return { width: Math.trunc(width * scale), height: Math.trunc(height * scale) };
}

export async function toUploadDataUrl(image: Blob): Promise<string> {
    // 0.92 is what a canvas uses when it is given no quality.
    return `data:image/jpeg;base64,${(await coverPicture(image, UPLOAD_MAX_WIDTH, UPLOAD_MAX_HEIGHT, 0.92, true)).data}`;
}

export function downloadBlob(blob: Blob, fileName: string) {
    saveFile(new File([blob], fileName));
}
