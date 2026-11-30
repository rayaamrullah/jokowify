// Generates donate/index.html: one self-contained file, QR codes inlined as SVG,
// so it can live on Arweave with nothing to fetch.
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
const EVM = '0x81c5f91830bf34f31fb6bac3ecf2984bd28f3332';
// `send` says what to send to this address for each coin filter. A card shows
// up under a filter only if it has an entry for that coin, so this table is
// the single source of truth for "USDT works on which networks". Keep it to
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
  const cards = [];
  for (const [i, w] of wallets.entries()) {
    let svg = await QR.toString(w.address, { type: 'svg', margin: 3, errorCorrectionLevel: 'M', color: { dark: '#0e0f13', light: '#ffffff' } });
    const title = w.network + (w.kind ? ` ${w.kind}` : '');
    svg = svg.replace('<svg ', `<svg role="img" aria-label="QR code for the ${esc(title)} address" `);
    const coins = Object.keys(w.send).filter(k => k !== 'all').join(' ');
    const sendAttrs = Object.entries(w.send).map(([k, v]) => `data-send-${k}="${esc(v)}"`).join(' ');
    cards.push(`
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
<meta name="description" content="Help jokowify get its own permanent name on ar.io.">
<meta name="theme-color" content="#0e0f13">
<meta name="color-scheme" content="dark">
<style>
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
    --ink: #1c1408;
    color-scheme: dark;
  }
  * { box-sizing: border-box; }
  html { -webkit-text-size-adjust: 100%; }
  body {
    margin: 0;
    background: var(--bg);
    color: var(--text);
    font: 16px/1.55 system-ui, -apple-system, "Segoe UI", Roboto, sans-serif;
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
  .wordmark { font-size: 19px; font-weight: 650; letter-spacing: -0.01em; color: var(--text); text-decoration: none; }
  header nav { display: flex; gap: 18px; font-size: 14px; }
  header nav a { color: var(--muted); text-decoration: none; }
  header nav a:hover { color: var(--text); }

  .intro { margin: 56px 0 32px; max-width: 62ch; }
  h1 { font-size: clamp(28px, 5vw, 40px); line-height: 1.15; letter-spacing: -0.02em; margin: 0 0 16px; text-wrap: balance; }
  .intro p { color: var(--soft); margin: 0 0 12px; }

  .goal {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(200px, 1fr));
    gap: 1px;
    background: var(--hairline);
    border: 1px solid var(--hairline);
    border-radius: 12px;
    overflow: hidden;
    margin: 0 0 16px;
  }
  .goal div { background: var(--surface); padding: 16px 18px; }
  .goal dt { font-size: 13px; color: var(--muted); }
  .goal dd { margin: 2px 0 0; font-size: 24px; font-weight: 650; font-variant-numeric: tabular-nums; }
  .goal dd small { display: block; font-size: 13px; font-weight: 400; color: var(--muted); }
  .goal .main dd { color: var(--accent); }
  .fineprint { font-size: 13px; color: var(--muted); margin: 0 0 48px; max-width: 70ch; }

  h2 { font-size: 20px; margin: 0 0 6px; letter-spacing: -0.01em; }
  .warn { color: var(--soft); margin: 0 0 20px; font-size: 15px; }

  .wallets { list-style: none; margin: 0; padding: 0; display: grid; gap: 12px; grid-template-columns: 1fr; }
  @media (min-width: 720px) { .wallets { grid-template-columns: 1fr 1fr; } }
  .wallet {
    display: grid;
    grid-template-columns: 132px 1fr;
    gap: 18px;
    align-items: center;
    background: var(--surface);
    border: 1px solid var(--hairline);
    border-radius: 12px;
    padding: 14px;
  }
  .qr { background: #fff; border-radius: 8px; line-height: 0; }
  .qr svg { width: 100%; height: auto; display: block; border-radius: 8px; }
  .meta { min-width: 0; }
  h3 { font-size: 16px; margin: 0 0 8px; }
  h3 em { font-style: normal; font-weight: 400; color: var(--soft); }
  h3 .send { display: block; font-size: 13px; font-weight: 400; color: var(--muted); }
  .filtered h3 .send { color: var(--accent-hi); }

  .filter { display: flex; flex-wrap: wrap; gap: 8px; margin: 0 0 12px; padding: 0; list-style: none; }
  .filter button {
    font: inherit;
    font-size: 14px;
    color: var(--soft);
    background: var(--surface);
    border: 1px solid var(--hairline);
    border-radius: 999px;
    padding: 7px 14px;
    min-height: 38px;
    cursor: pointer;
    transition: background-color 150ms ease-out, color 150ms ease-out, border-color 150ms ease-out;
  }
  .filter button:hover { background: var(--surface-hi); color: var(--text); }
  .filter button[aria-pressed="true"] { background: rgba(224, 164, 88, 0.16); border-color: rgba(224, 164, 88, 0.7); color: var(--accent-hi); }
  .hint { font-size: 14px; color: var(--soft); margin: 0 0 20px; min-height: 1.55em; }
  .wallet[hidden] { display: none; }
  @media (max-width: 420px) { .filter button { min-height: 44px; } }
  code {
    display: block;
    font: 13px/1.45 ui-monospace, "Cascadia Mono", "SFMono-Regular", Menlo, Consolas, monospace;
    color: var(--soft);
    overflow-wrap: anywhere;
    user-select: all;
    margin: 0 0 10px;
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
  @media (max-width: 420px) {
    .wallet { grid-template-columns: 1fr; }
    .qr { max-width: 220px; }
    .copy { min-height: 44px; width: 100%; }
  }

  footer { margin-top: 56px; padding-top: 20px; border-top: 1px solid var(--hairline); font-size: 14px; color: var(--muted); }
  footer p { margin: 0 0 6px; }
  @media (prefers-reduced-motion: reduce) { .copy { transition: none; } }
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
    <h1>Help jokowify get a name that lasts</h1>
    <p>jokowify already lives on Arweave, so the app itself can't disappear. What it doesn't have yet is a permanent address. Right now you reach it through jokowify.zone.id, which depends on a subdomain service staying around.</p>
    <p>The goal is <strong>jokowify.ar.io</strong>, an ArNS name that any ar.io gateway resolves. Bought outright, it never expires.</p>
  </section>

  <dl class="goal">
    <div class="main"><dt>Goal: jokowify.ar.io, bought for good</dt><dd>$24.84<small>≈ 26,608 ARIO, paid once, no renewals</small></dd></div>
  </dl>
  <p class="fineprint">Prices from console.ar.io on 30 November 2026. ArNS prices move with demand and with the ARIO price, so the real number on the day of purchase may differ.</p>

  <h2>Send a donation</h2>
  <p class="warn">Use the network named on the card. A coin sent on the wrong network can be lost for good.</p>
  <ul class="filter" aria-label="Filter addresses by coin">${COINS.map(c => `
    <li><button type="button" data-coin="${c.id}" aria-pressed="${c.id === 'all'}">${esc(c.label)}</button></li>`).join('')}
  </ul>
  <p class="hint" aria-live="polite">${esc(HINTS.all)}</p>
  <ul class="wallets">${cards.join('')}
  </ul>

  <footer>
    <p>Thank you. Every bit helps keep this silly thing alive.</p>
    <p>jokowify is a fork of <a href="https://github.com/Spu7Nix/obamify">obamify</a> by Spu7Nix. MIT licensed.</p>
  </footer>
</main>
<script>
  // Coin filter. Without JavaScript every card simply stays visible.
  (function () {
    var hints = ${JSON.stringify(HINTS)};
    var buttons = document.querySelectorAll('.filter button');
    var cards = document.querySelectorAll('.wallet');
    var hint = document.querySelector('.hint');
    var list = document.querySelector('.wallets');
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
