// Project packages: one portable file that carries a whole editor
// project — the timeline document plus every media file it uses — so a
// project made in one editor host can be opened in another.
//
// Layout (a ZIP archive, see ./zip.ts):
//
//   manifest.json   { format, version, media: [{ id, path, type, size }] }
//   project.json    the ProjectDocument that ProjectStorageAdapter stores
//   media/<n>.<ext> the original media files
//
// Import never trusts the package: the manifest and document are
// validated, paths are checked, and every media file is handed to the
// host's MediaSourceAdapter.uploadLocalFile exactly like a file the user
// dropped in. Media ids inside the document are then rewritten to the
// handles the host returned, the result is saved as a new project, and it
// is opened through the normal ProjectManager.openProject flow. If any
// step fails, uploaded media is deleted again (deleteHandle) and the saved
// project row is removed, so a failed import leaves nothing behind.

import type { EditorCore } from "../../core";
import type { MediaHandle } from "../../adapters/types";
import type { MediaType } from "../../media/types";
import type { TProject } from "../types";
import type { MediaAssetData } from "../../services/storage/types";
import {
  deserializeProjectDocument,
  mediaAssetToData,
  serializeProjectDocument,
  type ProjectDocument,
} from "../../services/storage/serialization";
import { readZip, writeStoredZip, ZipError, type ZipEntry } from "./zip";

export const PROJECT_PACKAGE_FORMAT = "video-editor-project-package";
export const PROJECT_PACKAGE_VERSION = 1;
export const PROJECT_PACKAGE_EXTENSION = ".zip";

const MANIFEST_PATH = "manifest.json";
const DOCUMENT_PATH = "project.json";
const MEDIA_DIR = "media/";
// JSON parts are small; a cap keeps a hostile package from making the
// importer parse hundreds of megabytes of text.
const MAX_JSON_BYTES = 32 * 1024 * 1024;
const MEDIA_TYPES: readonly MediaType[] = ["video", "image", "audio"];

export interface ProjectPackageMediaEntry {
  id: string;
  path: string;
  type: MediaType;
  size: number;
}

export interface ProjectPackageManifest {
  format: typeof PROJECT_PACKAGE_FORMAT;
  version: number;
  media: ProjectPackageMediaEntry[];
}

export type ProjectPackageErrorCode =
  | "no-project"
  | "not-a-package"
  | "unsupported-version"
  | "invalid"
  | "missing-media"
  | "upload-failed"
  | "open-failed";

export class ProjectPackageError extends Error {
  readonly code: ProjectPackageErrorCode;

  constructor(code: ProjectPackageErrorCode, message: string) {
    super(message);
    this.name = "ProjectPackageError";
    this.code = code;
  }
}

export interface ProjectPackageProgress {
  // Media files handed to the host so far, out of `total`.
  done: number;
  total: number;
}

// ---------------------------------------------------------------- export

export async function exportProjectPackage({
  editor,
}: {
  editor: EditorCore;
}): Promise<{ blob: Blob; filename: string }> {
  const project = editor.project.getActive();
  if (!project) {
    throw new ProjectPackageError("no-project", "No project is open");
  }

  const assets = editor.media.getAssets();
  const document = serializeProjectDocument({
    project,
    media: assets.map(mediaAssetToData),
  });

  const media: ProjectPackageMediaEntry[] = assets.map((asset, index) => ({
    id: asset.id,
    path: `${MEDIA_DIR}${index + 1}${extensionFor(asset.file)}`,
    type: asset.type,
    size: asset.file.size,
  }));
  const manifest: ProjectPackageManifest = {
    format: PROJECT_PACKAGE_FORMAT,
    version: PROJECT_PACKAGE_VERSION,
    media,
  };

  const blob = await writeStoredZip([
    { name: MANIFEST_PATH, data: jsonBlob(manifest) },
    { name: DOCUMENT_PATH, data: jsonBlob(document) },
    ...assets.map((asset, index) => ({
      name: media[index].path,
      data: asset.file as Blob,
    })),
  ]);

  return {
    blob,
    filename: `${safeFileName(project.metadata.name)}${PROJECT_PACKAGE_EXTENSION}`,
  };
}

// ---------------------------------------------------------------- import

export interface ReadProjectPackage {
  manifest: ProjectPackageManifest;
  document: ProjectDocument;
  media: Map<string, { entry: ProjectPackageMediaEntry; file: ZipEntry }>;
}

// Opens and validates a package without touching the editor. Exposed so
// hosts can show what a package contains before importing it.
export async function readProjectPackage(
  file: Blob,
): Promise<ReadProjectPackage> {
  let zip: Map<string, ZipEntry>;
  try {
    zip = await readZip(file);
  } catch (error) {
    if (error instanceof ZipError && error.code === "not-a-zip") {
      throw new ProjectPackageError(
        "not-a-package",
        "This file is not a project package",
      );
    }
    throw new ProjectPackageError(
      "invalid",
      error instanceof Error ? error.message : "The package is damaged",
    );
  }

  const manifestRaw = await readJson(zip, MANIFEST_PATH);
  const manifest = parseManifest(manifestRaw);
  const documentRaw = await readJson(zip, DOCUMENT_PATH);
  if (
    !documentRaw ||
    typeof documentRaw !== "object" ||
    (documentRaw as { version?: unknown }).version !== 1 ||
    !deserializeProjectDocument(documentRaw)
  ) {
    throw new ProjectPackageError(
      "invalid",
      "The project inside the package is not readable",
    );
  }
  const document = documentRaw as ProjectDocument;
  if (!Array.isArray(document.media)) {
    throw new ProjectPackageError("invalid", "The media list is missing");
  }

  const media = new Map<
    string,
    { entry: ProjectPackageMediaEntry; file: ZipEntry }
  >();
  for (const entry of manifest.media) {
    const zipped = zip.get(entry.path);
    if (!zipped) {
      throw new ProjectPackageError(
        "missing-media",
        `A media file is missing from the package: ${entry.path}`,
      );
    }
    media.set(entry.id, { entry, file: zipped });
  }
  for (const asset of document.media) {
    if (!media.has(asset.id)) {
      throw new ProjectPackageError(
        "missing-media",
        `The package has no file for media "${asset.name}"`,
      );
    }
  }

  return { manifest, document, media };
}

export async function importProjectPackage({
  editor,
  file,
  onProgress,
}: {
  editor: EditorCore;
  file: Blob;
  onProgress?: (progress: ProjectPackageProgress) => void;
}): Promise<TProject> {
  const { document, media } = await readProjectPackage(file);
  const { mediaSource, projectStorage } = editor.adapters;

  const uploaded: MediaHandle[] = [];
  const idMap = new Map<string, string>();
  let savedProjectId: string | null = null;
  const total = document.media.length;
  onProgress?.({ done: 0, total });

  try {
    for (const asset of document.media) {
      const packed = media.get(asset.id);
      if (!packed) {
        throw new ProjectPackageError(
          "missing-media",
          `The package has no file for media "${asset.name}"`,
        );
      }
      const blob = await packed.file.read();
      const localFile = new File([blob], asset.name, {
        type: mimeFor({
          names: [asset.name, packed.entry.path],
          type: asset.type,
          blob,
        }),
        lastModified: asset.lastModified || Date.now(),
      });
      let handle: MediaHandle;
      try {
        handle = await mediaSource.uploadLocalFile(localFile);
      } catch (error) {
        throw new ProjectPackageError(
          "upload-failed",
          `Couldn't add "${asset.name}": ${
            error instanceof Error ? error.message : "upload failed"
          }`,
        );
      }
      uploaded.push(handle);
      idMap.set(asset.id, handle.id);
      onProgress?.({ done: uploaded.length, total });
    }

    const imported = remapDocument({ document, idMap });
    const id = crypto.randomUUID();
    const now = new Date().toISOString();
    imported.project.metadata = {
      ...imported.project.metadata,
      id,
      updatedAt: now,
    };

    await projectStorage.saveProject({
      id,
      name: imported.project.metadata.name,
      updatedAt: Date.parse(now),
      data: imported,
    });
    savedProjectId = id;

    const opened = await editor.project.openProject({ id });
    if (!opened) {
      throw new ProjectPackageError(
        "open-failed",
        "The imported project could not be opened",
      );
    }
    return opened;
  } catch (error) {
    await rollback({ editor, uploaded, savedProjectId });
    throw error;
  }
}

async function rollback({
  editor,
  uploaded,
  savedProjectId,
}: {
  editor: EditorCore;
  uploaded: MediaHandle[];
  savedProjectId: string | null;
}): Promise<void> {
  const { mediaSource, projectStorage } = editor.adapters;
  const cleanups: Promise<unknown>[] = uploaded.map((handle) =>
    mediaSource.deleteHandle
      ? mediaSource.deleteHandle(handle)
      : Promise.resolve(),
  );
  if (savedProjectId) {
    cleanups.push(projectStorage.deleteProject(savedProjectId));
  }
  const results = await Promise.allSettled(cleanups);
  for (const result of results) {
    if (result.status === "rejected") {
      console.error("Failed to clean up after a failed import:", result.reason);
    }
  }
}

// Replaces every media id in the document — the media list and each
// timeline element's `mediaId`, wherever it is nested — with the id the
// host returned for the same file. Returns a deep copy.
export function remapDocument({
  document,
  idMap,
}: {
  document: ProjectDocument;
  idMap: Map<string, string>;
}): ProjectDocument {
  const copy = JSON.parse(JSON.stringify(document)) as ProjectDocument;
  const visit = (node: unknown): void => {
    if (Array.isArray(node)) {
      node.forEach(visit);
      return;
    }
    if (!node || typeof node !== "object") return;
    const record = node as Record<string, unknown>;
    for (const [key, value] of Object.entries(record)) {
      if (key === "mediaId" && typeof value === "string") {
        const next = idMap.get(value);
        if (next) record[key] = next;
      } else {
        visit(value);
      }
    }
  };
  visit(copy.project);
  copy.media = copy.media.map((asset: MediaAssetData) => ({
    ...asset,
    id: idMap.get(asset.id) ?? asset.id,
  }));
  return copy;
}

// ---------------------------------------------------------------- helpers

function parseManifest(raw: unknown): ProjectPackageManifest {
  if (!raw || typeof raw !== "object") {
    throw new ProjectPackageError(
      "not-a-package",
      "This file is not a project package",
    );
  }
  const manifest = raw as Partial<ProjectPackageManifest>;
  if (manifest.format !== PROJECT_PACKAGE_FORMAT) {
    throw new ProjectPackageError(
      "not-a-package",
      "This file is not a project package",
    );
  }
  if (
    typeof manifest.version !== "number" ||
    manifest.version > PROJECT_PACKAGE_VERSION ||
    manifest.version < 1
  ) {
    throw new ProjectPackageError(
      "unsupported-version",
      "This package was made by a newer version of the editor",
    );
  }
  if (!Array.isArray(manifest.media)) {
    throw new ProjectPackageError("invalid", "The media list is missing");
  }

  const ids = new Set<string>();
  const paths = new Set<string>();
  for (const entry of manifest.media) {
    if (
      !entry ||
      typeof entry.id !== "string" ||
      typeof entry.path !== "string" ||
      typeof entry.size !== "number" ||
      !MEDIA_TYPES.includes(entry.type)
    ) {
      throw new ProjectPackageError("invalid", "A media entry is malformed");
    }
    if (!isSafeMediaPath(entry.path)) {
      throw new ProjectPackageError(
        "invalid",
        `A media path is not allowed: ${entry.path}`,
      );
    }
    if (ids.has(entry.id) || paths.has(entry.path)) {
      throw new ProjectPackageError("invalid", "A media entry is repeated");
    }
    ids.add(entry.id);
    paths.add(entry.path);
  }
  return manifest as ProjectPackageManifest;
}

// Media must sit directly under media/ with a plain file name: no
// parent-directory steps, no absolute or drive paths, no backslashes.
export function isSafeMediaPath(path: string): boolean {
  if (!path.startsWith(MEDIA_DIR)) return false;
  const name = path.slice(MEDIA_DIR.length);
  return (
    name.length > 0 &&
    name.length <= 255 &&
    !name.includes("/") &&
    !name.includes("\\") &&
    !name.includes(":") &&
    name !== "." &&
    name !== ".."
  );
}

async function readJson(
  zip: Map<string, ZipEntry>,
  path: string,
): Promise<unknown> {
  const entry = zip.get(path);
  if (!entry) {
    throw new ProjectPackageError(
      "not-a-package",
      "This file is not a project package",
    );
  }
  if (entry.size > MAX_JSON_BYTES) {
    throw new ProjectPackageError("invalid", `${path} is too large`);
  }
  try {
    return JSON.parse(await (await entry.read()).text());
  } catch (error) {
    if (error instanceof ProjectPackageError) throw error;
    throw new ProjectPackageError("invalid", `${path} is not readable`);
  }
}

function jsonBlob(value: unknown): Blob {
  return new Blob([JSON.stringify(value)], { type: "application/json" });
}

const MIME_BY_EXTENSION: Record<string, string> = {
  mp4: "video/mp4",
  webm: "video/webm",
  mov: "video/quicktime",
  m4v: "video/x-m4v",
  mp3: "audio/mpeg",
  wav: "audio/wav",
  ogg: "audio/ogg",
  m4a: "audio/mp4",
  aac: "audio/aac",
  flac: "audio/flac",
  png: "image/png",
  jpg: "image/jpeg",
  jpeg: "image/jpeg",
  gif: "image/gif",
  webp: "image/webp",
  svg: "image/svg+xml",
  avif: "image/avif",
};

function extensionOf(name: string): string | null {
  const dot = name.lastIndexOf(".");
  if (dot <= 0 || dot === name.length - 1) return null;
  const ext = name.slice(dot + 1).toLowerCase();
  return /^[a-z0-9]{1,5}$/.test(ext) ? ext : null;
}

function extensionFor(file: File): string {
  const ext = extensionOf(file.name);
  return ext ? `.${ext}` : "";
}

// The ZIP keeps no MIME type, so it is recovered from the original file
// name (or the packed path); hosts and the import pipeline dispatch on
// File.type.
function mimeFor({
  names,
  type,
  blob,
}: {
  names: string[];
  type: MediaType;
  blob: Blob;
}): string {
  for (const name of names) {
    const ext = extensionOf(name);
    if (ext && MIME_BY_EXTENSION[ext]) return MIME_BY_EXTENSION[ext];
  }
  if (blob.type) return blob.type;
  if (type === "video") return "video/mp4";
  if (type === "audio") return "audio/mpeg";
  return "image/png";
}

function safeFileName(name: string): string {
  const cleaned = name
    .replace(/[\\/:*?"<>|\u0000-\u001f]/g, " ")
    .replace(/\s+/g, " ")
    .trim()
    .slice(0, 80);
  return cleaned || "project";
}
