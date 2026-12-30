// Minimal ZIP container support for project packages.
//
// Writing: entries are "stored" (no compression). Packages are mostly
// already-compressed media (mp4, mp3, png), so deflating them again costs
// time and saves almost nothing.
//
// Reading: stored and deflate entries are both accepted, so a package that
// a user unpacked and re-zipped with an ordinary archive tool still opens.
// Deflate uses the platform DecompressionStream ("deflate-raw"). Entries
// are read lazily through Blob.slice, so opening a large package never
// loads every media file into memory at once.
//
// Not supported, on purpose: ZIP64 (entries or archives over 4 GiB),
// encryption, multi-disk archives. Those are rejected with ZipError.

export type ZipErrorCode =
  | "not-a-zip"
  | "unsupported"
  | "corrupt"
  | "too-large";

export class ZipError extends Error {
  readonly code: ZipErrorCode;

  constructor(code: ZipErrorCode, message: string) {
    super(message);
    this.name = "ZipError";
    this.code = code;
  }
}

export interface ZipInputEntry {
  name: string;
  data: Blob;
}

export interface ZipEntry {
  name: string;
  size: number;
  read(): Promise<Blob>;
}

const LOCAL_HEADER_SIGNATURE = 0x04034b50;
const CENTRAL_HEADER_SIGNATURE = 0x02014b50;
const END_OF_CENTRAL_DIR_SIGNATURE = 0x06054b50;
const LOCAL_HEADER_SIZE = 30;
const CENTRAL_HEADER_SIZE = 46;
const END_OF_CENTRAL_DIR_SIZE = 22;
const MAX_COMMENT_SIZE = 0xffff;
const MAX_UINT32 = 0xffffffff;
const MAX_ENTRIES = 0xffff;
const FLAG_UTF8_NAMES = 0x0800;
const FLAG_ENCRYPTED = 0x0001;
const METHOD_STORED = 0;
const METHOD_DEFLATE = 8;

// 1980-01-01 00:00, the earliest DOS date. A fixed timestamp keeps
// packages byte-identical for identical input.
const DOS_TIME = 0;
const DOS_DATE = (0 << 9) | (1 << 5) | 1;

let crcTable: Uint32Array | null = null;

function getCrcTable(): Uint32Array {
  if (crcTable) return crcTable;
  const table = new Uint32Array(256);
  for (let n = 0; n < 256; n++) {
    let c = n;
    for (let k = 0; k < 8; k++) {
      c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
    }
    table[n] = c >>> 0;
  }
  crcTable = table;
  return table;
}

function updateCrc(crc: number, bytes: Uint8Array): number {
  const table = getCrcTable();
  let c = crc;
  for (let i = 0; i < bytes.length; i++) {
    c = table[(c ^ bytes[i]) & 0xff] ^ (c >>> 8);
  }
  return c;
}

export async function crc32OfBlob(blob: Blob): Promise<number> {
  let crc = 0xffffffff;
  const reader = blob.stream().getReader();
  for (;;) {
    const { done, value } = await reader.read();
    if (done) break;
    crc = updateCrc(crc, value);
  }
  return (crc ^ 0xffffffff) >>> 0;
}

export async function writeStoredZip(entries: ZipInputEntry[]): Promise<Blob> {
  if (entries.length > MAX_ENTRIES) {
    throw new ZipError("too-large", "Too many files for one package");
  }

  const encoder = new TextEncoder();
  const parts: BlobPart[] = [];
  const central: Uint8Array[] = [];
  const seen = new Set<string>();
  let offset = 0;

  for (const entry of entries) {
    if (seen.has(entry.name)) {
      throw new ZipError("corrupt", `Duplicate file name: ${entry.name}`);
    }
    seen.add(entry.name);

    const name = encoder.encode(entry.name);
    const size = entry.data.size;
    if (size > MAX_UINT32 || offset > MAX_UINT32) {
      throw new ZipError("too-large", "Package is larger than 4 GiB");
    }
    const crc = await crc32OfBlob(entry.data);

    const local = new Uint8Array(LOCAL_HEADER_SIZE + name.length);
    const lv = new DataView(local.buffer);
    lv.setUint32(0, LOCAL_HEADER_SIGNATURE, true);
    lv.setUint16(4, 20, true);
    lv.setUint16(6, FLAG_UTF8_NAMES, true);
    lv.setUint16(8, METHOD_STORED, true);
    lv.setUint16(10, DOS_TIME, true);
    lv.setUint16(12, DOS_DATE, true);
    lv.setUint32(14, crc, true);
    lv.setUint32(18, size, true);
    lv.setUint32(22, size, true);
    lv.setUint16(26, name.length, true);
    lv.setUint16(28, 0, true);
    local.set(name, LOCAL_HEADER_SIZE);

    const header = new Uint8Array(CENTRAL_HEADER_SIZE + name.length);
    const cv = new DataView(header.buffer);
    cv.setUint32(0, CENTRAL_HEADER_SIGNATURE, true);
    cv.setUint16(4, 20, true);
    cv.setUint16(6, 20, true);
    cv.setUint16(8, FLAG_UTF8_NAMES, true);
    cv.setUint16(10, METHOD_STORED, true);
    cv.setUint16(12, DOS_TIME, true);
    cv.setUint16(14, DOS_DATE, true);
    cv.setUint32(16, crc, true);
    cv.setUint32(20, size, true);
    cv.setUint32(24, size, true);
    cv.setUint16(28, name.length, true);
    cv.setUint32(42, offset, true);
    header.set(name, CENTRAL_HEADER_SIZE);

    parts.push(local, entry.data);
    central.push(header);
    offset += local.length + size;
  }

  const centralSize = central.reduce((sum, h) => sum + h.length, 0);
  if (offset + centralSize > MAX_UINT32) {
    throw new ZipError("too-large", "Package is larger than 4 GiB");
  }

  const end = new Uint8Array(END_OF_CENTRAL_DIR_SIZE);
  const ev = new DataView(end.buffer);
  ev.setUint32(0, END_OF_CENTRAL_DIR_SIGNATURE, true);
  ev.setUint16(8, entries.length, true);
  ev.setUint16(10, entries.length, true);
  ev.setUint32(12, centralSize, true);
  ev.setUint32(16, offset, true);

  return new Blob([...parts, ...central, end], { type: "application/zip" });
}

async function readBytes(blob: Blob, start: number, end: number) {
  return new Uint8Array(await blob.slice(start, end).arrayBuffer());
}

export async function readZip(blob: Blob): Promise<Map<string, ZipEntry>> {
  if (blob.size < END_OF_CENTRAL_DIR_SIZE) {
    throw new ZipError("not-a-zip", "File is too small to be a package");
  }

  const tailStart = Math.max(
    0,
    blob.size - END_OF_CENTRAL_DIR_SIZE - MAX_COMMENT_SIZE,
  );
  const tail = await readBytes(blob, tailStart, blob.size);
  const tv = new DataView(tail.buffer);
  let endAt = -1;
  for (let i = tail.length - END_OF_CENTRAL_DIR_SIZE; i >= 0; i--) {
    if (tv.getUint32(i, true) === END_OF_CENTRAL_DIR_SIGNATURE) {
      endAt = i;
      break;
    }
  }
  if (endAt < 0) {
    throw new ZipError("not-a-zip", "File is not a ZIP package");
  }

  const diskNumber = tv.getUint16(endAt + 4, true);
  const entryCount = tv.getUint16(endAt + 10, true);
  const centralSize = tv.getUint32(endAt + 12, true);
  const centralOffset = tv.getUint32(endAt + 16, true);
  if (diskNumber !== 0) {
    throw new ZipError("unsupported", "Multi-part archives are not supported");
  }
  if (entryCount === MAX_ENTRIES || centralOffset === MAX_UINT32) {
    throw new ZipError("unsupported", "ZIP64 archives are not supported");
  }
  if (centralOffset + centralSize > blob.size) {
    throw new ZipError("corrupt", "Package directory is out of bounds");
  }

  const dir = await readBytes(blob, centralOffset, centralOffset + centralSize);
  const dv = new DataView(dir.buffer);
  const decoder = new TextDecoder();
  const entries = new Map<string, ZipEntry>();
  let p = 0;

  for (let i = 0; i < entryCount; i++) {
    if (p + CENTRAL_HEADER_SIZE > dir.length) {
      throw new ZipError("corrupt", "Package directory is truncated");
    }
    if (dv.getUint32(p, true) !== CENTRAL_HEADER_SIGNATURE) {
      throw new ZipError("corrupt", "Package directory is damaged");
    }
    const flags = dv.getUint16(p + 8, true);
    const method = dv.getUint16(p + 10, true);
    const crc = dv.getUint32(p + 16, true);
    const compressedSize = dv.getUint32(p + 20, true);
    const size = dv.getUint32(p + 24, true);
    const nameLength = dv.getUint16(p + 28, true);
    const extraLength = dv.getUint16(p + 30, true);
    const commentLength = dv.getUint16(p + 32, true);
    const localOffset = dv.getUint32(p + 42, true);
    const name = decoder.decode(
      dir.subarray(
        p + CENTRAL_HEADER_SIZE,
        p + CENTRAL_HEADER_SIZE + nameLength,
      ),
    );
    p += CENTRAL_HEADER_SIZE + nameLength + extraLength + commentLength;

    if (name.endsWith("/")) continue; // directory entry
    if (flags & FLAG_ENCRYPTED) {
      throw new ZipError("unsupported", "Encrypted packages are not supported");
    }
    if (method !== METHOD_STORED && method !== METHOD_DEFLATE) {
      throw new ZipError("unsupported", `Unsupported compression in ${name}`);
    }
    if (
      compressedSize === MAX_UINT32 ||
      size === MAX_UINT32 ||
      localOffset === MAX_UINT32
    ) {
      throw new ZipError("unsupported", "ZIP64 entries are not supported");
    }
    if (entries.has(name)) {
      throw new ZipError("corrupt", `Duplicate file name: ${name}`);
    }

    entries.set(name, {
      name,
      size,
      read: () =>
        readEntry({
          blob,
          name,
          method,
          localOffset,
          compressedSize,
          size,
          crc,
        }),
    });
  }

  return entries;
}

async function readEntry({
  blob,
  name,
  method,
  localOffset,
  compressedSize,
  size,
  crc,
}: {
  blob: Blob;
  name: string;
  method: number;
  localOffset: number;
  compressedSize: number;
  size: number;
  crc: number;
}): Promise<Blob> {
  const header = await readBytes(
    blob,
    localOffset,
    localOffset + LOCAL_HEADER_SIZE,
  );
  if (header.length < LOCAL_HEADER_SIZE) {
    throw new ZipError("corrupt", `${name} is truncated`);
  }
  const hv = new DataView(header.buffer);
  if (hv.getUint32(0, true) !== LOCAL_HEADER_SIGNATURE) {
    throw new ZipError("corrupt", `${name} is damaged`);
  }
  const start =
    localOffset +
    LOCAL_HEADER_SIZE +
    hv.getUint16(26, true) +
    hv.getUint16(28, true);
  const end = start + compressedSize;
  if (end > blob.size) {
    throw new ZipError("corrupt", `${name} is truncated`);
  }

  const raw = blob.slice(start, end);
  const data =
    method === METHOD_STORED
      ? raw
      : await new Response(
          raw.stream().pipeThrough(new DecompressionStream("deflate-raw")),
        ).blob();
  if (data.size !== size) {
    throw new ZipError("corrupt", `${name} has the wrong size`);
  }
  // Catches damaged bytes that keep the size intact (bad copies, flipped bits).
  if ((await crc32OfBlob(data)) !== crc) {
    throw new ZipError("corrupt", `${name} is damaged`);
  }
  return data;
}
