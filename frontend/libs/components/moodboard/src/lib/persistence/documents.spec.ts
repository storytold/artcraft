import { describe, expect, it } from "vitest";
import type { Board } from "../boards/boardTypes";
import type { ImageNode, GroupNode } from "../canvas/types";
import {
  applyResolvedMediaUrls,
  collectUnresolvedMediaTokens,
  deserializeMoodboardDocument,
  serializeMoodboardDocument,
  EMPTY_CANVAS_DOCUMENT,
  UNRESOLVED_MEDIA_SRC,
  type MoodboardCanvasDocument,
} from "./documents";

describe("moodboard document serialization", () => {
  it("round-trips board, canvas nodes, and viewport through JSON", () => {
    const document = serializeMoodboardDocument({
      board: buildBoard(),
      canvas: buildCanvas(),
    });
    const restored = deserializeMoodboardDocument(JSON.stringify(document));

    expect(restored).not.toBeNull();
    expect(restored?.board.name).toBe("Concept wall");
    expect(restored?.board.items["item-remote"]).toBeDefined();
    expect(restored?.canvas.viewport).toEqual({
      zoom: 1.75,
      pan: { x: -120, y: 40 },
    });
    expect(restored?.canvas.gridSpacing).toBe(24);
    expect(restored?.canvas.snapEnabled).toBe(false);
    expect(restored?.canvas.rootOrder).toContain("node-remote");
  });

  it("drops tokenless blob items and keeps tokened ones with cleared src", () => {
    const document = serializeMoodboardDocument({
      board: buildBoard(),
      canvas: buildCanvas(),
    });

    // Board: blob item without token dropped; with token kept as src "".
    expect(document.board.items["item-blob-untokened"]).toBeUndefined();
    expect(document.board.itemOrder).not.toContain("item-blob-untokened");
    const keptItem = document.board.items["item-blob-tokened"];
    expect(keptItem).toBeDefined();
    expect((keptItem as { src: string }).src).toBe("");

    // Canvas: same rules, plus group membership pruning.
    expect(document.canvas.nodes["node-blob-untokened"]).toBeUndefined();
    expect(document.canvas.rootOrder).not.toContain("node-blob-untokened");
    const keptNode = document.canvas.nodes["node-blob-tokened"] as ImageNode;
    expect(keptNode.src).toBe("");
    const group = document.canvas.nodes["node-group"] as GroupNode;
    expect(group.childIds).toEqual(["node-remote"]);
  });

  it("collects and re-applies unresolved media tokens", () => {
    const document = serializeMoodboardDocument({
      board: buildBoard(),
      canvas: buildCanvas(),
    });

    const tokens = collectUnresolvedMediaTokens(document);
    expect(tokens.sort()).toEqual(["m_board1", "m_canvas1"]);

    const patched = applyResolvedMediaUrls(document, {
      m_board1: "https://cdn/board1.png",
      m_canvas1: "https://cdn/canvas1.png",
    });
    expect(
      (patched.board.items["item-blob-tokened"] as { src: string }).src,
    ).toBe("https://cdn/board1.png");
    expect((patched.canvas.nodes["node-blob-tokened"] as ImageNode).src).toBe(
      "https://cdn/canvas1.png",
    );
  });

  it("rejects malformed payloads", () => {
    expect(deserializeMoodboardDocument("not json")).toBeNull();
    expect(deserializeMoodboardDocument("42")).toBeNull();
    expect(deserializeMoodboardDocument("{}")).toBeNull();
  });

  it("drops stored link and media URLs that are not http(s)", () => {
    const crafted = {
      version: 1,
      board: {
        name: "Crafted",
        itemOrder: ["link-evil", "link-ok", "image-evil"],
        items: {
          "link-evil": {
            id: "link-evil",
            kind: "link",
            sectionId: null,
            createdAt: 1,
            tags: [],
            aspect: 0.92,
            rating: 0,
            url: "javascript:alert(document.cookie)",
            title: "Evil",
            description: "",
            image: "javascript:alert(1)",
          },
          "link-ok": {
            id: "link-ok",
            kind: "link",
            sectionId: null,
            createdAt: 2,
            tags: [],
            aspect: 0.92,
            rating: 0,
            url: "https://example.com/page",
            title: "Ok",
            description: "",
            image: "https://cdn.example.com/thumb.png",
          },
          "image-evil": {
            id: "image-evil",
            kind: "image",
            sectionId: null,
            createdAt: 3,
            tags: [],
            aspect: 1,
            rating: 0,
            src: "javascript:alert(2)",
            mediaId: "m_token",
            naturalW: 10,
            naturalH: 10,
            caption: "",
          },
          "image-inline": {
            id: "image-inline",
            kind: "image",
            sectionId: null,
            createdAt: 4,
            tags: [],
            aspect: 1,
            rating: 0,
            src: "data:image/png;base64,AAAA",
            mediaId: null,
            naturalW: 10,
            naturalH: 10,
            caption: "",
          },
        },
        sections: [],
      },
      canvas: {
        nodes: {
          "node-evil": {
            id: "node-evil",
            parentId: null,
            x: 0,
            y: 0,
            width: 10,
            height: 10,
            rotation: 0,
            zIndex: 0,
            kind: "image",
            src: "data:text/html,<script>alert(1)</script>",
            mediaId: "m_node",
            naturalW: 10,
            naturalH: 10,
          },
          "node-inline": {
            id: "node-inline",
            parentId: null,
            x: 0,
            y: 0,
            width: 10,
            height: 10,
            rotation: 0,
            zIndex: 0,
            kind: "image",
            src: "data:image/png;base64,AAAA",
            mediaId: null,
            naturalW: 10,
            naturalH: 10,
          },
          "node-group": {
            id: "node-group",
            parentId: null,
            x: 0,
            y: 0,
            width: 10,
            height: 10,
            rotation: 0,
            zIndex: 0,
            kind: "group",
            childIds: ["node-evil"],
          },
        },
        rootOrder: ["node-evil", "node-group"],
        viewport: { zoom: 1, pan: { x: 0, y: 0 } },
        canvasSize: { width: 800, height: 600 },
        gridSpacing: 32,
        snapEnabled: true,
      },
    };

    const restored = deserializeMoodboardDocument(JSON.stringify(crafted));

    expect(restored?.board.items["link-evil"]).toBeUndefined();
    expect(restored?.board.itemOrder).not.toContain("link-evil");
    expect(restored?.board.items["link-ok"]).toBeDefined();
    expect(
      (restored?.board.items["image-evil"] as { src: string }).src,
    ).toBe("");
    expect(
      (restored?.board.items["image-inline"] as { src: string }).src,
    ).toBe("data:image/png;base64,AAAA");
    const evilNode = restored?.canvas.nodes["node-evil"] as ImageNode;
    expect(evilNode.src).toBe("");
    const inlineNode = restored?.canvas.nodes["node-inline"] as ImageNode;
    expect(inlineNode.src).toBe("data:image/png;base64,AAAA");
    expect(restored?.canvas.rootOrder).toContain("node-evil");
  });

  it("rebuilds item maps without relying on the prototype chain", () => {
    const raw =
      '{"version":1,"board":{"name":"p","itemOrder":["constructor","__proto__"],"items":{"constructor":{"id":"constructor","kind":"link","url":"javascript:alert(1)"},"__proto__":{"id":"__proto__","kind":"text","sectionId":null,"createdAt":1,"tags":[],"aspect":0.62,"rating":0,"text":"hi"}},"sections":[]},"canvas":{"nodes":{},"rootOrder":[]}}';
    const restored = deserializeMoodboardDocument(raw);

    expect(restored?.board.itemOrder).toEqual(["__proto__"]);
    expect(Object.keys(restored?.board.items ?? {})).toEqual(["__proto__"]);
    expect(restored?.board.items["constructor"]).toBeUndefined();
  });

  it("drops null canvas entries and prunes their references", () => {
    const raw =
      '{"board":{},"canvas":{"nodes":{"n":null,"g":{"id":"g","kind":"group","childIds":["n"]}},"rootOrder":["n","g"]}}';
    const restored = deserializeMoodboardDocument(raw);

    expect(restored).not.toBeNull();
    expect(restored?.canvas.nodes["n"]).toBeUndefined();
    expect(restored?.canvas.rootOrder).toEqual(["g"]);
    expect((restored?.canvas.nodes["g"] as GroupNode).childIds).toEqual([]);
  });

  it("normalizes containers without a childIds array, with or without dropped nodes", () => {
    const withDropped = deserializeMoodboardDocument(
      '{"board":{},"canvas":{"nodes":{"n":false,"g":{"id":"g","kind":"group"}},"rootOrder":["n","g"]}}',
    );
    expect(withDropped?.canvas.nodes["n"]).toBeUndefined();
    expect(
      (withDropped?.canvas.nodes["g"] as GroupNode).childIds,
    ).toEqual([]);

    const intact = deserializeMoodboardDocument(
      '{"board":{},"canvas":{"nodes":{"g":{"id":"g","kind":"group"}},"rootOrder":["g"]}}',
    );
    expect((intact?.canvas.nodes["g"] as GroupNode).childIds).toEqual([]);
  });

  it("gives unresolved tokens a visible placeholder that stays self-healing", () => {
    const document = serializeMoodboardDocument({
      board: buildBoard(),
      canvas: buildCanvas(),
    });

    // Backend returned nothing for these tokens (media deleted): the item
    // stays visible with the placeholder instead of an invisible tile.
    const patched = applyResolvedMediaUrls(document, {});
    expect(
      (patched.board.items["item-blob-tokened"] as { src: string }).src,
    ).toBe(UNRESOLVED_MEDIA_SRC);
    expect((patched.canvas.nodes["node-blob-tokened"] as ImageNode).src).toBe(
      UNRESOLVED_MEDIA_SRC,
    );

    // The placeholder is never persisted: a re-serialize clears it back to
    // "" so every future load re-attempts resolution (self-healing if the
    // media comes back), and the token stays collectable.
    const reserialized = serializeMoodboardDocument({
      board: {
        ...buildBoard(),
        items: patched.board.items,
        itemOrder: patched.board.itemOrder,
      },
      canvas: { ...buildCanvas(), nodes: patched.canvas.nodes },
    });
    expect(
      (reserialized.board.items["item-blob-tokened"] as { src: string }).src,
    ).toBe("");
    expect(collectUnresolvedMediaTokens(reserialized)).toContain("m_board1");
  });
});

// ---------- fixtures ----------

function buildBoard(): Board {
  return {
    id: "board-1",
    name: "Concept wall",
    createdAt: 1,
    updatedAt: 2,
    itemOrder: ["item-remote", "item-blob-tokened", "item-blob-untokened"],
    items: {
      "item-remote": {
        id: "item-remote",
        kind: "image",
        sectionId: null,
        createdAt: 1,
        tags: [],
        aspect: 1,
        rating: 0,
        src: "https://cdn/remote.png",
        mediaId: "m_remote1",
        naturalW: 100,
        naturalH: 100,
        caption: "",
      },
      "item-blob-tokened": {
        id: "item-blob-tokened",
        kind: "image",
        sectionId: null,
        createdAt: 2,
        tags: [],
        aspect: 1,
        rating: 0,
        src: "blob:https://app/abc",
        mediaId: "m_board1",
        naturalW: 100,
        naturalH: 100,
        caption: "",
      },
      "item-blob-untokened": {
        id: "item-blob-untokened",
        kind: "image",
        sectionId: null,
        createdAt: 3,
        tags: [],
        aspect: 1,
        rating: 0,
        src: "blob:https://app/def",
        mediaId: null,
        naturalW: 100,
        naturalH: 100,
        caption: "",
      },
    },
    sections: [],
    remoteToken: null,
  };
}

function buildCanvas(): MoodboardCanvasDocument {
  const base = {
    parentId: null,
    x: 0,
    y: 0,
    width: 100,
    height: 100,
    rotation: 0,
    zIndex: 0,
  };
  return {
    ...EMPTY_CANVAS_DOCUMENT,
    viewport: { zoom: 1.75, pan: { x: -120, y: 40 } },
    gridSpacing: 24,
    snapEnabled: false,
    rootOrder: [
      "node-remote",
      "node-blob-tokened",
      "node-blob-untokened",
      "node-group",
    ],
    nodes: {
      "node-remote": {
        ...base,
        id: "node-remote",
        kind: "image",
        src: "https://cdn/remote.png",
        mediaId: "m_remote1",
        naturalW: 100,
        naturalH: 100,
      },
      "node-blob-tokened": {
        ...base,
        id: "node-blob-tokened",
        kind: "image",
        src: "blob:https://app/abc",
        mediaId: "m_canvas1",
        naturalW: 100,
        naturalH: 100,
      },
      "node-blob-untokened": {
        ...base,
        id: "node-blob-untokened",
        kind: "image",
        src: "blob:https://app/def",
        mediaId: null,
        naturalW: 100,
        naturalH: 100,
      },
      "node-group": {
        ...base,
        id: "node-group",
        kind: "group",
        childIds: ["node-remote", "node-blob-untokened"],
      },
    },
  };
}
