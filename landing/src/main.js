import "./style.css";

const header = document.querySelector(".site-header");
const toggle = document.querySelector(".nav-toggle");
const nav = document.querySelector("#site-nav");

function setNav(open) {
  if (!header || !toggle) return;
  header.dataset.open = String(open);
  toggle.setAttribute("aria-expanded", String(open));
  toggle.setAttribute("aria-label", open ? "Close menu" : "Open menu");
}

toggle?.addEventListener("click", () => {
  setNav(header?.dataset.open !== "true");
});

nav?.addEventListener("click", (event) => {
  if (event.target instanceof Element && event.target.closest("a")) setNav(false);
});

document.addEventListener("keydown", (event) => {
  if (event.key === "Escape") setNav(false);
});

// Lightbox for screenshots.
const dialog = document.querySelector("dialog.lightbox");
if (dialog) {
  const image = dialog.querySelector("img");
  const close = dialog.querySelector("[data-close]");
  document.querySelectorAll(".plate img, .gallery-grid img").forEach((img) => {
    img.classList.add("zoomable");
    img.tabIndex = 0;
    img.setAttribute("role", "button");
    const open = () => {
      if (!(img instanceof HTMLImageElement) || !image) return;
      image.src = img.currentSrc || img.src;
      image.alt = img.alt;
      dialog.showModal();
      close?.focus();
    };
    img.addEventListener("click", open);
    img.addEventListener("keydown", (event) => {
      if (event.key === "Enter" || event.key === " ") {
        event.preventDefault();
        open();
      }
    });
  });
  close?.addEventListener("click", () => dialog.close());
  dialog.addEventListener("click", (event) => {
    if (event.target === dialog) dialog.close();
  });
}

// Current year in the footer.
document.querySelectorAll("[data-year]").forEach((node) => {
  node.textContent = String(new Date().getFullYear());
});
