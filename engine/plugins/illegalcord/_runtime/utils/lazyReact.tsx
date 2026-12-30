// @ts-nocheck
/*
 * Vencord, a Discord client mod
 * Copyright (c) 2026 Vendicated and contributors
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

import { makeLazy } from "./lazy";
export const LazyComponent = make => { const get = makeLazy(make); return props => { const Component = get(); return <Component {...props} />; }; };
export const LazyComponentWrapper = LazyComponent, NoopComponent = () => null;
