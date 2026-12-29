# solid-1x-compiler-wasm

The Solid 1.x Oxc compiler as one plain WebAssembly module, for hosts that
cannot ship a native addon for each platform.

- Target `wasm32-unknown-unknown`: no WASI, no threads and no imports, so the
  same file runs in Bun, Node and browsers on every operating system.
- It wraps the Node-free core (`dom-expressions-compiler` with default features
  off). The output is byte-identical to the native addon's.
- On an 8,806-file, 135 MB TSX corpus it took 10.5 s under Bun 1.5 against
  9.9 s for the native addon (single thread, one run).

```sh
rustup target add wasm32-unknown-unknown
./build.sh
```

```js
import { transform } from './index.mjs';

const { code, map } = transform(source, {
  filename: 'App.tsx',
  moduleName: 'solid-js/web',
  builtIns: ['For', 'Show'],
  contextToCustomElements: true,
  wrapConditionals: true,
  sourceMap: true,
});
```

Only DOM output and the options above are exposed. TypeScript syntax is kept
in the output, as in the native addon: strip it in a later step.
