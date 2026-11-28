const params = new URLSearchParams(self.location.search)
const scriptName = params.get("script") || "./jokowify.js"
// The wasm filename hash differs from the JS hash, so the app passes it explicitly.
const wasmName = params.get("wasm") || scriptName.replace(".js", "_bg.wasm")

try {
  const jokowifyModule = await import(scriptName)
  await jokowifyModule.default({ module_or_path: wasmName })
} catch (e) {
  console.error("worker failed to initialize:", e)
  throw e
}
