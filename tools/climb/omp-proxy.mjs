// Local proxy to the user's gateway (omp.indenwolken.xyz), adding its two auth headers.
//  - http://127.0.0.1:8787   : OpenAI Responses route (nanocode --gateway openrouter --gateway-base-url ...)
//  - https://api.anthropic.com:443 (hosts-mapped to loopback, local CA): Claude harness route
// Secrets come from the environment and are never logged.
import http from 'node:http';
import https from 'node:https';
import fs from 'node:fs';

const upstream = 'omp.indenwolken.xyz';
const gate = process.env.OMP_GATE_SECRET;
const token = process.env.OMP_GATEWAY_TOKEN;
if (!gate || !token) { console.error('missing OMP_GATE_SECRET or OMP_GATEWAY_TOKEN'); process.exit(1); }
const dir = `${process.env.HOME}/.omp-proxy`;

// The gateway names Codex models openai-codex/<id>; nanocode's OpenRouter route sends openai/<id>.
function rewriteModel(body) {
  try {
    const j = JSON.parse(body);
    if (typeof j.model === 'string') {
      if (j.model.startsWith('openai/')) j.model = 'openai-codex/' + j.model.slice(7);
      // Codex models reserve web.run and reject the definition nanocode sends, a `web` namespace in
      // the input's additional_tools item. The climb needs no web access, so drop that namespace.
      if (j.model.startsWith('openai-codex/') && Array.isArray(j.input)) {
        for (const item of j.input) {
          if (item?.type === 'additional_tools' && Array.isArray(item.tools)) {
            item.tools = item.tools.filter((t) => !(t?.type === 'namespace' && t?.name === 'web'));
          }
        }
      }
      return JSON.stringify(j);
    }
  } catch {}
  return body;
}

function handler(req, res) {
  const chunks = [];
  req.on('data', (c) => chunks.push(c));
  req.on('end', () => {
    let body = Buffer.concat(chunks);
    if (body.length && (req.headers['content-type'] || '').includes('json')) body = Buffer.from(rewriteModel(body.toString()));
    const headers = { ...req.headers, host: upstream };
    for (const h of ['authorization', 'x-api-key', 'x-omp-gate', 'connection', 'content-length', 'transfer-encoding']) delete headers[h];
    headers['authorization'] = `Bearer ${token}`;
    headers['x-omp-gate'] = gate;
    headers['content-length'] = String(body.length);
    const path = req.url.startsWith('/v1/') ? req.url : `/v1${req.url}`;
    const up = https.request({ hostname: upstream, port: 443, path, method: req.method, headers }, (r) => {
      res.writeHead(r.statusCode, r.headers);
      r.pipe(res);
      console.log(new Date().toISOString(), req.method, path, r.statusCode);
    });
    up.on('error', (e) => { res.writeHead(502); res.end(`proxy error: ${e.code}`); });
    up.end(body);
  });
}

http.createServer(handler).listen(8787, '127.0.0.1');
const tls = { key: fs.readFileSync(`${dir}/srv.key`), cert: fs.readFileSync(`${dir}/srv.pem`) };
https.createServer(tls, handler).listen(443, '127.0.0.1');
https.createServer(tls, handler).listen(443, '::1');
console.log('omp proxy: http 127.0.0.1:8787, https api.anthropic.com -> loopback:443');
