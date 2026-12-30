// @ts-nocheck
/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

const ErrorBoundary = ({ children }) => children;
ErrorBoundary.wrap = component => component;
export default ErrorBoundary;
