// Fills the "CALL VIA TERMINAL" example and the MCP band's server URL on the
// landing page with the deployment's API base URL. The value comes from landing-config.js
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
})();