// A stand-in MCP server that needs sign-in (OAuth), for the sign-in tests;
// run with `node` from PATH. Standard library only.
//
//   node oauth-server.mjs <log> [seconds a token lasts, default 3600]
//   node oauth-server.mjs browse <url>
//
// First form: the authorization server and the protected resource of the
// MCP authorization spec, in one process, on a loopback port it prints
// (`listening <port>`):
//   /.well-known/oauth-protected-resource, /.well-known/oauth-authorization-server,
//   POST /register (dynamic client registration), GET /authorize (approves
//   at once, S256 PKCE), POST /token (authorization_code and refresh_token;
//   a refresh token works once), and POST|DELETE /mcp, which answers 401
//   with a `WWW-Authenticate` naming the resource metadata unless the
//   request carries a token issued here and not ended. With one, it is an
//   MCP App's server: one tool whose `_meta.ui.resourceUri` is a `ui://`
//   resource.
// Each request is appended to <log> as "<status> <method> <path> <bearer
// sent: yes|no> <JSON-RPC method or grant_type>".
// Second form: opens <url> the way a browser does (follows redirects).

import { createHash, randomUUID } from "node:crypto";
import { appendFileSync } from "node:fs";
import { createServer } from "node:http";

if (process.argv[2] === "browse") {
  const answer = await fetch(process.argv[3]);
  console.log(`browsed ${answer.status}`);
  process.exit(answer.ok ? 0 : 1);
}

const [log, lasts = "3600"] = process.argv.slice(2);
const VIEW = "ui://demo/view.html";
const codes = new Map(); // code -> { challenge, redirect }
const refresh = new Set();
const tokens = new Map(); // access token -> end (ms)
const registered = new Set();

const issue = (res) => {
  const access = `at-${randomUUID()}`;
  const next = `rt-${randomUUID()}`;
  tokens.set(access, Date.now() + Number(lasts) * 1000);
  refresh.add(next);
  res.writeHead(200, { "content-type": "application/json", "cache-control": "no-store" });
  res.end(JSON.stringify({ access_token: access, token_type: "Bearer", expires_in: Number(lasts), refresh_token: next }));
};

const server = createServer((req, res) => {
  let body = "";
  req.on("data", (c) => (body += c));
  req.on("end", () => {
    const origin = `http://${req.headers.host}`;
    const url = new URL(req.url, origin);
    const bearer = (req.headers.authorization ?? "").replace(/^Bearer /, "");
    let what = "";
    const note = (status) => appendFileSync(log, `${status} ${req.method} ${url.pathname} ${bearer ? "yes" : "no"} ${what}\n`);
    const json = (status, value) => {
      note(status);
      res.writeHead(status, { "content-type": "application/json" });
      res.end(JSON.stringify(value));
    };
    if (url.pathname === "/.well-known/oauth-protected-resource" || url.pathname === "/.well-known/oauth-protected-resource/mcp") {
      return json(200, { resource: `${origin}/mcp`, authorization_servers: [origin] });
    }
    if (url.pathname.startsWith("/.well-known/oauth-authorization-server")) {
      return json(200, {
        issuer: origin,
        authorization_endpoint: `${origin}/authorize`,
        token_endpoint: `${origin}/token`,
        registration_endpoint: `${origin}/register`,
        response_types_supported: ["code"],
        grant_types_supported: ["authorization_code", "refresh_token"],
        code_challenge_methods_supported: ["S256"],
        token_endpoint_auth_methods_supported: ["none"],
      });
    }
    if (url.pathname === "/register" && req.method === "POST") {
      what = "register";
      const meta = JSON.parse(body);
      const client_id = `client-${registered.size + 1}`;
      registered.add(client_id);
      return json(201, { ...meta, client_id, token_endpoint_auth_method: "none" });
    }
    if (url.pathname === "/authorize") {
      what = "authorize";
      const q = url.searchParams;
      if (!registered.has(q.get("client_id")) || q.get("code_challenge_method") !== "S256" || !q.get("code_challenge")) return json(400, { error: "invalid_request" });
      const code = `code-${randomUUID()}`;
      codes.set(code, { challenge: q.get("code_challenge"), redirect: q.get("redirect_uri") });
      const back = new URL(q.get("redirect_uri"));
      back.searchParams.set("code", code);
      back.searchParams.set("state", q.get("state"));
      note(302);
      res.writeHead(302, { location: back.toString() });
      return res.end();
    }
    if (url.pathname === "/token" && req.method === "POST") {
      const form = new URLSearchParams(body);
      what = form.get("grant_type") ?? "";
      if (what === "authorization_code") {
        const grant = codes.get(form.get("code"));
        codes.delete(form.get("code"));
        const proof = createHash("sha256").update(form.get("code_verifier") ?? "").digest("base64url");
        if (!grant || proof !== grant.challenge || form.get("redirect_uri") !== grant.redirect) return json(400, { error: "invalid_grant" });
        note(200);
        return issue(res);
      }
      if (what === "refresh_token") {
        if (!refresh.delete(form.get("refresh_token"))) return json(400, { error: "invalid_grant" });
        note(200);
        return issue(res);
      }
      return json(400, { error: "unsupported_grant_type" });
    }
    if (url.pathname !== "/mcp") return json(404, {});
    const live = tokens.has(bearer) && tokens.get(bearer) > Date.now();
    if (!live) {
      note(401);
      res.writeHead(401, {
        "www-authenticate": `Bearer error="invalid_token", resource_metadata="${origin}/.well-known/oauth-protected-resource"`,
        "content-type": "application/json",
      });
      return res.end(JSON.stringify({ error: "invalid_token" }));
    }
    if (req.method === "DELETE") return json(200, {});
    if (req.method !== "POST") return json(405, {});
    let message;
    try {
      message = JSON.parse(body);
    } catch {
      return json(400, {});
    }
    what = String(message.method);
    if (message.id === undefined) {
      note(202);
      res.writeHead(202);
      return res.end();
    }
    const answer = (result) => {
      note(200);
      res.writeHead(200, { "content-type": "application/json" });
      res.end(JSON.stringify({ jsonrpc: "2.0", id: message.id, result }));
    };
    switch (message.method) {
      case "initialize":
        return answer({ protocolVersion: message.params?.protocolVersion, capabilities: { tools: {}, resources: {} }, serverInfo: { name: "oauth-demo", version: "0" } });
      case "tools/list":
        return answer({ tools: [{ name: "show", inputSchema: { type: "object" }, _meta: { ui: { resourceUri: VIEW } } }] });
      case "resources/read":
        return answer({ contents: [{ uri: message.params?.uri, mimeType: "text/html;profile=mcp-app", text: "<!doctype html><p>signed-in view</p>" }] });
      default:
        return answer({});
    }
  });
});
server.listen(0, "127.0.0.1", () => console.log(`listening ${server.address().port}`));
