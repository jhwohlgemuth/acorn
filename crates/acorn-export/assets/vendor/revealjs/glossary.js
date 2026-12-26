/*!
 * reveal.js-glossary 1.3.1
 * Inline term definitions for reveal.js — hover or tap a term to show a short explanation.
 * Printing appends alphabetical glossary pages, so terms stay explained on paper.
 * @author  Florian Loyns
 * @license MIT
 * Companion to touchcontrols. Docs & options: see README.
 */
(function (global, factory) {
  typeof exports === 'object' && typeof module !== 'undefined' ? module.exports = factory() :
  typeof define === 'function' && define.amd ? define(factory) :
  (global = global || self, global.RevealGlossary = factory());
}(this, (function () {
  'use strict';

  /* ---- Druck: überall gleich erkannt und gleich ausgegeben ----
     reveal.js baut die Druckansicht mit ?print-pdf in der URL (oder view:'print'
     in der Konfiguration) und setzt dann nur Klassen an <html>; @media print greift
     erst im Druckdialog. Darum jede Druckregel zweimal: für den Druckdialog und
     für die ?print-pdf-Ansicht – so sieht die Vorschau im Browser aus wie das PDF. */
  function isPrintView(deck){
    if (/(?:\?|&)print-pdf\b/i.test(window.location.search)) return true;
    var c = deck && deck.getConfig ? deck.getConfig() : null;
    return !!(c && c.view === 'print');
  }
  function printCSS(css){
    var pdf = css.replace(/(^|\})([^{}]+)\{/g, function (m, vor, sel) {
      return vor + sel.split(',').map(function (s) { return 'html.print-pdf ' + s.trim(); }).join(',') + '{';
    });
    return '@media print{' + css + '}' + pdf;
  }

  function esc(s){
    return String(s).replace(/[&<>"]/g, function (c) {
      return { '&':'&amp;', '<':'&lt;', '>':'&gt;', '"':'&quot;' }[c];
    });
  }

  function injectCSS(o){
    if (document.getElementById('glossary-css')) return;
    /* Druckseiten: ausdrückliche Optionen gehen vor, sonst die gemeinsame
       Druckskala des Themes (--print-*), sonst die Werte hinter dem Komma. */
    var fs = o.printFontSize ? o.printFontSize + 'px' : 'var(--print-body,19px)';
    var pad = o.printPadding != null ? o.printPadding + 'px' : 'var(--print-pad,60px)';
    var css =
      ".reveal .term{position:relative;cursor:help;color:inherit;text-decoration:underline solid " + o.line + ";text-decoration-thickness:1.5px;text-underline-offset:3px;text-decoration-skip-ink:auto}"
    + ".reveal .term-tip{visibility:hidden;opacity:0;position:absolute;bottom:calc(100% + 11px);left:50%;transform:translateX(calc(-50% + var(--tip-dx,0px)));"
      + "background:" + o.tipBg + ";color:" + o.tipColor + ";border:1px solid " + o.tipBorder + ";font-size:17px;font-weight:400;line-height:1.5;text-align:left;letter-spacing:normal;text-transform:none;"
      + "padding:12px 15px;border-radius:12px;width:max-content;max-width:360px;white-space:normal;"
      + "box-shadow:0 14px 32px -12px rgba(0,0,0,.3);z-index:100;pointer-events:none;transition:opacity .18s ease,visibility .18s ease}"
    /* Pfeil kompensiert die seitliche Verschiebung (--tip-dx) und bleibt über dem Begriff */
    + ".reveal .term-tip::before{content:'';position:absolute;top:100%;left:calc(50% - var(--tip-dx,0px));transform:translateX(-50%);border-style:solid;border-width:9px 9px 0 9px;border-color:" + o.tipBorder + " transparent transparent transparent}"
    + ".reveal .term-tip::after{content:'';position:absolute;top:100%;left:calc(50% - var(--tip-dx,0px));transform:translateX(-50%);border-style:solid;border-width:8px 8px 0 8px;border-color:" + o.tipBg + " transparent transparent transparent}"
    + ".reveal .term.tip-below .term-tip{bottom:auto;top:calc(100% + 11px)}"
    + ".reveal .term.tip-below .term-tip::before{top:auto;bottom:100%;border-width:0 9px 9px 9px;border-color:transparent transparent " + o.tipBorder + " transparent}"
    + ".reveal .term.tip-below .term-tip::after{top:auto;bottom:100%;border-width:0 8px 8px 8px;border-color:transparent transparent " + o.tipBg + " transparent}"
    + ".reveal .term:hover .term-tip,.reveal .term:focus .term-tip,.reveal .term.active .term-tip{visibility:visible;opacity:1;pointer-events:auto}"
    + printCSS(".reveal .term-tip{display:none}")
    /* Glossarseiten im Ausdruck. Kein .reveal davor: die Blöcke werden zum Messen
       kurz ausserhalb der Folie eingehängt und müssen dort gleich aussehen. */
    + ".glossary-print{text-align:left;color:var(--print-ink,#0B1818)}"
    + ".glossary-print .gp-inner{padding:" + pad + ";box-sizing:border-box;height:100%}"
    + ".glossary-print .gp-head{display:flow-root}"
      /* Kopf wie eine Inhaltsfolie des Themes: Kicker, Linie, Titel */
    + ".glossary-print .gp-top{padding-bottom:15px;border-bottom:var(--print-rule,2px solid #E7EBEF);margin:0 0 22px}"
    + ".glossary-print .gp-kicker{font-size:var(--print-kicker,16px);font-weight:700;letter-spacing:var(--print-kicker-track,.24em);"
      + "text-transform:uppercase;color:var(--print-accent,#2C4A6E)}"
    + ".glossary-print .gp-title{font-size:var(--print-title,34px);font-weight:800;line-height:1.14;letter-spacing:-.01em;"
      + "margin:0 0 var(--print-title-after,28px);text-transform:none;color:var(--print-ink,#0B1818)}"
    + ".glossary-print .gp-cols{display:flex;align-items:flex-start;gap:" + o.printGap + "px}"
    + ".glossary-print .gp-col{flex:1 1 0;min-width:0}"
    + ".glossary-print .gp-item{font-size:" + fs + ";line-height:var(--print-lh,1.45);margin:0 0 var(--print-gap,14px);"
      + "text-align:left;color:var(--print-text,#22312f)}"
    + ".glossary-print .gp-item:last-child{margin-bottom:0}"
    + ".glossary-print .gp-t{font-weight:700;color:var(--print-ink,#0B1818)}"
    + ".glossary-print .gp-d{font-weight:400}";
    var s = document.createElement('style');
    s.id = 'glossary-css'; s.textContent = css;
    document.head.appendChild(s);
  }

  /* ---------------- Glossarseiten für den Ausdruck ----------------
     Im Druck gibt es kein Daraufzeigen: Das Tooltip fällt weg und der
     Begriff bliebe unerklärt unterstrichen stehen. Deshalb hängt das
     Plugin in ?print-pdf hinten so viele Seiten an, wie die Begriffe
     brauchen – alphabetisch, zweispaltig, jeder Eintrag mit seiner
     Erklärung. Die Höhen werden vorher wirklich gemessen, damit kein
     Eintrag über den Seitenrand rutscht.                            */

  function wortVon(t){
    var k = t.cloneNode(true), tip = k.querySelector('.term-tip');
    if (tip) k.removeChild(tip);
    return (k.textContent || '').replace(/\s+/g, ' ').trim();
  }

  function sammeln(wurzel){
    var gesehen = Object.create(null), liste = [];
    Array.prototype.forEach.call(wurzel.querySelectorAll('.term[data-def]'), function (t) {
      var w = wortVon(t), def = (t.getAttribute('data-def') || '').trim();
      if (!w || !def) return;
      var k = w.toLowerCase();
      if (gesehen[k]) return;
      gesehen[k] = 1;
      liste.push({ wort: w, def: def });
    });
    return liste;
  }

  function eintragHTML(e){
    return '<p class="gp-item"><span class="gp-t">' + esc(e.wort) + '</span> <span class="gp-d">– ' + e.def + '</span></p>';
  }

  /* Webfonts werden erst geladen, wenn Text sie braucht – document.fonts.ready
     kann also schon erfüllt sein, bevor die Schrift da ist. Darum die Schrift
     der Glossarseiten (normal und fett) ausdrücklich anfordern und dann messen. */
  function schriftGeladen(d){
    var probe = d.createElement('p');
    probe.className = 'gp-item';
    var box = d.createElement('div');
    box.className = 'glossary-print';
    box.style.cssText = 'position:absolute;left:-99999px;top:0;visibility:hidden';
    box.appendChild(probe);
    (d.querySelector('.reveal') || d.body).appendChild(box);
    var cs = getComputedStyle(probe), fam = cs.fontFamily, size = cs.fontSize;
    box.parentNode.removeChild(box);
    var laden = ['400', '700', '800'].map(function (w) {
      return d.fonts.load(w + ' ' + size + ' ' + fam).catch(function () {});
    });
    return Promise.all(laden).then(function () { return d.fonts.ready; });
  }

  function kopfHTML(o, titel){
    return (o.printKicker ? '<div class="gp-top"><span class="gp-kicker">' + esc(o.printKicker) + '</span></div>' : '')
      + '<h2 class="gp-title">' + esc(titel) + '</h2>';
  }

  function druckseiten(deck, o){
    if (!o.printList || !isPrintView(deck)) return 0;
    var wurzel = document.querySelector('.reveal'), slides = wurzel && wurzel.querySelector('.slides');
    if (!slides) return 0;

    var eintraege = sammeln(slides);
    if (!eintraege.length) return 0;
    var sprache = document.documentElement.getAttribute('lang') || undefined;
    eintraege.sort(function (a, b) { return a.wort.localeCompare(b.wort, sprache); });

    var cfg = deck.getConfig() || {};
    var W = typeof cfg.width === 'number' ? cfg.width : 960;
    var H = typeof cfg.height === 'number' ? cfg.height : 700;
    /* Ränder, Abstände und Höhen am echten CSS messen – so stimmt die
       Seitenaufteilung auch dann, wenn das Theme die Druckskala ändert. */
    var mess = document.createElement('div');
    mess.className = 'glossary-print';
    mess.style.cssText = 'position:absolute;left:-99999px;top:0;visibility:hidden;width:' + W + 'px;height:' + H + 'px';
    mess.innerHTML = '<div class="gp-inner"></div>';
    wurzel.appendChild(mess);
    var cs = getComputedStyle(mess.firstChild);
    var pT = parseFloat(cs.paddingTop) || 0, pB = parseFloat(cs.paddingBottom) || 0;
    var pL = parseFloat(cs.paddingLeft) || 0, pR = parseFloat(cs.paddingRight) || 0;
    var spalte = Math.floor((W - pL - pR - o.printGap) / 2);
    mess.style.height = 'auto';
    mess.style.width = spalte + 'px';
    mess.innerHTML = '<p class="gp-item">x</p><p class="gp-item">x</p>';
    var lueckeUnten = parseFloat(getComputedStyle(mess.firstChild).marginBottom) || 0;
    eintraege.forEach(function (e) {
      mess.innerHTML = eintragHTML(e);
      e.h = mess.firstChild.offsetHeight + lueckeUnten;
    });
    mess.style.width = (W - pL - pR) + 'px';
    mess.innerHTML = '<div class="gp-head">' + kopfHTML(o, o.printTitle) + '</div>';
    var kopf = mess.firstChild.offsetHeight;
    wurzel.removeChild(mess);

    var platz = H - pT - pB - kopf;

    // Spalten der Reihe nach fuellen, solange die Grenze haelt
    function packen(grenze){
      var sp = [[]], h = 0;
      for (var j = 0; j < eintraege.length; j++) {
        var e = eintraege[j];
        if (h + e.h > grenze && sp[sp.length - 1].length) { sp.push([]); h = 0; }
        sp[sp.length - 1].push(e);
        h += e.h;
      }
      return sp;
    }

    // So viele Seiten wie noetig - dann die Grenze so weit senken, wie es ohne
    // zusaetzliche Spalte geht. Das verteilt den Text gleichmaessig, statt die
    // ersten Spalten vollzupacken und die letzte fast leer zu lassen.
    var noetig = Math.ceil(packen(platz).length / 2) * 2;
    var summe = 0, groesster = 0;
    eintraege.forEach(function (e) { summe += e.h; groesster = Math.max(groesster, e.h); });
    var lo = Math.max(groesster, Math.ceil(summe / noetig)), hi = platz;
    while (lo < hi) {
      var mitte = Math.floor((lo + hi) / 2);
      if (packen(mitte).length <= noetig) hi = mitte; else lo = mitte + 1;
    }
    var spalten = packen(lo);

    var seiten = [];
    for (var i = 0; i < spalten.length; i += 2) seiten.push(spalten.slice(i, i + 2));

    seiten.forEach(function (sp, n) {
      var sec = document.createElement('section');
      sec.className = 'glossary-print gp-page' + (o.printClass ? ' ' + o.printClass : '');
      sec.setAttribute('data-glossary-print', String(n + 1));
      sec.style.height = H + 'px';   // volle Seitenhoehe: sonst zentriert reveal den Block bei center:true
      sec.innerHTML = '<div class="gp-inner">'
        + '<div class="gp-head">' + kopfHTML(o, o.printTitle + (n ? o.printContinued : '')) + '</div>'
        + '<div class="gp-cols">' + sp.map(function (c) {
            return '<div class="gp-col">' + c.map(eintragHTML).join('') + '</div>';
          }).join('') + '</div></div>';
      slides.appendChild(sec);
    });
    return seiten.length;
  }

  var Plugin = {
    id: 'glossary',
    init: function (deck) {
      var d = document;
      var c = deck.getConfig().glossary || {};
      var o = {
        line: c.line || 'currentColor',
        tipBg: c.tipBg || '#FFFFFF',
        tipColor: c.tipColor || '#0B1818',
        tipBorder: c.tipBorder || '#E7EBEF',
        printList: c.printList !== false,
        printTitle: c.printTitle || 'Glossary',
        printContinued: c.printContinued != null ? c.printContinued : ' (continued)',
        printKicker: c.printKicker || '',
        printFontSize: c.printFontSize || 0,           // 0 = aus der Druckskala des Themes (sonst 19 px)
        printPadding: c.printPadding != null ? c.printPadding : null,  // null = Druckskala (sonst 60 px)
        printGap: c.printGap || 46,
        printClass: c.printClass || ''
      };
      injectCSS(o);

      // aus data-def je Begriff ein Tooltip-Element bauen (HTML in der Definition erlaubt)
      function build(){
        d.querySelectorAll('.term[data-def]').forEach(function (t) {
          if (t.getAttribute('data-glossed')) return;
          t.setAttribute('data-glossed', '1');
          t.setAttribute('tabindex', '0');
          t.setAttribute('role', 'button');
          t.setAttribute('aria-expanded', 'false');
          var tip = d.createElement('span');
          tip.className = 'term-tip';
          tip.innerHTML = t.getAttribute('data-def');
          t.insertBefore(tip, t.firstChild);
        });
      }
      build();
      if (deck.on) deck.on('slidechanged', build);

      // Glossarseiten für den Ausdruck anhängen (nur in ?print-pdf). Erst messen,
      // wenn die Webfonts geladen sind – mit der Ersatzschrift brechen die Zeilen
      // anders um, die Seiten würden zu früh voll und hinten halb leer. reveal
      // wartet auf das Promise, bevor es die Druckseiten aufbaut.
      var bereit = null;
      if (o.printList && isPrintView(deck) && d.fonts && d.fonts.ready) {
        bereit = schriftGeladen(d).then(function () { druckseiten(deck, o); });
      } else {
        druckseiten(deck, o);
      }

      // Tooltip nach oben oder (bei Begriffen im oberen Folienbereich) nach unten klappen;
      // seitlich so verschieben, dass er im Bild bleibt (der Pfeil bleibt über dem Begriff)
      function place(t){
        var r = t.getBoundingClientRect();
        t.classList.toggle('tip-below', r.top < window.innerHeight * 0.4);
        var tip = t.querySelector('.term-tip');
        if (!tip) return;
        tip.style.setProperty('--tip-dx', '0px');
        var tr = tip.getBoundingClientRect();          // visibility:hidden hat trotzdem Layout
        var pad = 12, dx = 0;
        if (tr.left < pad) dx = pad - tr.left;
        else if (tr.right > window.innerWidth - pad) dx = (window.innerWidth - pad) - tr.right;
        if (dx){
          var scale = (deck.getScale && deck.getScale()) || 1;   // reveal skaliert die Folie
          var maxDx = Math.max(0, tr.width / 2 - 24 * scale);    // Pfeil bleibt im Tooltip
          dx = Math.max(-maxDx, Math.min(maxDx, dx));
          tip.style.setProperty('--tip-dx', (dx / scale) + 'px');
        }
      }
      d.addEventListener('pointerover', function (e) {
        var t = e.target && e.target.closest ? e.target.closest('.term') : null;
        if (t) place(t);
      }, true);
      d.addEventListener('focusin', function (e) {
        var t = e.target && e.target.closest ? e.target.closest('.term') : null;
        if (t) place(t);
      }, true);

      function closeAll(except){
        d.querySelectorAll('.term.active').forEach(function (el) {
          if (el !== except){ el.classList.remove('active'); el.setAttribute('aria-expanded', 'false'); }
        });
      }

      // Tap: Begriff öffnet/schließt sein Tooltip, andere schließen; daneben tippen schließt alle.
      // Capture-Phase, damit auch Taps auf Elemente wirken, die die Propagation stoppen (z. B. Quiz-Buttons).
      d.addEventListener('click', function (e) {
        var t = e.target && e.target.closest ? e.target.closest('.term') : null;
        closeAll(t);
        if (t) {
          place(t);
          var on = t.classList.toggle('active');
          t.setAttribute('aria-expanded', on ? 'true' : 'false');
          e.stopPropagation(); e.preventDefault();
        }
      }, true);

      // Esc schließt offene Tooltips – aber nur dann; sonst bleibt Esc bei reveal (Übersicht)
      d.addEventListener('keydown', function (e) {
        if (e.key !== 'Escape') return;
        if (!d.querySelector('.term.active')) return;
        closeAll(null);
        e.stopPropagation();
      }, true);

      if (bereit) return bereit;
    }
  };

  return Plugin;
})));
