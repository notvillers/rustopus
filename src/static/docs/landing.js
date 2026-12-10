// Fills the "CALL VIA TERMINAL" example and the MCP band's server URL on the
// landing page with the deployment's API base URL, wires the terminal's copy
// button, and runs the footer's live status check. The value comes from landing-config.js
// (RUSTOPUS_API_BASE); when unset or empty, the page's own origin is used.
// External file (not inline) because the server's CSP is script-src 'self'.
(function () {
    var base = (window.RUSTOPUS_API_BASE || "").replace(/\/+$/, "")
        || window.location.origin;

    // The terminal command, built from spans so each part can be coloured.
    // textContent only, never innerHTML: the base comes from a config file
    // and nothing from it should be parsed as markup. A <wbr> before each
    // separator lets a narrow screen wrap between parameters rather than
    // inside one.
    var cmd = document.getElementById("terminal-cmd");
    var params = [["url", "<wsdl>"], ["authcode", "<code>"], ["pid", "<partner_id>"]];
    var command = 'curl "' + base + "/get-bulk?" + params.map(function (p) {
        return p[0] + "=" + p[1];
    }).join("&") + '"';

    if (cmd && base) {
        var part = function (cls, text, parent) {
            var span = document.createElement("span");
            span.className = cls;
            span.textContent = text;
            (parent || cmd).appendChild(span);
            return span;
        };
        var wbr = function () { cmd.appendChild(document.createElement("wbr")); };

        cmd.textContent = "";
        part("tc-cmd", "curl");
        cmd.appendChild(document.createTextNode(" "));
        part("tc-punct", '"');
        part("tc-base", base);
        wbr();
        part("tc-path", "/get-bulk");
        // each "&key=<value>" is one unbreakable group (.tc-param is nowrap):
        // the browser also finds break points after "=", which split a key
        // from its value
        params.forEach(function (p, i) {
            wbr();
            var group = part("tc-param", "");
            part("tc-punct", i === 0 ? "?" : "&", group);
            part("tc-key", p[0], group);
            part("tc-punct", "=", group);
            part("tc-val", p[1], group);
        });
        part("tc-punct", '"');
    }

    // Copy button: the Clipboard API where the page is a secure context,
    // otherwise select the command and try execCommand; if even that is
    // refused the selection stays, ready for the visitor's own Ctrl+C.
    var copy = document.getElementById("terminal-copy");
    if (copy && cmd) {
        var reset = null;
        var say = function (label) {
            copy.textContent = label;
            clearTimeout(reset);
            reset = setTimeout(function () { copy.textContent = "COPY"; }, 2000);
        };
        var fallback = function () {
            var range = document.createRange();
            range.selectNodeContents(cmd);
            var selection = window.getSelection();
            selection.removeAllRanges();
            selection.addRange(range);
            var ok = false;
            try { ok = document.execCommand("copy"); } catch (e) { ok = false; }
            say(ok ? "COPIED" : "SELECTED");
        };

        copy.hidden = false;
        copy.addEventListener("click", function () {
            if (navigator.clipboard && window.isSecureContext) {
                navigator.clipboard.writeText(command).then(function () { say("COPIED"); }, fallback);
            } else {
                fallback();
            }
        });
    }

    // the MCP band's "server URL" step
    var mcp = document.getElementById("mcp-url");
    if (mcp && base) {
        mcp.textContent = base + "/mcp";
    }

    // The footer's live status: one /get-test call on load, timed. It goes
    // to the page's own origin, not RUSTOPUS_API_BASE, because the CSP's
    // connect-src is 'self' -- and the server that sent this page is the
    // one worth reporting on. /get-test answers locally (no Octopus call),
    // so this says whether Rustopus is up, not whether the ERP is.
    var status = document.getElementById("api-status");
    if (status && window.fetch) {
        var text = status.querySelector(".api-status-text");
        var show = function (state, label) {
            status.setAttribute("data-state", state);
            text.textContent = label;
        };
        status.hidden = false;

        var controller = window.AbortController ? new AbortController() : null;
        var timer = controller ? setTimeout(function () { controller.abort(); }, 5000) : null;
        var started = window.performance ? performance.now() : Date.now();

        fetch("/get-test", { cache: "no-store", signal: controller ? controller.signal : undefined })
            .then(function (response) {
                if (!response.ok) { throw new Error(String(response.status)); }
                return response.text();
            })
            .then(function (body) {
                // a proxy's error page can answer 200 too; the real one has an answer
                if (body.indexOf("<answer>") < 0) { throw new Error("unexpected body"); }
                var ms = Math.round((window.performance ? performance.now() : Date.now()) - started);
                show("up", "API ONLINE · " + ms + " MS");
            })
            .catch(function () {
                show("down", "API UNREACHABLE");
            })
            .then(function () {
                if (timer) { clearTimeout(timer); }
            });
    }
})();
/* The example conversation in the MCP band plays its four scenes in turn.
   The tabs work without this (they are radio inputs); all it adds is the
   autoplay. The active tab's underline fills over the scene's time and its
   animationend moves on, so there is no timer to keep in step. Nothing
   plays while the card is off screen; each time it comes into view the
   conversation starts again from the first tab, so nobody scrolls down to
   find it halfway through. A tab the visitor picks gets its full time and
   the rotation carries on from there. */
(function () {
    var chat = document.getElementById("chat");
    if (!chat) return;
    if (window.matchMedia && window.matchMedia("(prefers-reduced-motion: reduce)").matches) return;

    var radios = Array.prototype.slice.call(chat.querySelectorAll(".chat-radio"));
    if (!radios.length) return;

    // time for every turn to rise in, a second of thinking before each of
    // the assistant's moves (tool calls and answers), then about four
    // seconds to read (the delays are in landing.css, above the thinking)
    var durationOf = function (radio) {
        var scene = chat.querySelector(".chat-scene--" + radio.id.replace("chat-", ""));
        var turns = scene ? scene.children.length : 3;
        var moves = scene ? scene.querySelectorAll(":scope > .chat-msg--ai, :scope > .chat-tool").length : 2;
        return 1.0 + (turns - 1) * 0.9 + moves * 1.0 + 0.5 + 4.2;
    };
    var setDuration = function (radio) {
        chat.style.setProperty("--chat-dur", durationOf(radio).toFixed(2) + "s");
    };

    var current = function () {
        for (var i = 0; i < radios.length; i++) if (radios[i].checked) return i;
        return 0;
    };

    var advance = function (event) {
        if (event.animationName !== "chat-progress") return;
        var next = radios[(current() + 1) % radios.length];
        setDuration(next);
        next.checked = true; // a script's change fires no change event
    };

    radios.forEach(function (radio) {
        radio.addEventListener("change", function () { setDuration(radio); });
    });

    setDuration(radios[current()]);
    chat.addEventListener("animationend", advance);
    chat.classList.add("is-autoplay");

    // Off screen, the CSS empties the card and removes its animations.
    // Coming back, the first tab is checked again and the class removed,
    // which re-adds the animations: the scene rises in from its first turn.
    // Without IntersectionObserver the card simply plays from page load.
    if ("IntersectionObserver" in window) {
        chat.classList.add("is-offscreen");
        new IntersectionObserver(function (entries) {
            entries.forEach(function (entry) {
                var away = entry.intersectionRatio < 0.4;
                if (away === chat.classList.contains("is-offscreen")) return;
                if (!away) {
                    setDuration(radios[0]);
                    radios[0].checked = true;
                }
                chat.classList.toggle("is-offscreen", away);
            });
        }, { threshold: [0, 0.4] }).observe(chat);
    }
})();

/* Stacked on a narrow screen, the demo's answer panel takes the height of
   the format on show (see the 860px rule in landing.css). The change of
   height is animated here: pinned at the outgoing view's height, then
   moved to the new one's, and released once the transition ends. Wide,
   the panels share a row of fixed height and there is nothing to do. */
(function () {
    var views = document.querySelector(".demo-views");
    if (!views || !window.matchMedia) return;
    var stacked = window.matchMedia("(max-width: 860px)");
    var still = window.matchMedia("(prefers-reduced-motion: reduce)");

    var viewFor = function (radio) {
        return views.querySelector(".demo-view--" + radio.id.replace("demo-", ""));
    };
    var radios = Array.prototype.slice.call(document.querySelectorAll(".demo-radio"));
    var previous = radios.filter(function (r) { return r.checked; })[0];

    // released on transitionend, and by a timer as well: a page in a
    // background tab runs no transitions, and a height left pinned would
    // clip the view when the window is later resized
    var release = function () { views.style.height = ""; };
    var timer = null;
    views.addEventListener("transitionend", function (event) {
        if (event.target === views && event.propertyName === "height") release();
    });

    radios.forEach(function (radio) {
        radio.addEventListener("change", function () {
            var from = previous ? viewFor(previous) : null;
            previous = radio;
            if (!from || !stacked.matches || still.matches) return;
            // mid-transition, start from where the panel is, not from
            // where the last view would have taken it
            var start = views.style.height ? views.getBoundingClientRect().height : from.offsetHeight;
            var end = viewFor(radio).offsetHeight;
            if (start === end) return;
            views.style.height = start + "px";
            void views.offsetHeight; // commit the start height before moving
            views.style.height = end + "px";
            clearTimeout(timer);
            timer = setTimeout(release, 450);
        });
    });
})();
