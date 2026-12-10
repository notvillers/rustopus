// Fills the "CALL VIA TERMINAL" example and the MCP band's server URL on the
// landing page with the deployment's API base URL, and runs the footer's
// live status check. The value comes from landing-config.js
// (RUSTOPUS_API_BASE); when unset or empty, the page's own origin is used.
// External file (not inline) because the server's CSP is script-src 'self'.
(function () {
    var base = (window.RUSTOPUS_API_BASE || "").replace(/\/+$/, "")
        || window.location.origin;

    var cmd = document.getElementById("terminal-cmd");
    if (cmd && base) {
        cmd.textContent = 'curl "' + base + '/get-bulk?url=<wsdl>&authcode=<code>&pid=<partner_id>"';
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