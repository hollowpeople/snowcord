# Phoenix Dev page

Discord 2.0.101989 checks local visibility twice. Snowcord already exposed the settings sidebar entry, but the native Phoenix Dev renderer could still skip its content. A live diagnostic confirmed that native registration completed while Snowcord's overlay was closed.

The local fix locates the renderer by its DESKTOP_PHOENIX_FOLDERS label and identifies the early conditional branch that skips the folder section. It removes that branch in memory. Discord continues to build the page and handle its controls. Account flags and the shared visibility predicate are unchanged.

The locator supports Windows x64. If it cannot identify exactly one branch, it leaves the renderer unchanged. Temporary registration and runtime diagnostics are removed from the fixed build.
