export const FPS_PRESETS = [
  { value: String(24_000 / 1_001), label: "23.976 fps" },
  { value: "24", label: "24 fps" },
  { value: "25", label: "25 fps" },
  { value: String(30_000 / 1_001), label: "29.97 fps" },
  { value: "30", label: "30 fps" },
  { value: String(60_000 / 1_001), label: "59.94 fps" },
  { value: "60", label: "60 fps" },
  { value: "120", label: "120 fps" },
] as const;
