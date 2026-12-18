function stripControlChars(value: string): string {
  let result = "";
  for (let i = 0; i < value.length; i += 1) {
    const code = value.charCodeAt(i);
    if (code >= 0x20 && code !== 0x7f) {
      result += value[i];
    }
  }
  return result;
}

const WINDOWS_RESERVED_STEM_RE =
  /^(con|prn|aux|nul|com[1-9\u00B9\u00B2\u00B3]|lpt[1-9\u00B9\u00B2\u00B3])$/i;

/**
 * Sanitizes an export filename (or project-name stem) into a single safe
 * basename without directory separators, traversal segments, control chars,
 * or Windows-reserved filenames.
 */
export function sanitizeExportFilename(
  rawName: string,
  fallback = "export",
): string {
  let cleaned = stripControlChars(rawName)
    .replace(/[<>:"/\\|?*]/g, "-")
    .replace(/\.{2,}/g, "-")
    .replace(/^[\s.-]+|[\s.]+$/g, "");

  if (!cleaned) {
    cleaned = stripControlChars(fallback)
      .replace(/[<>:"/\\|?*]/g, "-")
      .replace(/\.{2,}/g, "-")
      .replace(/^[\s.-]+|[\s.]+$/g, "");
  }

  if (!cleaned) {
    return "export";
  }

  const stem = cleaned.split(".")[0];
  if (WINDOWS_RESERVED_STEM_RE.test(stem)) {
    cleaned = `_${cleaned}`;
  }

  return cleaned;
}
