// jokowify.zone.id -> the permaweb.
//
// The site lives on Arweave. Public ar.io gateways only answer for their own
// hostnames (name.ar.io, arweave.net/<id>), so a domain of our own needs
// something in front that forwards requests. That is all this does: it keeps
// no copy of the site and holds no state. If it ever goes away, the app is
// still at https://<ARNS_NAME>.ar.io.
//
// Set ARNS_NAME to serve whatever the ArNS name points at (updates follow the
// name), or MANIFEST_ID to pin one exact upload. MANIFEST_ID wins if both are set.

// Tried in order. If one gateway is down, slow, or has not indexed a fresh
// upload yet, the next one answers. turbo-gateway.com comes first because
// uploads made through Turbo (console.ar.io) show up there immediately.
const GATEWAYS = ["turbo-gateway.com", "ar.io", "permagate.io", "arweave.net"];

export default {
  async fetch(request, env) {
    if (request.method !== "GET" && request.method !== "HEAD") {
      return new Response("method not allowed", {
        status: 405,
        headers: { allow: "GET, HEAD" },
      });
    }

    const url = new URL(request.url);
    const manifest = (env.MANIFEST_ID || "").trim();
    const name = (env.ARNS_NAME || "").trim();
    if (!manifest && !name) {
      return new Response("set ARNS_NAME or MANIFEST_ID", { status: 500 });
    }

    const rest = url.pathname + url.search;
    let notFound = null;
    for (const gateway of GATEWAYS) {
      const target = manifest
        ? `https://${gateway}/${manifest}${rest}`
        : `https://${name}.${gateway}${rest}`;
      try {
        const res = await fetch(target, {
          method: request.method,
          headers: { accept: request.headers.get("accept") || "*/*" },
          redirect: "follow",
          signal: AbortSignal.timeout(15000),
          cf: { cacheEverything: true, cacheTtl: 3600 },
        });
        // A 5xx means this gateway is having a bad day, not that the file is
        // missing. Try the next one.
        if (res.status >= 500) continue;

        const headers = new Headers(res.headers);
        headers.delete("set-cookie");
        headers.set("x-served-by-gateway", gateway);
        const out = new Response(res.body, { status: res.status, headers });
        // A 404 may only mean this gateway has not seen the upload yet. Keep
        // looking, and hand back the 404 only if nobody has the file.
        if (res.status === 404) {
          notFound = out;
          continue;
        }
        return out;
      } catch {
        // Timeout or network error: next gateway.
      }
    }
    if (notFound) return notFound;
    return new Response("no Arweave gateway answered. try https://" + (name || "arweave.net") + ".ar.io", {
      status: 502,
      headers: { "content-type": "text/plain; charset=utf-8" },
    });
  },
};
