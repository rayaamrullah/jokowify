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
const wallets = [
  { network: 'Solana', asset: 'SOL and SPL tokens', address: 'EnvdAZiMxkzew1cpBg5xqzkcMajRELXCFm1o4TspUvTT' },
  { network: 'Ethereum', asset: 'ETH and ERC-20', address: EVM },
  { network: 'Bitcoin', asset: 'Taproot', address: 'bc1p7l8d3eyuzknxgphc3gff0d32q44urkxyjw9kesjx68xdt42t6nkqfqnxkm' },
  { network: 'Bitcoin', asset: 'Native SegWit', address: 'bc1qv5n0u8g3qu2a26rz5xtvtjr6tgw3dw3hlx8sjv' },
  { network: 'BNB Chain', asset: 'BNB and BEP-20', address: EVM },
  { network: 'Base', asset: 'ETH and tokens on Base', address: EVM },
  { network: 'Polygon', asset: 'POL and tokens on Polygon', address: EVM },
];

const esc = s => s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');

(async () => {
  const cards = [];
  for (const [i, w] of wallets.entries()) {
    let svg = await QR.toString(w.address, { type: 'svg', margin: 3, errorCorrectionLevel: 'M', color: { dark: '#0e0f13', light: '#ffffff' } });
    svg = svg.replace('<svg ', `<svg role="img" aria-label="QR code for the ${esc(w.network)} ${esc(w.asset)} address" `);
    cards.push(`
      <li class="wallet">
        <div class="qr">${svg}</div>
        <div class="meta">
          <h3>${esc(w.network)} <span>${esc(w.asset)}</span></h3>
          <code id="a${i}">${esc(w.address)}</code>
          <button type="button" class="copy" data-target="a${i}" aria-label="Copy the ${esc(w.network)} address">copy address</button>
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
  h3 span { display: block; font-size: 13px; font-weight: 400; color: var(--muted); }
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
  <ul class="wallets">${cards.join('')}
  </ul>

  <footer>
    <p>Thank you. Every bit helps keep this silly thing alive.</p>
    <p>jokowify is a fork of <a href="https://github.com/Spu7Nix/obamify">obamify</a> by Spu7Nix. MIT licensed.</p>
  </footer>
</main>
<script>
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
