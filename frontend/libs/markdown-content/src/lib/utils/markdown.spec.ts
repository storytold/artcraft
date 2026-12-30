import { describe, expect, it } from "vitest";
import { markdownToHtml } from "./markdown";

// The schemes a rendered href or src may have. A relative URL resolves to http.
const ALLOWED_PROTOCOLS = ["http:", "https:", "mailto:"];

// Every place where markdown text is written as text.
const TEXT_POSITIONS: Array<[string, (text: string) => string]> = [
  ["a paragraph", (text) => text],
  ["a heading", (text) => `# ${text}`],
  ["a list item", (text) => `- ${text}`],
  ["a blockquote", (text) => `> ${text}`],
  ["a link label", (text) => `[${text}](https://example.com)`],
  ["the invalid YouTube message", (text) => `@youtube(${text})`],
];

// Every place where a URL is written into an attribute.
const URL_POSITIONS: Array<[string, (url: string) => string]> = [
  ["a link", (url) => `[label](${url})`],
  ["an image", (url) => `![alt](${url})`],
  ["a video", (url) => `@video(${url})`],
  ["a looping video", (url) => `@loop_autoplay(${url})`],
];

// Markdown whose "injected" becomes an attribute of its own if a value can
// leave the quotes it was written between.
const ATTRIBUTE_BREAKOUTS: Array<[string, string]> = [
  ["a video URL", '@video(a" injected=".mp4)'],
  ["a looping video URL", '@loop_autoplay(a" injected=".mp4)'],
  ["an image URL", '![alt](a" injected=".png)'],
  ["a link URL", '[label](a" injected=")'],
  [
    "the alt text of an image inside a link",
    "[![alt injected=1 x](a.png)](https://example.com)",
  ],
  [
    "a link that starts inside the alt text of an image",
    "![alt[x](a.png) ](https://example.com/ injected=1 )",
  ],
];

describe("markdownToHtml", () => {
  it.each(TEXT_POSITIONS)(
    "shows a tag written in %s as text",
    (_name, position) => {
      const tag = "<img src=x>";
      const container = render(position(tag));
      expect(container.querySelector("img")).toBeNull();
      expect(container.textContent).toContain(tag);
    },
  );

  it.each(ATTRIBUTE_BREAKOUTS)(
    "keeps %s inside its attribute",
    (_name, markdown) => {
      expect(render(markdown).querySelector("[injected]")).toBeNull();
    },
  );

  it.each(URL_POSITIONS)(
    "gives %s no URL with a scheme other than http, https or mailto",
    (_name, position) => {
      // The second spells the "j" as a character reference.
      for (const url of ["javascript:x", "&#106;avascript:x"]) {
        for (const written of urlsIn(render(position(url)))) {
          const { protocol } = new URL(written, "https://example.com/");
          expect(ALLOWED_PROTOCOLS).toContain(protocol);
        }
      }
    },
  );

  it.each(URL_POSITIONS)(
    "gives %s its absolute or relative URL as written",
    (_name, position) => {
      for (const url of ["https://example.com/a?b=1&c=2", "../faq#top"]) {
        expect(urlsIn(render(position(url)))).toEqual([url]);
      }
    },
  );

  it.each(URL_POSITIONS)(
    "keeps a character reference in the query of %s",
    (_name, position) => {
      const query = "https://example.com/a?b=1";
      for (const reference of ["&amp;", "&#38;", "&#x26;"]) {
        expect(urlsIn(render(position(`${query}${reference}c=2`)))).toEqual([
          `${query}&c=2`,
        ]);
      }
    },
  );

  it("applies an image size only when it is a number or a percentage", () => {
    for (const size of ["300", "50%"]) {
      const image = render(`![alt](a.png|${size})`).querySelector("img");
      expect(image?.getAttribute("width")).toBe(size);
    }
    expect(markdownToHtml('![alt](a.png|1" injected=")')).toBe(
      markdownToHtml("![alt](a.png)"),
    );
  });

  it("keeps a character reference the author wrote", () => {
    expect(render("&mdash; Brandon").textContent).toBe("\u2014 Brandon");
  });
});

// The DOM a browser builds from the rendered HTML.
function render(markdown: string): HTMLElement {
  const container = document.createElement("div");
  container.innerHTML = markdownToHtml(markdown);
  return container;
}

// Every href and src in that DOM.
function urlsIn(container: HTMLElement): string[] {
  return Array.from(
    container.querySelectorAll("[href], [src]"),
    (element) =>
      element.getAttribute("href") ?? element.getAttribute("src") ?? "",
  );
}
