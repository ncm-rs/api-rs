// Theme, mobile navigation, search dialog, on-page TOC highlighting.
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
  if (stored === "light" || stored === "dark") {
    root.dataset.theme = stored;
  }

  var themeToggle = document.querySelector("[data-theme-toggle]");
  if (themeToggle) {
    themeToggle.addEventListener("click", function () {
      var dark =
        root.dataset.theme === "dark" ||
        (root.dataset.theme !== "light" &&
          window.matchMedia("(prefers-color-scheme: dark)").matches);
      root.dataset.theme = dark ? "light" : "dark";
      try {
        localStorage.setItem("ncm-theme", root.dataset.theme);
      } catch (error) {
        /* storage may be unavailable; the toggle still works for this page */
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

  var dialog = document.getElementById("search-dialog");
  var input = document.getElementById("search-input");
  var results = document.getElementById("search-results");
  var index = null;
  var loading = null;

  function loadIndex() {
    if (index) {
      return Promise.resolve(index);
    }
    if (!loading) {
      loading = fetch(base + "search-index.json")
        .then(function (response) {
          return response.ok ? response.json() : [];
        })
        .then(function (entries) {
          index = Array.isArray(entries) ? entries : [];
          return index;
        })
        .catch(function () {
          index = [];
          return index;
        });
    }
    return loading;
  }

  function openSearch() {
    if (!dialog || dialog.open) {
      return;
    }
    dialog.showModal();
    if (input) {
      input.value = "";
      input.focus();
    }
    render("");
    loadIndex().then(function () {
      render(input ? input.value : "");
    });
  }

  function render(query) {
    if (!results) {
      return;
    }
    results.replaceChildren();
    if (!index || index.length === 0) {
      results.appendChild(empty("没有可搜索的条目。"));
      return;
    }
    var needle = query.trim().toLowerCase();
    var matches = index.filter(function (entry) {
      if (!needle) {
        return entry.kind !== "type";
      }
      var haystack = (
        entry.title +
        " " +
        entry.text +
        " " +
        entry.url
      ).toLowerCase();
      return haystack.indexOf(needle) !== -1;
    });
    matches.sort(function (left, right) {
      var leftStarts = left.title.toLowerCase().indexOf(needle) === 0 ? 0 : 1;
      var rightStarts = right.title.toLowerCase().indexOf(needle) === 0 ? 0 : 1;
      return leftStarts - rightStarts;
    });
    if (matches.length === 0) {
      results.appendChild(empty("没有匹配 “" + query + "” 的条目。"));
      return;
    }
    matches.slice(0, 20).forEach(function (entry) {
      var link = document.createElement("a");
      link.className = "search-result";
      link.href = entry.url;

      var kind = document.createElement("span");
      kind.className = "kind";
      kind.textContent = entry.kind;

      var title = document.createElement("span");
      title.className = "title";
      title.textContent = entry.title;

      link.append(kind, title);
      results.appendChild(link);
    });
  }

  function empty(message) {
    var node = document.createElement("p");
    node.className = "search-empty";
    node.textContent = message;
    return node;
  }

  document.querySelectorAll("[data-search-open]").forEach(function (button) {
    button.addEventListener("click", openSearch);
  });

  document.addEventListener("keydown", function (event) {
    var target = event.target;
    var editing =
      target instanceof HTMLElement &&
      (target.tagName === "INPUT" ||
        target.tagName === "TEXTAREA" ||
        target.isContentEditable);
    if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === "k") {
      event.preventDefault();
      openSearch();
    } else if (event.key === "/" && !editing) {
      event.preventDefault();
      openSearch();
    }
  });

  if (dialog) {
    dialog.addEventListener("click", function (event) {
      if (event.target === dialog) {
        dialog.close();
      }
    });
  }

  if (input) {
    input.addEventListener("input", function () {
      render(input.value);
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

  document.querySelectorAll(".prose pre").forEach(function (pre) {
    var button = document.createElement("button");
    button.type = "button";
    button.className = "copy-btn";
    button.textContent = "复制";
    button.addEventListener("click", function () {
      var code = pre.querySelector("code");
      var text = code ? code.innerText : pre.innerText;
      navigator.clipboard.writeText(text).then(
        function () {
          button.textContent = "已复制";
          setTimeout(function () {
            button.textContent = "复制";
          }, 1200);
        },
        function () {
          button.textContent = "失败";
        }
      );
    });
    pre.appendChild(button);
  });
})();
