const chinese = document.documentElement.matches(":lang(zh)");
const dialog = document.querySelector(".search-dialog");
const page = dialog ?? document.querySelector(".search-page");
const input = page.querySelector(".search-input");
const status = page.querySelector(".search-status");
const results = page.querySelector(".search-results");
const more = page.querySelector(".search-more");
const clearButton = page.querySelector(".search-clear");
const trigger = document.querySelector(".search-trigger");
const allResults = dialog?.querySelector(".search-all");
const batchSize = dialog ? 6 : 10;

function openSearch() {
  if (dialog) {
    dialog.showModal();
    void search();
  }
  input.focus();
  input.select();
}

trigger.addEventListener("click", event => {
  if (event.ctrlKey || event.metaKey || event.shiftKey || event.altKey) return;
  event.preventDefault();
  openSearch();
});

document.addEventListener("keydown", event => {
  if (event.key !== "/" || event.ctrlKey || event.metaKey || event.altKey || event.isComposing) return;
  if (event.target.isContentEditable || event.target.matches("input, textarea, select") || document.querySelector("dialog[open]")) return;
  event.preventDefault();
  openSearch();
});

if (dialog) {
  trigger.setAttribute("aria-haspopup", "dialog");
  results.addEventListener("click", event => {
    if (event.target.closest("a")) dialog.close();
  });
  dialog.querySelector(".close-search").addEventListener("click", () => dialog.close());
  dialog.addEventListener("click", event => {
    if (event.target === dialog) dialog.close();
  });
}

const segmenter = new Intl.Segmenter(document.documentElement.lang || undefined, {
  granularity: "word",
});

let catalog;
let engine;
let matches = [];
let shown = 0;
let request = 0;
let debounce;

const words = text =>
  [...segmenter.segment(text)]
    .filter(part => part.isWordLike)
    .map(part => part.segment.toLocaleLowerCase());

async function loadDocuments() {
  const response = await fetch(new URL("./search-index.json", import.meta.url));
  if (!response.ok) throw new Error(`Search index returned ${response.status}`);
  return response.json();
}

async function buildIndex(documents) {
  const { default: MiniSearch } = await import("./minisearch.js");
  const index = new MiniSearch({
    fields: ["title", "categories", "content"],
    processTerm: words,
    searchOptions: {
      prefix: true,
      combineWith: "AND",
      boost: { title: 3, categories: 2 },
    },
  });
  await index.addAllAsync(documents, { chunkSize: 100 });
  return index;
}

const transpositions = term => {
  if (!/^[a-z0-9]{4,}$/i.test(term)) return [term];

  const variants = new Set([term]);
  for (let index = 0; index < term.length - 1; index++) {
    variants.add(
      term.slice(0, index)
      + term[index + 1]
      + term[index]
      + term.slice(index + 2),
    );
  }

  return [...variants];
};

const searchQuery = query => ({
  combineWith: "AND",
  queries: words(query).map(term => ({
    combineWith: "OR",
    queries: transpositions(term),
  })),
});

const excerpt = (entry, match) => {
  const terms = Object.keys(match).sort((left, right) => right.length - left.length);
  const source = entry.content;

  const normalized = source.toLocaleLowerCase();
  const positions = terms
    .map(term => normalized.indexOf(term.toLocaleLowerCase()))
    .filter(position => position >= 0);
  const position = positions.length ? Math.min(...positions) : 0;
  let start = Math.max(0, position - (dialog ? 24 : 60));
  const end = Math.min(source.length, start + (dialog ? 108 : 180));
  const space = source.indexOf(" ", start);
  if (start && space >= 0 && space < position) start = space + 1;

  return {
    text: `${start ? "…" : ""}${source.slice(start, end).trim()}${end < source.length ? "…" : ""}`,
    terms,
  };
};

const highlight = (element, text, terms) => {
  const pattern = terms
    .filter(Boolean)
    .map(term => term.replace(/[.*+?^${}()|[\]\\]/g, "\\$&"))
    .join("|");
  if (!pattern) {
    element.textContent = text;
    return;
  }

  const matcher = new RegExp(pattern, "giu");
  let offset = 0;
  for (const match of text.matchAll(matcher)) {
    element.append(document.createTextNode(text.slice(offset, match.index)));
    const mark = document.createElement("mark");
    mark.textContent = match[0];
    element.append(mark);
    offset = match.index + match[0].length;
  }
  element.append(document.createTextNode(text.slice(offset)));
};

const dates = new Intl.DateTimeFormat(document.documentElement.lang, {
  dateStyle: chinese ? "long" : "medium",
  timeZone: "UTC",
});

function resultItem({ entry, result }) {
  const item = document.createElement("li");
  const link = document.createElement("a");
  link.href = new URL(entry.url, import.meta.url);
  item.append(link);

  const terms = result ? Object.keys(result.match) : [];
  if (result) item.className = "search-result";

  if (entry.published) {
    const time = document.createElement("time");
    time.dateTime = entry.published;
    time.textContent = dates.format(new Date(entry.published));
    link.append(time);
  }

  const title = document.createElement("h2");
  if (entry.breadcrumbs) {
    const breadcrumbs = document.createElement("span");
    breadcrumbs.className = "search-result-breadcrumbs";
    highlight(breadcrumbs, entry.breadcrumbs + " / ", terms);
    title.append(breadcrumbs);
  }
  const label = document.createElement("span");
  highlight(label, entry.title, terms);
  title.append(label);
  link.append(title);
  if (!result) return item;

  const fields = Object.values(result.match).flat();
  const metadata = [
    entry.repost ? (chinese ? "转载" : "Repost") : "",
    !dialog || fields.includes("categories") ? entry.categories : "",
  ].filter(Boolean);
  if (metadata.length) {
    const meta = document.createElement("p");
    meta.className = "search-result-meta";
    for (const part of metadata) {
      const span = document.createElement("span");
      highlight(span, part, terms);
      meta.append(span);
    }
    link.append(meta);
  }

  if ((!dialog || fields.includes("content")) && entry.content) {
    const summary = excerpt(entry, result.match);
    const paragraph = document.createElement("p");
    paragraph.className = "search-result-summary";
    highlight(paragraph, summary.text, summary.terms);
    link.append(paragraph);
  }
  return item;
}

function showMore() {
  const batch = matches.slice(shown, shown + batchSize);
  results.append(...batch.map(resultItem));
  shown += batch.length;
  more.hidden = !!dialog || shown >= matches.length;
}

function findMatches(index, documents, query) {
  let found = index.search(query);
  if (!found.length) found = index.search(query, { fuzzy: 0.2 });
  if (!found.length) {
    const typoQuery = searchQuery(query);
    if (typoQuery.queries.length) found = index.search(typoQuery);
  }
  return found
    .map(result => ({ result, entry: documents[result.id] }))
    // An inherited category matches the post once, not every section in it.
    .filter(({ result, entry }) => !entry.breadcrumbs ||
      Object.values(result.match).some(fields => fields.includes("title") || fields.includes("content")));
}

async function search() {
  clearTimeout(debounce);
  debounce = undefined;
  const current = ++request;
  const query = input.value.trim();
  if (!dialog) {
    const url = new URL(location.href);
    query ? url.searchParams.set("q", query) : url.searchParams.delete("q");
    history.replaceState(null, "", url);
  }
  more.hidden = true;
  if (allResults) allResults.hidden = true;

  if (!catalog || (query && !engine)) {
    status.textContent = chinese
      ? (query ? "正在搜索…" : "正在加载最近文章…")
      : (query ? "Searching…" : "Loading recent posts…");
  }
  try {
    const documents = await (catalog ??= loadDocuments());
    if (current !== request) return;
    const index = query && await (engine ??= buildIndex(documents));
    if (current !== request) return;

    results.replaceChildren();
    if (dialog) results.parentElement.scrollTop = 0;
    if (!query) {
      const recent = documents.filter(entry => !entry.breadcrumbs && entry.published).slice(0, 4);
      results.append(...recent.map(entry => resultItem({ entry })));
      status.textContent = chinese
        ? (recent.length ? "最近文章" : "搜索文章和页面")
        : (recent.length ? "Recent posts" : "Search posts and pages");
      return;
    }

    matches = findMatches(index, documents, query);
    shown = 0;
    showMore();
    const count = matches.length;
    status.textContent = chinese
      ? (count ? `找到 ${count} 条结果` : `没有找到与「${query}」相关的内容`)
      : (count ? (count === 1 ? "1 result" : `${count} results`) : `No results for “${query}”`);
    if (allResults) allResults.hidden = !count;
  } catch {
    if (current !== request) return;
    engine = undefined;
    catalog = undefined;
    results.replaceChildren();
    status.textContent = chinese ? "搜索加载失败，按回车重试。" : "Could not load search. Press Enter to try again.";
  }
}

function scheduleSearch() {
  clearTimeout(debounce);
  request++;
  clearButton.hidden = !input.value;
  if (input.value.trim()) debounce = setTimeout(search, 100);
  else void search();
}

page.querySelector("form").addEventListener("submit", event => {
  if (dialog && catalog && input.value.trim()) return;
  event.preventDefault();
  void search();
});
clearButton.addEventListener("click", () => {
  input.value = "";
  input.focus();
  scheduleSearch();
});
input.addEventListener("input", event => {
  if (!event.isComposing) scheduleSearch();
});
more.addEventListener("click", showMore);

page.addEventListener("keydown", async event => {
  if (event.isComposing || event.ctrlKey || event.metaKey || event.altKey || event.shiftKey) return;
  if (dialog && event.key === "Escape") {
    event.preventDefault();
    dialog.close();
    return;
  }
  if (event.key !== "ArrowDown" && event.key !== "ArrowUp") return;
  if (event.target === input && debounce) {
    event.preventDefault();
    await search();
  }
  const links = [...results.querySelectorAll("a")];
  if (!links.length) return;
  const i = links.indexOf(event.target);
  if (i < 0 && event.target !== input) return;
  event.preventDefault();
  const next = event.key === "ArrowDown" ? i + 1 : (i < 0 ? links.length - 1 : i - 1);
  (links[next] ?? input).focus();
});

if (!dialog) {
  input.value = new URL(location.href).searchParams.get("q") ?? "";
  clearButton.hidden = !input.value;
  void search();
}
