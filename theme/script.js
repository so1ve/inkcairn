(() => {
// Instant theme toggle
document.getElementById("theme-toggle")?.addEventListener("click", () => {
  const root = document.documentElement;
  root.dataset.theme = root.dataset.theme === "dark" ? "light" : "dark";

  try {
    localStorage.setItem("inkcairn:theme", root.dataset.theme);
  } catch {}
});

// Human-readable calendar dates (keep author's UTC calendar day)
const fullDateFormat = new Intl.DateTimeFormat("en", {
  dateStyle: "medium",
  timeZone: "UTC",
});
for (const time of document.querySelectorAll(".post-date")) {
  const iso = time.dateTime.slice(0, 10);
  if (iso.length === 10) {
    time.textContent = fullDateFormat.format(new Date(iso));
  }
}

const shortDateFormat = new Intl.DateTimeFormat("en", {
  month: "short",
  day: "numeric",
  timeZone: "UTC",
});
for (const time of document.querySelectorAll(".archive-date")) {
  const iso = time.dateTime.slice(0, 10);
  if (iso.length === 10) {
    time.textContent = shortDateFormat.format(new Date(iso));
  }
}

// Live margin TOC active highlight
const tocLinks = [...document.querySelectorAll(".toc-list a[href^='#']")];
if (tocLinks.length) {
  const targets = tocLinks
    .map(link => ({ link, el: document.getElementById(link.getAttribute("href").slice(1)) }))
    .filter(item => item.el);

  let frame = 0;
  const updateActive = () => {
    frame = 0;
    if (!targets.length) return;
    let active = targets[0];
    for (const item of targets) {
      if (item.el.getBoundingClientRect().top <= 120) {
        active = item;
      } else {
        break;
      }
    }
    for (const item of targets) {
      item.link.classList.toggle("is-active", item === active);
    }
  };

  const schedule = () => {
    if (!frame) frame = requestAnimationFrame(updateActive);
  };

  updateActive();
  addEventListener("scroll", schedule, { passive: true });
  addEventListener("resize", schedule, { passive: true });
  addEventListener("hashchange", updateActive);
}

// Code block copy button
for (const button of document.querySelectorAll(".copy-code")) {
  button.addEventListener("click", event => copyCode(button, event.detail > 0));
}

// Opt-in collapsible code blocks
for (const pre of document.querySelectorAll("pre[data-collapsible]")) {
  const button = pre.querySelector(".code-toggle");
  const code = pre.querySelector("code");
  if (!button || !code) continue;

  if (code.scrollHeight <= code.clientHeight + 48) {
    delete pre.dataset.collapsible;
    delete pre.dataset.collapsed;
    continue;
  }

  const sync = collapsed => {
    pre.toggleAttribute("data-collapsed", collapsed);
    button.setAttribute("aria-expanded", String(!collapsed));
    button.textContent = collapsed ? "Show all" : "Collapse";
  };

  sync(true);
  button.hidden = false;
  button.addEventListener("click", () => {
    const collapsed = pre.hasAttribute("data-collapsed");
    sync(!collapsed);
  });
}

async function copyCode(button, releaseFocus) {
  const code = button.parentElement.querySelectorAll(".code-line:not(.diff-del)");
  const text = [...code].map(line => line.textContent).join("\n");

  try {
    await navigator.clipboard.writeText(text);
  } catch {
    return;
  }

  button.dataset.copied = "";
  button.ariaLabel = button.title = "Copied";
  if (releaseFocus) button.blur();

  setTimeout(() => {
    delete button.dataset.copied;
    button.ariaLabel = button.title = "Copy code";
  }, 1200);
}

// Calm MPA View Transitions on post titles
function prepareTransition(url, transition) {
  const path = new URL(url).pathname;
  const title = document.querySelector(".article:not(.standalone) .article-h1")
    ?? [...document.querySelectorAll(".post-title a, .arch-title")].find(a => a.pathname === path);
  if (!title) return;

  title.style.viewTransitionName = "post-title";
  const clear = () => title.style.removeProperty("view-transition-name");
  transition.finished.then(clear, clear);
}

addEventListener("pageswap", event => {
  if (event.viewTransition && event.activation) {
    prepareTransition(event.activation.entry.url, event.viewTransition);
  }
});

addEventListener("pagereveal", event => {
  if (event.viewTransition && navigation.activation?.from) {
    prepareTransition(navigation.activation.from.url, event.viewTransition);
  }
});

// Image lightbox zoom
const lightbox = document.getElementById("image-lightbox");
const lightboxImage = lightbox?.querySelector("img");
let sourceImage;

if (lightbox && lightboxImage) {
  for (const image of document.querySelectorAll(".markdown-body p img")) {
    if (image.closest("a")) continue;
    image.tabIndex = 0;
    image.setAttribute("role", "button");
    image.setAttribute("aria-haspopup", "dialog");

    image.addEventListener("click", event => {
      event.preventDefault();
      openImage(image);
    });

    image.addEventListener("keydown", event => {
      if (event.key !== "Enter" && event.key !== " ") return;
      event.preventDefault();
      openImage(image);
    });
  }

  lightbox.addEventListener("cancel", event => {
    event.preventDefault();
    closeImage();
  });
}

async function transitionImage(update) {
  if (!document.startViewTransition || matchMedia("(prefers-reduced-motion: reduce)").matches) {
    return update();
  }
  const transition = document.startViewTransition(update);
  try {
    await transition.ready;
  } catch (error) {
    if (error.name !== "AbortError" && error.name !== "InvalidStateError") throw error;
    await transition.updateCallbackDone;
  }
}

function openImage(image) {
  sourceImage = image;
  document.addEventListener("click", closeImage, true);
  lightboxImage.src = image.currentSrc;
  lightboxImage.alt = image.alt;
  image.classList.add("image-zoom-transition");
  transitionImage(() => {
    image.classList.remove("image-zoom-transition");
    lightboxImage.classList.add("image-zoom-transition");
    lightbox.showModal();
  });
}

async function closeImage() {
  if (!sourceImage) return;
  document.removeEventListener("click", closeImage, true);
  const image = sourceImage;
  sourceImage = undefined;
  await transitionImage(() => {
    lightbox.close();
    lightboxImage.classList.remove("image-zoom-transition");
    image.classList.add("image-zoom-transition");
  });
  if (image !== sourceImage) image.classList.remove("image-zoom-transition");
}
})();
