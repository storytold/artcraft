// @vitest-environment node
// Node's Blob, DecompressionStream and Response match the browser's; the
// jsdom ones lack the stream APIs the reader relies on.
import { deflateRawSync } from "node:zlib";
import { describe, expect, test } from "vitest";

import { crc32OfBlob, readZip, writeStoredZip, ZipError } from "../zip";

describe("project package ZIP", () => {
  test("round-trips file names and bytes", async () => {
    const bytes = randomBytes(70_000);
    const archive = await writeStoredZip([
      { name: "manifest.json", data: new Blob(['{"a":1}']) },
      { name: "media/clip über ✓.bin", data: new Blob([bytes]) },
    ]);

    const entries = await readZip(archive);

    expect([...entries.keys()].sort()).toEqual(
      ["manifest.json", "media/clip über ✓.bin"].sort(),
    );
    const media = await entries.get("media/clip über ✓.bin")!.read();
    expect(await bytesOf(media)).toEqual(bytes);
    expect(await (await entries.get("manifest.json")!.read()).text()).toBe(
      '{"a":1}',
    );
  });

  test("reads entries that another tool compressed", async () => {
    const text = "the same line again and again\n".repeat(2_000);
    const archive = await deflatedZip(
      "project.json",
      new TextEncoder().encode(text),
    );

    const entries = await readZip(archive);
    const entry = entries.get("project.json")!;

    expect(archive.size).toBeLessThan(text.length);
    expect(await (await entry.read()).text()).toBe(text);
  });

  test("rejects files that are not ZIP archives", async () => {
    await expect(readZip(new Blob([randomBytes(5_000)]))).rejects.toMatchObject(
      {
        code: "not-a-zip",
      },
    );
    await expect(readZip(new Blob(["hello"]))).rejects.toBeInstanceOf(ZipError);
  });

  test("notices a damaged byte that keeps the size intact", async () => {
    const name = "media/1.bin";
    const archive = await writeStoredZip([
      { name, data: new Blob([randomBytes(4_096)]) },
    ]);
    const damaged = await bytesOf(archive);
    // Stored data starts right after the 30-byte local header and the name.
    damaged[30 + new TextEncoder().encode(name).length + 100] ^= 0xff;

    const entries = await readZip(new Blob([damaged]));

    await expect(entries.get(name)!.read()).rejects.toMatchObject({
      code: "corrupt",
    });
  });

  test("refuses encrypted entries", async () => {
    const archive = await bytesOf(
      await writeStoredZip([{ name: "a.txt", data: new Blob(["x"]) }]),
    );
    const central = indexOfSignature(archive, 0x02014b50);
    archive[central + 8] |= 0x01; // general purpose flag: encrypted

    await expect(readZip(new Blob([archive]))).rejects.toMatchObject({
      code: "unsupported",
    });
  });
});

function randomBytes(length: number): Uint8Array {
  const out = new Uint8Array(length);
  for (let i = 0; i < length; i += 65_536) {
    crypto.getRandomValues(out.subarray(i, Math.min(length, i + 65_536)));
  }
  return out;
}

async function bytesOf(blob: Blob): Promise<Uint8Array> {
  return new Uint8Array(await blob.arrayBuffer());
}

function indexOfSignature(bytes: Uint8Array, signature: number): number {
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  for (let i = 0; i + 4 <= bytes.length; i++) {
    if (view.getUint32(i, true) === signature) return i;
  }
  throw new Error("signature not found");
}

// A one-entry archive with a deflate-compressed entry, laid out the way
// common ZIP tools write it.
async function deflatedZip(name: string, data: Uint8Array): Promise<Blob> {
  const nameBytes = new TextEncoder().encode(name);
  const compressed = new Uint8Array(deflateRawSync(data));
  const crc = await crc32OfBlob(new Blob([data]));

  const local = new DataView(new ArrayBuffer(30));
  local.setUint32(0, 0x04034b50, true);
  local.setUint16(4, 20, true);
  local.setUint16(6, 0x0800, true);
  local.setUint16(8, 8, true);
  local.setUint16(12, 0x21, true);
  local.setUint32(14, crc, true);
  local.setUint32(18, compressed.length, true);
  local.setUint32(22, data.length, true);
  local.setUint16(26, nameBytes.length, true);

  const central = new DataView(new ArrayBuffer(46));
  central.setUint32(0, 0x02014b50, true);
  central.setUint16(4, 20, true);
  central.setUint16(6, 20, true);
  central.setUint16(8, 0x0800, true);
  central.setUint16(10, 8, true);
  central.setUint16(14, 0x21, true);
  central.setUint32(16, crc, true);
  central.setUint32(20, compressed.length, true);
  central.setUint32(24, data.length, true);
  central.setUint16(28, nameBytes.length, true);
  central.setUint32(42, 0, true);

  const centralOffset = 30 + nameBytes.length + compressed.length;
  const end = new DataView(new ArrayBuffer(22));
  end.setUint32(0, 0x06054b50, true);
  end.setUint16(8, 1, true);
  end.setUint16(10, 1, true);
  end.setUint32(12, 46 + nameBytes.length, true);
  end.setUint32(16, centralOffset, true);

  return new Blob([local, nameBytes, compressed, central, nameBytes, end]);
}
