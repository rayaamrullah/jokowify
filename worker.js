const params = new URLSearchParams(self.location.search)
const scriptName = params.get("script") || "./jokowify.js"

try {
  const jokowifyModule = await import(scriptName)
  const wasmName = scriptName.replace(".js", "_bg.wasm")

  await jokowifyModule.default(wasmName)
} catch (e) {
  console.error("worker failed to initialize:", e)
  throw e
}
