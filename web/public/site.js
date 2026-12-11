// Theme, mobile navigation, on-page TOC highlighting, code copy.
(function () {
  "use strict";

  var root = document.documentElement;
  var body = document.body;
  var base = body.dataset.base || "/";

  var stored = null;
  try {
    stored = localStorage.getItem("ncm-theme");
  } catch (error) {
    stored = null;
  }
  var themeMenu = document.querySelector("[data-theme-menu]");
  var themeButtons = themeMenu
    ? themeMenu.querySelectorAll("[data-theme-value]")
    : [];
  var themeChoices = ["auto", "dark", "light"];
  var themeChoice =
    stored && themeChoices.indexOf(stored) !== -1 ? stored : "auto";

  function applyTheme(choice, persist) {
    themeChoice = choice;
    root.dataset.theme = choice;
    themeButtons.forEach(function (button) {
      button.setAttribute(
        "aria-checked",
        button.dataset.themeValue === choice ? "true" : "false"
      );
    });
    if (persist) {
      try {
        localStorage.setItem("ncm-theme", choice);
      } catch (error) {
        /* storage may be unavailable; the choice still works for this page */
      }
    }
  }

  applyTheme(themeChoice, false);

  themeButtons.forEach(function (button) {
    button.addEventListener("click", function () {
      applyTheme(button.dataset.themeValue, true);
      if (themeMenu) {
        themeMenu.open = false;
      }
    });
  });

  if (themeMenu) {
    document.addEventListener("click", function (event) {
      if (themeMenu.open && !themeMenu.contains(event.target)) {
        themeMenu.open = false;
      }
    });
    document.addEventListener("keydown", function (event) {
      if (event.key === "Escape") {
        themeMenu.open = false;
      }
    });
  }

  var sidebar = document.querySelector("[data-sidebar]");
  var menuToggle = document.querySelector("[data-menu-toggle]");
  if (sidebar && menuToggle) {
    menuToggle.addEventListener("click", function () {
      sidebar.classList.toggle("open");
    });
    sidebar.addEventListener("click", function (event) {
      if (event.target.closest("a")) {
        sidebar.classList.remove("open");
      }
    });
  }

  var links = Array.prototype.slice.call(
    document.querySelectorAll(".toc-link")
  );
  var byId = new Map();
  links.forEach(function (link) {
    byId.set(link.getAttribute("href").slice(1), link);
  });
  var observed = document.querySelectorAll(
    ".prose h2[id], .prose h3[id], .api-entry[id], .type-entry[id]"
  );
  if (observed.length > 0 && "IntersectionObserver" in window) {
    var observer = new IntersectionObserver(
      function (entries) {
        entries.forEach(function (entry) {
          if (!entry.isIntersecting) {
            return;
          }
          links.forEach(function (link) {
            link.classList.remove("active");
          });
          var active = byId.get(entry.target.id);
          if (active) {
            active.classList.add("active");
          }
        });
      },
      { rootMargin: "-80px 0px -70% 0px" }
    );
    observed.forEach(function (node) {
      observer.observe(node);
    });
  }
})();
