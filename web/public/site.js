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

  function resolveTheme(choice) {
    if (choice === "light" || choice === "dark") {
      return choice;
    }
    return window.matchMedia("(prefers-color-scheme: dark)").matches
      ? "dark"
      : "light";
  }

  function applyTheme(choice, persist) {
    themeChoice = choice;
    root.dataset.themeChoice = choice;
    root.dataset.theme = resolveTheme(choice);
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

  var scheme = window.matchMedia("(prefers-color-scheme: dark)");
  var onSchemeChange = function () {
    if (themeChoice === "auto") {
      root.dataset.theme = resolveTheme("auto");
    }
  };
  if (scheme.addEventListener) {
    scheme.addEventListener("change", onSchemeChange);
  } else if (scheme.addListener) {
    scheme.addListener(onSchemeChange);
  }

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
  var siteNav = document.querySelector("#site-nav");
  var menuToggle = document.querySelector("[data-menu-toggle]");
  var menu = sidebar || siteNav;

  function closeMenu() {
    [sidebar, siteNav].forEach(function (panel) {
      if (panel) {
        panel.classList.remove("open");
      }
    });
    if (menuToggle) {
      menuToggle.setAttribute("aria-expanded", "false");
    }
  }

  function toggleMenu() {
    var open = !menu.classList.contains("open");
    closeMenu();
    if (open) {
      menu.classList.add("open");
      menuToggle.setAttribute("aria-expanded", "true");
    }
  }

  if (menu && menuToggle) {
    menuToggle.setAttribute("aria-controls", menu.id);
    menuToggle.addEventListener("click", function (event) {
      event.stopPropagation();
      toggleMenu();
    });
    [sidebar, siteNav].forEach(function (panel) {
      if (!panel) {
        return;
      }
      panel.addEventListener("click", function (event) {
        if (event.target.closest("a")) {
          closeMenu();
        }
      });
    });
    document.addEventListener("click", function (event) {
      if (!menu.classList.contains("open")) {
        return;
      }
      if (!menu.contains(event.target) && !menuToggle.contains(event.target)) {
        closeMenu();
      }
    });
    document.addEventListener("keydown", function (event) {
      if (event.key === "Escape") {
        closeMenu();
      }
    });
    if (typeof window.matchMedia === "function") {
      window.matchMedia("(max-width: 860px)").addEventListener("change", function (event) {
        if (!event.matches) {
          closeMenu();
        }
      });
    }
  }

  var searchMount = document.querySelector(".search-mount");
  if (searchMount && menu) {
    searchMount.addEventListener("focusin", closeMenu);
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
