# TypeScript conventions

Strict TypeScript settings and Oxlint's type-aware rules enforce most mechanical rules. The conventions below cover what the tooling does not catch.

- **Interfaces over types.** Use `interface` for object shapes; reserve `type` for unions, intersections, mapped/utility types, and function types. Enforced by `typescript/consistent-type-definitions`.
- **Prefer discriminated unions over enums.**
- **No type casts.** Track down the real type problem and fix it properly. If it is genuinely complex, raise it and ask for direction.
- **No `any` or non-null assertions (`!`).** Use optional chaining (`?.`), nullish coalescing (`??`), and narrowing instead. Enforced by `typescript/no-explicit-any` and `typescript/no-non-null-assertion`.
- **Prefer `satisfies` over type assertions** when checking a value against a type.
- **Validate external data at the boundary** before trusting it; do not assume untyped JSON, storage, URLs, or network responses match a declared type.
- **Early guards over nested or long conditionals.** Return, continue, or throw early; use as many separate early guards as readability needs. Avoid deep `if`/`else` chains.
- **Declare variables independently.** Split `let a, b` / `const a, b` into separate declarations. Enforced by `one-var`.
- **Surround multiline statements with blank lines.** A statement spanning more than one line — multiline calls, object/array literals, control-flow blocks, function declarations, multiline template literals — gets one blank line before and after; omit the blank line at a block edge. Two adjacent multiline statements are separated by exactly one blank line.
- **Prefer arrow functions for standalone helpers and callbacks.** Use `function` declarations only where hoisting or `this` requires them.
- **Avoid default exports.** Use named exports; keep a construct's exported type declarations next to the construct they describe (for example `IconName` beside `iconClasses`).
- **Svelte component props extend the base element's attributes.** Extend `HTMLAttributes`, `HTMLButtonAttributes`, or `HTMLInputAttributes` and spread the remaining attributes onto the element instead of redeclaring standard props. Use `Omit` only where a prop deliberately differs from the DOM contract (for example custom `onchange`/`oninput` callbacks or a narrowed `class` string).
- **Be conservative with comments and docstrings.** Prefer clear names and types over explanations. Docstrings describe how something is used, never internals. Inline comments explain only a non-obvious *why*.

```ts
function readConfig() {
  const config = {
    items: [],
  };

  if (!config) {
    return null;
  }

  return config;
}
```
