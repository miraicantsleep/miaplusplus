import { goto } from "$app/navigation";
import { invoke } from "@tauri-apps/api/core";
import { revealItemInDir } from "@tauri-apps/plugin-opener";
import { SvelteSet } from "svelte/reactivity";
import { toast } from "svelte-sonner";
import { errorMessage } from "$lib/errors";
import { serviceMessage, t } from "$lib/i18n/locale.svelte";
import { android } from "$lib/platform";
import type { Workspace } from "../workspace.svelte";
import type { Material } from "./materials";

/**
 * Opening a material does the same thing wherever it is listed: a Classroom
 * page opens in the reader, a file is saved to Downloads, and anything else
 * opens in the browser.
 */
export type MaterialAction = "read" | "download" | "browse";

type DownloadedMaterial = { path: string; filename: string; bytes: number };

/** Files being saved right now, by material id. */
export const downloading = new SvelteSet<number>();

/** What pressing the material does, or null when it leads nowhere. */
export function materialAction(
  ws: Workspace,
  material: Material,
): MaterialAction | null {
  if (material.kind === "page" && (material.url || ws.demo)) return "read";
  if (!material.url) return null;
  return material.kind === "file" && ws.auth.native && !ws.demo
    ? "download"
    : "browse";
}

/** The material's address: the reader for a page, else its Classroom link. */
export function materialHref(material: Material, courseId: number): string {
  return material.kind === "page"
    ? `/materials/read?course=${courseId}&id=${material.id}`
    : material.url;
}

/**
 * What an `<a>` to the material needs to do what pressing it should, or null
 * when it leads nowhere.
 */
export function materialLink(
  ws: Workspace,
  material: Material,
  courseId: number,
) {
  if (!materialAction(ws, material)) return null;
  return {
    href: materialHref(material, courseId),
    // Pages open inside the app; everything else in the browser.
    ...(material.kind === "page"
      ? {}
      : { target: "_blank", rel: "noopener noreferrer" }),
    "aria-busy": downloading.has(material.id) || undefined,
    onclick: (event: MouseEvent) => openMaterial(ws, material, courseId, event),
  };
}

/** `event` is the click on the material's own link, when there is one. */
export function openMaterial(
  ws: Workspace,
  material: Material,
  courseId: number,
  event: MouseEvent | null,
) {
  const action = materialAction(ws, material);
  if (action === "read") {
    event?.preventDefault();
    void goto(materialHref(material, courseId));
  } else if (action === "download") {
    event?.preventDefault();
    void download(ws, material);
  } else if (action === "browse") ws.openExternal(event, material.url);
}

async function download(ws: Workspace, material: Material) {
  if (downloading.has(material.id)) return;
  downloading.add(material.id);
  try {
    const saved = await invoke<DownloadedMaterial>(
      "classroom_download_material",
      { url: material.url, suggestedName: material.name },
    );
    toast.success(t("Saved {file}", { file: saved.filename }), {
      description: t("Saved to Downloads."),
      // On Android the path is a Downloads entry, opened in another app.
      action: android
        ? { label: t("Open"), onClick: () => void openSaved(saved.path) }
        : {
            label: t("Show in folder"),
            onClick: () => void revealItemInDir(saved.path).catch(() => {}),
          },
    });
  } catch (error) {
    toast.error(
      serviceMessage(
        errorMessage(error, "Could not download file. Open it in Classroom."),
      ),
      {
        action: {
          label: t("Open in Classroom"),
          onClick: () => ws.openExternal(null, material.url),
        },
      },
    );
  } finally {
    downloading.delete(material.id);
  }
}

async function openSaved(uri: string) {
  try {
    await invoke("android_open_download", { uri });
  } catch (error) {
    toast.error(
      serviceMessage(errorMessage(error, "This file cannot be opened.")),
    );
  }
}
