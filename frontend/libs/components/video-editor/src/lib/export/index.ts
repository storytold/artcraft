import type { FrameRate } from "opencut-wasm";
import type { TCanvasSize } from "../project/types";
import { EXPORT_MIME_TYPES } from "./mime-types";

export const EXPORT_QUALITY_VALUES = [
  "low",
  "medium",
  "high",
  "very_high",
] as const;

export const EXPORT_FORMAT_VALUES = ["mp4", "webm"] as const;

export type ExportFormat = (typeof EXPORT_FORMAT_VALUES)[number];
export type ExportQuality = (typeof EXPORT_QUALITY_VALUES)[number];

export interface ExportOptions {
  format: ExportFormat;
  quality: ExportQuality;
  fps?: FrameRate;
  includeAudio?: boolean;
}

export interface ExportResult {
  success: boolean;
  buffer?: ArrayBuffer;
  error?: string;
  cancelled?: boolean;
}

export interface ExportState {
  isExporting: boolean;
  progress: number;
  result: ExportResult | null;
}

export function getExportMimeType({
  format,
}: {
  format: ExportFormat;
}): string {
  return EXPORT_MIME_TYPES[format];
}

export function getExportFileExtension({
  format,
}: {
  format: ExportFormat;
}): string {
  return `.${format}`;
}

// H.264 encodes only even widths and heights. The canvas takes its size from
// the first clip or from the user, so it can be odd.
export function getExportSize({
  canvasSize,
  format,
}: {
  canvasSize: TCanvasSize;
  format: ExportFormat;
}): TCanvasSize {
  if (format !== "mp4") return canvasSize;

  const toEven = (length: number) => Math.max(2, length - (length % 2));
  return {
    width: toEven(canvasSize.width),
    height: toEven(canvasSize.height),
  };
}

export function downloadBuffer({
  buffer,
  filename,
  mimeType,
}: {
  buffer: ArrayBuffer;
  filename: string;
  mimeType: string;
}): void {
  const blob = new Blob([buffer], { type: mimeType });
  const url = URL.createObjectURL(blob);
  const downloadLink = document.createElement("a");
  downloadLink.href = url;
  downloadLink.download = filename;
  document.body.appendChild(downloadLink);
  downloadLink.click();
  document.body.removeChild(downloadLink);
  URL.revokeObjectURL(url);
}
