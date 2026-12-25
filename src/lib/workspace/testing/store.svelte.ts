/**
 * The modules that store tests run. launch.ts compiles this file and what it
 * imports the way the app build does; tests never import it themselves.
 */
export { AuthSession } from "$lib/auth.svelte";
export { courseLine } from "$lib/components/course/courses.svelte";
export { updates } from "$lib/updates/updates.svelte";
export { DashboardSource } from "../source.svelte";
export { tray } from "../tray.svelte";
export { Workspace } from "../workspace.svelte";

/** Runs the effects that `setup` starts, as a page on screen does. */
export const mount = (setup: () => void) => $effect.root(setup);
