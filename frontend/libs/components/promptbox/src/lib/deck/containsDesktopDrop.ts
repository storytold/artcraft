// Wry 0.55 on macOS forwards AppKit points, already in the same units as
// the webview's CSS bounds. Keep the physical-pixel conversion elsewhere.
export function containsDesktopDrop(
  bounds: Pick<DOMRect, "left" | "top" | "right" | "bottom">,
  position: { x: number; y: number },
  platform: "macos" | "windows" | "linux",
  pixelRatio: number,
): boolean {
  const scale = platform === "macos" ? 1 : pixelRatio || 1;
  const x = position.x / scale;
  const y = position.y / scale;
  return (
    x >= bounds.left && x < bounds.right && y >= bounds.top && y < bounds.bottom
  );
}
