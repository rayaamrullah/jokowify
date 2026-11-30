// Generates donate/index.html: one self-contained file, QR codes inlined as SVG
// and the Ubuntu font embedded, so it can live on Arweave with nothing to fetch.
//
//   npm i --no-save qrcode@1.5.4
//   node donate/build.js
//
// Change an address here, never by hand in index.html, then scan every QR on
// the rebuilt page before uploading. Uploads are permanent.
const fs = require('fs');
const path = require('path');
const QR = require('qrcode');

const out = process.argv[2] || path.join(__dirname, 'index.html');
const font = w => fs.readFileSync(path.join(__dirname, 'fonts', `ubuntu-${w}-latin.woff2`)).toString('base64');

const EVM = '0x81c5f91830bf34f31fb6bac3ecf2984bd28f3332';
// `send` says what to send to this address for each coin filter. An address
// shows up under a filter only if it has an entry for that coin, so this table
// is the single source of truth for "USDT works on which networks". Keep it to
// routes wallets and exchanges actually offer: USDT is not issued on Base.
const wallets = [
  { network: 'Bitcoin', kind: 'Taproot', address: 'bc1p7l8d3eyuzknxgphc3gff0d32q44urkxyjw9kesjx68xdt42t6nkqfqnxkm',
    send: { all: 'BTC', btc: 'BTC' } },
  { network: 'Bitcoin', kind: 'Native SegWit', address: 'bc1qv5n0u8g3qu2a26rz5xtvtjr6tgw3dw3hlx8sjv',
    send: { all: 'BTC', btc: 'BTC' } },
  { network: 'Ethereum', address: EVM,
    send: { all: 'ETH and ERC-20 tokens', eth: 'ETH', usdt: 'USDT, ERC-20', usdc: 'USDC, ERC-20' } },
  { network: 'Solana', address: 'EnvdAZiMxkzew1cpBg5xqzkcMajRELXCFm1o4TspUvTT',
    send: { all: 'SOL and SPL tokens', sol: 'SOL', usdt: 'USDT, SPL', usdc: 'USDC, SPL' } },
  { network: 'BNB Chain', address: EVM,
    send: { all: 'BNB and BEP-20 tokens', usdt: 'USDT, BEP-20', usdc: 'USDC, BEP-20' } },
  { network: 'Base', address: EVM,
    send: { all: 'ETH and tokens on Base', eth: 'ETH on Base', usdc: 'USDC on Base' } },
  { network: 'Polygon', address: EVM,
    send: { all: 'POL and tokens on Polygon', usdt: 'USDT on Polygon', usdc: 'USDC on Polygon' } },
];

const COINS = [
  { id: 'all', label: 'all coins' },
  { id: 'btc', label: 'Bitcoin' },
  { id: 'eth', label: 'Ethereum' },
  { id: 'sol', label: 'Solana' },
  { id: 'usdt', label: 'USDT' },
  { id: 'usdc', label: 'USDC' },
];

// One line under the filter that answers "where can I send this?".
const networksFor = id => wallets.filter(w => w.send[id]).map(w => w.network + (w.kind ? ` (${w.kind})` : ''));
const join = list => list.length < 2 ? list.join('') : list.slice(0, -1).join(', ') + ' or ' + list[list.length - 1];
const HINTS = {
  all: 'Pick a coin to see only the networks that take it.',
  btc: 'Bitcoin goes to either Bitcoin address. Taproot or SegWit, both work.',
  eth: `ETH works on ${join(networksFor('eth'))}. Same address on both.`,
  sol: 'SOL goes to the Solana address.',
  usdt: `USDT works on ${join(networksFor('usdt'))}. Choose whichever network your wallet or exchange lets you send on.`,
  usdc: `USDC works on ${join(networksFor('usdc'))}. Choose whichever network your wallet or exchange lets you send on.`,
};

const esc = s => s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');

(async () => {
  const rows = [];
  for (const [i, w] of wallets.entries()) {
    const title = w.network + (w.kind ? ` ${w.kind}` : '');
    let svg = await QR.toString(w.address, { type: 'svg', margin: 3, errorCorrectionLevel: 'M', color: { dark: '#0e0f13', light: '#ffffff' } });
    svg = svg.replace('<svg ', `<svg role="img" aria-label="QR code for the ${esc(title)} address" `);
    const coins = Object.keys(w.send).filter(k => k !== 'all').join(' ');
    const sendAttrs = Object.entries(w.send).map(([k, v]) => `data-send-${k}="${esc(v)}"`).join(' ');
    rows.push(`
      <li class="wallet" data-coins="${coins}">
        <div class="qr">${svg}</div>
        <div class="meta">
          <h3>${esc(w.network)}${w.kind ? ` <em>${esc(w.kind)}</em>` : ''} <span class="send" ${sendAttrs}>${esc(w.send.all)}</span></h3>
          <code id="a${i}">${esc(w.address)}</code>
          <button type="button" class="copy" data-target="a${i}" aria-label="Copy the ${esc(title)} address">copy address</button>
        </div>
      </li>`);
  }

  const html = `<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover">
<title>support jokowify</title>
<meta name="description" content="Help jokowify buy jokowify.ar.io for good.">
<meta name="theme-color" content="#0e0f13">
<meta name="color-scheme" content="dark">
<style>
  /* Ubuntu, the face the app itself draws with (egui's default), embedded so
     the page needs nothing from the network. Latin subset. */
  @font-face { font-family: "Ubuntu"; font-weight: 400; font-style: normal; font-display: swap;
    src: url(data:font/woff2;base64,${font(400)}) format("woff2"); }
  @font-face { font-family: "Ubuntu"; font-weight: 700; font-style: normal; font-display: swap;
    src: url(data:font/woff2;base64,${font(700)}) format("woff2"); }

  :root {
    --bg: #0e0f13;
    --surface: #181a20;
    --surface-hi: #22252e;
    --hairline: #282c36;
    --text: #eceef2;
    --soft: #c8ccd6;
    --muted: #969caa;
    --accent: #e0a458;
    --accent-hi: #eeb872;
    color-scheme: dark;
  }
  * { box-sizing: border-box; }
  html { -webkit-text-size-adjust: 100%; scrollbar-color: #3a3f4c var(--bg); }
  body {
    margin: 0;
    background: var(--bg);
    color: var(--text);
    font: 16px/1.6 "Ubuntu", system-ui, sans-serif;
  }
  ::selection { background: rgba(224, 164, 88, 0.38); }
  a { color: var(--accent); text-underline-offset: 3px; }
  a:hover { color: var(--accent-hi); }
  :focus-visible { outline: 2px solid var(--accent); outline-offset: 3px; border-radius: 6px; }

  main {
    max-width: 960px;
    margin: 0 auto;
    padding: max(28px, env(safe-area-inset-top)) 16px max(48px, env(safe-area-inset-bottom));
  }
  header { display: flex; align-items: baseline; justify-content: space-between; gap: 16px; }
  .wordmark { font-size: 19px; color: var(--text); text-decoration: none; }
  header nav { display: flex; gap: 18px; font-size: 14px; }
  header nav a { color: var(--muted); text-decoration: none; }
  header nav a:hover { color: var(--text); }

  .intro { margin: 64px 0 56px; max-width: 60ch; }
  h1 {
    font-size: clamp(30px, 5.2vw, 46px);
    font-weight: 700;
    line-height: 1.1;
    letter-spacing: -0.025em;
    margin: 0 0 20px;
    text-wrap: balance;
  }
  .intro p { color: var(--soft); margin: 0 0 14px; }
  .price { color: var(--text); }
  .price strong { color: var(--accent-hi); font-variant-numeric: tabular-nums; }
  .fineprint { font-size: 13px; color: var(--muted); }

  h2 { font-size: 22px; font-weight: 700; letter-spacing: -0.01em; margin: 0 0 6px; }
  .warn { color: var(--soft); margin: 0 0 22px; font-size: 15px; }

  /* The filter only appears once the script is running; without JS every address shows. */
  .filter { display: flex; flex-wrap: wrap; gap: 8px; margin: 0 0 12px; padding: 0; list-style: none; }
  .filter[hidden], .hint[hidden] { display: none; }
  .filter button {
    font: inherit;
    font-size: 14px;
    color: var(--soft);
    background: var(--surface);
    border: 1px solid var(--hairline);
    border-radius: 999px;
    padding: 7px 15px;
    min-height: 38px;
    cursor: pointer;
    transition: background-color 150ms ease-out, color 150ms ease-out, border-color 150ms ease-out;
  }
  .filter button:hover { background: var(--surface-hi); color: var(--text); }
  .filter button[aria-pressed="true"] { background: rgba(224, 164, 88, 0.16); border-color: rgba(224, 164, 88, 0.7); color: var(--accent-hi); }
  .hint { font-size: 14px; color: var(--soft); margin: 0 0 8px; min-height: 1.6em; }

  /* Addresses as rows on hairlines, two columns when there is room. */
  .wallets {
    list-style: none; margin: 0; padding: 0;
    display: grid; grid-template-columns: 1fr; column-gap: 40px;
  }
  @media (min-width: 760px) { .wallets { grid-template-columns: 1fr 1fr; } }
  .wallet {
    display: grid;
    grid-template-columns: 120px 1fr;
    gap: 20px;
    align-items: center;
    padding: 20px 0;
    border-bottom: 1px solid var(--hairline);
  }
  .wallet[hidden] { display: none; }
  .qr { background: #fff; border-radius: 8px; line-height: 0; }
  .qr svg { width: 100%; height: auto; display: block; border-radius: 8px; }
  .meta { min-width: 0; }
  h3 { font-size: 17px; font-weight: 700; margin: 0 0 8px; line-height: 1.3; }
  h3 em { font-style: normal; font-weight: 400; color: var(--soft); }
  h3 .send { display: block; font-size: 13px; font-weight: 400; color: var(--muted); margin-top: 2px; }
  .filtered h3 .send { color: var(--accent-hi); }
  code {
    display: block;
    font: 13px/1.5 ui-monospace, "Cascadia Mono", "SFMono-Regular", Menlo, Consolas, monospace;
    color: var(--soft);
    overflow-wrap: anywhere;
    user-select: all;
    margin: 0 0 12px;
  }
  .copy {
    font: inherit;
    font-size: 14px;
    color: var(--text);
    background: var(--surface-hi);
    border: 0;
    border-radius: 8px;
    padding: 8px 14px;
    min-height: 38px;
    cursor: pointer;
    transition: background-color 150ms ease-out;
  }
  .copy:hover { background: #2e323e; }
  .copy.done { background: rgba(224, 164, 88, 0.18); color: var(--accent-hi); }

  @media (max-width: 440px) {
    .wallet { grid-template-columns: 1fr; gap: 14px; }
    .qr { max-width: 200px; }
    .copy, .filter button { min-height: 44px; }
    .copy { width: 100%; }
  }

  footer { margin-top: 64px; font-size: 14px; color: var(--muted); }
  footer p { margin: 0 0 6px; }
  @media (prefers-reduced-motion: reduce) { .copy, .filter button { transition: none; } }
</style>
</head>
<body>
<main>
  <header>
    <a class="wordmark" href="https://jokowify.zone.id">jokowify</a>
    <nav>
      <a href="https://jokowify.zone.id">open the app</a>
      <a href="https://github.com/rayaamrullah/jokowify">source</a>
    </nav>
  </header>

  <section class="intro">
    <h1>Help jokowify buy jokowify.ar.io for good</h1>
    <p>The app already lives on Arweave, so it can't disappear. What it doesn't have yet is a permanent address. Right now you reach it through jokowify.zone.id, which depends on a subdomain service staying around.</p>
    <p class="price">An ArNS name bought outright never expires, and any ar.io gateway resolves it. For jokowify.ar.io that is <strong>$24.84</strong>, about 26,608 ARIO, paid once.</p>
    <p class="fineprint">Price from console.ar.io on 30 November 2026. ArNS prices move with demand and with the ARIO price, so the number on the day of purchase may differ.</p>
  </section>

  <h2>Send a donation</h2>
  <p class="warn">Use the network named on the address. A coin sent on the wrong network can be lost for good.</p>
  <ul class="filter" aria-label="Filter addresses by coin" hidden>${COINS.map(c => `
    <li><button type="button" data-coin="${c.id}" aria-pressed="${c.id === 'all'}">${esc(c.label)}</button></li>`).join('')}
  </ul>
  <p class="hint" aria-live="polite" hidden>${esc(HINTS.all)}</p>
  <ul class="wallets">${rows.join('')}
  </ul>

  <footer>
    <p>Thank you. Every bit helps keep this silly thing alive.</p>
    <p>jokowify is a fork of <a href="https://github.com/Spu7Nix/obamify">obamify</a> by Spu7Nix. MIT licensed.</p>
  </footer>
</main>
<script>
  // Coin filter. Without JavaScript it stays hidden and every address shows.
  (function () {
    var hints = ${JSON.stringify(HINTS)};
    var filter = document.querySelector('.filter');
    var buttons = filter.querySelectorAll('button');
    var cards = document.querySelectorAll('.wallet');
    var hint = document.querySelector('.hint');
    var list = document.querySelector('.wallets');
    filter.hidden = false;
    hint.hidden = false;
    function show(coin) {
      if (!hints[coin]) coin = 'all';
      buttons.forEach(function (b) { b.setAttribute('aria-pressed', String(b.dataset.coin === coin)); });
      cards.forEach(function (card) {
        var on = coin === 'all' || card.dataset.coins.split(' ').indexOf(coin) !== -1;
        card.hidden = !on;
        var send = card.querySelector('.send');
        send.textContent = send.getAttribute('data-send-' + coin) || send.getAttribute('data-send-all');
      });
      list.classList.toggle('filtered', coin !== 'all');
      hint.textContent = hints[coin];
    }
    buttons.forEach(function (b) {
      b.addEventListener('click', function () {
        show(b.dataset.coin);
        // Shareable: donate/#usdt opens with USDT selected.
        try { history.replaceState(null, '', b.dataset.coin === 'all' ? location.pathname : '#' + b.dataset.coin); } catch (e) { }
      });
    });
    show((location.hash || '').slice(1).toLowerCase() || 'all');
  })();

  // Copy buttons. Falls back to selecting the text where the clipboard API is missing.
  document.querySelectorAll('.copy').forEach(function (btn) {
    var label = btn.textContent;
    btn.addEventListener('click', function () {
      var code = document.getElementById(btn.dataset.target);
      var text = code.textContent.trim();
      var done = function () {
        btn.textContent = 'copied';
        btn.classList.add('done');
        setTimeout(function () { btn.textContent = label; btn.classList.remove('done'); }, 1600);
      };
      var select = function () {
        var r = document.createRange();
        r.selectNodeContents(code);
        var s = window.getSelection();
        s.removeAllRanges();
        s.addRange(r);
        btn.textContent = 'selected, press copy';
      };
      if (navigator.clipboard && window.isSecureContext) {
        navigator.clipboard.writeText(text).then(done, select);
      } else {
        select();
      }
    });
  });
</script>
</body>
</html>
`;
  fs.writeFileSync(out, html);
  console.log('wrote', out, html.length, 'bytes');
})();
