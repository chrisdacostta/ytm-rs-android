// flowplay · site. Small, dependency-free behaviour: tabs, the Friends showcase,
// galleries, the menu, copy buttons and a direct APK link on Android phones.
(function () {
  "use strict";
  var doc = document.documentElement;
  doc.classList.add("js");

  var APK = "https://github.com/chrisdacostta/ytm-rs-android/releases/latest/download/ytm-rs-android.apk";
  var reduce = window.matchMedia && window.matchMedia("(prefers-reduced-motion: reduce)").matches;

  // On an Android phone, "Baixar grátis" downloads the APK at once. Everywhere else it
  // goes to the install guides, opened on the computer's or TV's tab.
  var ua = navigator.userAgent || "";
  var isAndroid = /Android/i.test(ua);
  var isTv = /Android TV|AFT|BRAVIA|GoogleTV|SmartTV|\bTV\b/i.test(ua);
  if (isAndroid && !isTv) {
    document.querySelectorAll("[data-download]").forEach(function (a) {
      a.href = APK;
      var label = a.querySelector("span");
      if (label && !a.classList.contains("top__cta")) label.textContent = "Baixar grátis para Android";
    });
  }

  // Tabs (WAI-ARIA pattern: arrows, Home and End move between tabs).
  function tabs(root, onChange) {
    var list = root.querySelector('[role="tablist"]');
    var all = Array.prototype.slice.call(list.querySelectorAll('[role="tab"]'));
    function select(tab, focus) {
      all.forEach(function (t) {
        var on = t === tab;
        t.setAttribute("aria-selected", on ? "true" : "false");
        t.tabIndex = on ? 0 : -1;
        var panel = document.getElementById(t.getAttribute("aria-controls"));
        if (panel) panel.hidden = !on;
      });
      if (focus) tab.focus();
      tab.scrollIntoView({ block: "nearest", inline: "nearest", behavior: reduce ? "auto" : "smooth" });
      if (onChange) onChange(tab);
    }
    all.forEach(function (t, i) {
      t.addEventListener("click", function () { select(t, false); });
      t.addEventListener("keydown", function (e) {
        var next = null;
        var vertical = getComputedStyle(list).flexDirection === "column";
        if (e.key === (vertical ? "ArrowDown" : "ArrowRight")) next = all[(i + 1) % all.length];
        else if (e.key === (vertical ? "ArrowUp" : "ArrowLeft")) next = all[(i - 1 + all.length) % all.length];
        else if (e.key === "Home") next = all[0];
        else if (e.key === "End") next = all[all.length - 1];
        if (next) { e.preventDefault(); select(next, true); }
      });
    });
    return { select: select, all: all };
  }

  function swap(img, src, alt) {
    if (img.getAttribute("src") === src) return;
    if (reduce) { img.src = src; img.alt = alt; return; }
    var pre = new Image();
    pre.onload = pre.onerror = function () {
      img.classList.add("is-swapping");
      setTimeout(function () {
        img.src = src; img.alt = alt;
        img.classList.remove("is-swapping");
      }, 200);
    };
    pre.src = src;
  }

  // Friends showcase: each tab swaps the phone's screenshot.
  document.querySelectorAll("[data-show]").forEach(function (root) {
    var img = root.querySelector("[data-show-img]");
    tabs(root, function (tab) { swap(img, tab.dataset.shot, tab.dataset.alt); });
  });

  // Device tabs and install guides.
  var guide = null;
  document.querySelectorAll("[data-tabs]").forEach(function (root) {
    if (root.hasAttribute("data-show")) return;
    var t = tabs(root);
    if (root.hasAttribute("data-install")) guide = t;
  });

  function openGuide(key, scroll) {
    if (!guide) return;
    var tab = guide.all.filter(function (b) { return b.dataset.key === key; })[0];
    if (!tab) return;
    guide.select(tab, false);
    if (scroll) document.getElementById("baixar").scrollIntoView({ behavior: reduce ? "auto" : "smooth" });
  }
  document.querySelectorAll("[data-guide]").forEach(function (a) {
    a.addEventListener("click", function (e) {
      e.preventDefault();
      openGuide(a.dataset.guide, true);
      history.replaceState(null, "", "#instalar-" + a.dataset.guide);
    });
  });
  // Deep links: #instalar-android, #instalar-tv, #instalar-windows.
  function fromHash() {
    var m = /^#instalar-(android|tv|windows)$/.exec(location.hash);
    if (m) openGuide(m[1], true);
    return !!m;
  }
  window.addEventListener("hashchange", fromHash);
  if (fromHash()) { /* opened from the link */ }
  else if (!isAndroid && /Windows/i.test(ua)) openGuide("windows", false);
  else if (isTv) openGuide("tv", false);

  // Galleries: thumbnails swap the big screen.
  document.querySelectorAll("[data-gallery]").forEach(function (g) {
    var img = g.querySelector("[data-gallery-img]");
    var thumbs = g.querySelectorAll(".thumb");
    thumbs.forEach(function (b) {
      b.addEventListener("click", function () {
        thumbs.forEach(function (o) { o.setAttribute("aria-pressed", o === b ? "true" : "false"); });
        swap(img, b.dataset.src, b.dataset.alt);
      });
    });
  });

  // Dark / light pair.
  var pair = document.querySelector("[data-mode-pair]");
  document.querySelectorAll("[data-mode]").forEach(function (b, _, all) {
    b.addEventListener("click", function () {
      all.forEach(function (o) { o.setAttribute("aria-pressed", o === b ? "true" : "false"); });
      if (pair) pair.dataset.modePair = b.dataset.mode;
    });
  });

  // Menu on small screens.
  var menuBtn = document.querySelector(".menu-btn");
  var menu = document.getElementById("menu");
  function closeMenu() {
    menu.classList.remove("is-open");
    menuBtn.setAttribute("aria-expanded", "false");
    menuBtn.setAttribute("aria-label", "Abrir menu");
  }
  if (menuBtn && menu) {
    menuBtn.addEventListener("click", function () {
      var open = !menu.classList.contains("is-open");
      menu.classList.toggle("is-open", open);
      menuBtn.setAttribute("aria-expanded", open ? "true" : "false");
      menuBtn.setAttribute("aria-label", open ? "Fechar menu" : "Abrir menu");
    });
    menu.addEventListener("click", function (e) { if (e.target.closest("a")) closeMenu(); });
    document.addEventListener("keydown", function (e) {
      if (e.key === "Escape" && menu.classList.contains("is-open")) { closeMenu(); menuBtn.focus(); }
    });
  }

  // Header border once the page scrolls.
  var top = document.querySelector(".top");
  function onScroll() { top.classList.toggle("is-scrolled", window.scrollY > 8); }
  window.addEventListener("scroll", onScroll, { passive: true });
  onScroll();

  // Copy buttons.
  document.querySelectorAll("[data-copy]").forEach(function (b) {
    b.addEventListener("click", function () {
      var input = document.getElementById(b.dataset.copy);
      var label = b.querySelector("span");
      function done() {
        b.classList.add("is-done");
        label.textContent = "Copiado!";
        setTimeout(function () { b.classList.remove("is-done"); label.textContent = "Copiar"; }, 2000);
      }
      if (navigator.clipboard && window.isSecureContext) {
        navigator.clipboard.writeText(input.value).then(done, function () { input.select(); });
      } else {
        input.select();
        try { document.execCommand("copy"); done(); } catch (e) { /* the text stays selected */ }
      }
    });
  });

  // Gentle reveal as sections come into view.
  if (!reduce && "IntersectionObserver" in window) {
    var targets = document.querySelectorAll(".center-head, .free__card, .trio, .show, .card-l, .feat, .tabs, .qa, .final__in");
    var io = new IntersectionObserver(function (entries) {
      entries.forEach(function (en) {
        if (en.isIntersecting) { en.target.classList.add("is-in"); io.unobserve(en.target); }
      });
    }, { rootMargin: "0px 0px -8% 0px", threshold: 0.08 });
    targets.forEach(function (el) { el.classList.add("reveal"); io.observe(el); });
  }
})();
