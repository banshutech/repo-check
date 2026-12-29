# TypeScript コーディング規約

[Google TypeScript Style Guide](https://google.github.io/styleguide/tsguide.html) に合わせる。TypeScript には、言語公式のスタイルガイドがない。

コメントだけは、Rust や Python と同じ独自の規約にし、ツールが読むものだけを書けるようにする。ガイドは、公開するものの JSDoc を求めている。

## ガイドの項目と検査

[`oxlint` のルール](../crates/tools/src/typescript/oxlint.json)は、ガイドに根拠があるものと、不具合を見つけるものだけを選ぶ。不具合を見つけるルールは、`oxlint` の `correctness`（書き方だけを変える2つは除く）と、`typescript/no-misused-promises`。ガイドが許している書き方まで禁止するルールは使わない。

| ガイドの項目                                                                                                                | 検査                                                                                                                                                                                                                                                                                         |
| --------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [Whitespace characters](https://google.github.io/styleguide/tsguide.html#whitespace-characters)                             | `oxfmt`、`no-irregular-whitespace`                                                                                                                                                                                                                                                           |
| [Exports](https://google.github.io/styleguide/tsguide.html#exports)                                                         | `import/no-default-export`（ツールが求める `*.config.*` と、`.d.ts` は除く）、`import/no-mutable-exports`、`typescript/no-extraneous-class`                                                                                                                                                  |
| [Import and export type](https://google.github.io/styleguide/tsguide.html#import-and-export-type)                           | [`inline-import-type`](#inline-import-type)、`typescript/consistent-type-exports`                                                                                                                                                                                                            |
| [Use modules not namespaces](https://google.github.io/styleguide/tsguide.html#use-modules-not-namespaces)                   | `typescript/no-namespace`（`declare` は除く）、`typescript/no-require-imports`、`typescript/triple-slash-reference`                                                                                                                                                                          |
| [Local variable declarations](https://google.github.io/styleguide/tsguide.html#local-variable-declarations)                 | `no-var`、`one-var`、`prefer-const`                                                                                                                                                                                                                                                          |
| [Array literals](https://google.github.io/styleguide/tsguide.html#array-literals)                                           | `no-array-constructor`、`unicorn/new-for-builtins`、`unicorn/no-new-array`                                                                                                                                                                                                                   |
| [Object literals](https://google.github.io/styleguide/tsguide.html#object-literals)                                         | `guard-for-in`、`no-object-constructor`、`typescript/no-for-in-array`                                                                                                                                                                                                                        |
| [Classes](https://google.github.io/styleguide/tsguide.html#classes)                                                         | [`private-identifier`](#private-identifier)、[`static-this`](#static-this)、`no-extend-native`、`no-useless-constructor`、`typescript/explicit-member-accessibility`、`typescript/parameter-properties`、`typescript/prefer-readonly`                                                        |
| [Functions](https://google.github.io/styleguide/tsguide.html#functions)                                                     | `func-style`、`prefer-arrow-callback`、`prefer-rest-params`、`prefer-spread`、`typescript/unbound-method`                                                                                                                                                                                    |
| [Primitive literals](https://google.github.io/styleguide/tsguide.html#primitive-literals)                                   | [`decimal-parsing`](#decimal-parsing)、`no-extra-boolean-cast`、`no-implicit-coercion`、`no-multi-str`、`oxfmt`（引用符は `'`）                                                                                                                                                              |
| [Control structures](https://google.github.io/styleguide/tsguide.html#control-structures)                                   | `curly`、`no-cond-assign`                                                                                                                                                                                                                                                                    |
| [Exception handling](https://google.github.io/styleguide/tsguide.html#exception-handling)                                   | `no-empty`、`typescript/only-throw-error`、`typescript/prefer-promise-reject-errors`、`unicorn/throw-new-error`                                                                                                                                                                              |
| [Switch statements](https://google.github.io/styleguide/tsguide.html#switch-statements)                                     | `default-case`、`default-case-last`、`no-fallthrough`                                                                                                                                                                                                                                        |
| [Equality checks](https://google.github.io/styleguide/tsguide.html#equality-checks)                                         | `eqeqeq`（`null` との比較は除く）                                                                                                                                                                                                                                                            |
| [Type and non-nullability assertions](https://google.github.io/styleguide/tsguide.html#type-and-non-nullability-assertions) | `typescript/consistent-type-assertions`                                                                                                                                                                                                                                                      |
| [Disallowed features](https://google.github.io/styleguide/tsguide.html#disallowed-features)                                 | `no-debugger`、`no-eval`、`no-new-func`、`no-new-wrappers`、`no-with`、`oxc/no-const-enum`、`oxfmt`（文末の `;`）                                                                                                                                                                            |
| [Naming](https://google.github.io/styleguide/tsguide.html#naming)                                                           | [`misnamed-identifier`](#misnamed-identifier)                                                                                                                                                                                                                                                |
| [Type system](https://google.github.io/styleguide/tsguide.html#type-system)                                                 | [`nullable-alias`](#nullable-alias)、`typescript/array-type`、`typescript/consistent-type-definitions`、`typescript/explicit-module-boundary-types`、`typescript/no-empty-object-type`、`typescript/no-explicit-any`、`typescript/no-inferrable-types`、`typescript/no-wrapper-object-types` |
| [Toolchain requirements](https://google.github.io/styleguide/tsguide.html#toolchain-requirements)                           | `tsc`、[`comment`](#comment)（`@ts-ignore` などの禁止を含む）                                                                                                                                                                                                                                |

[`oxfmt` の設定](../crates/tools/src/typescript/oxfmt.json)は、引用符をガイドに合わせ、ほかは既定のままにする。1行の長さは、ガイドに決まりがないので、既定の100文字にする。

テストコード（`test`、`tests`、`__tests__` のフォルダにあるファイルと、`*.test.*`、`*.spec.*`）では、公開する関数の型注釈を検査しない。

## `oxlint` にない規約

<table>
<tr><th>規約</th><th>内容</th><th>根拠</th></tr>
<tr><td><a href="#comment"><code>comment</code></a></td><td>コメントと JSDoc を書かず、名前とコードで伝える。書けるのは、1行目の <code>#!</code> と、ツールが読む次のものだけ。<code>/// &lt;reference ... /&gt;</code>、<code>@deprecated</code>、<code>@internal</code>、<code>@jsx</code> などの JSX の指定、<code>@vitest-environment</code>、<code>@jest-environment</code>、<code>@__PURE__</code>、<code>@__NO_SIDE_EFFECTS__</code>、<code>@vite-ignore</code>、<code>webpackChunkName:</code> のような webpack と Turbopack の指定。</td><td>独自</td></tr>
<tr><td><a href="#decimal-parsing"><code>decimal-parsing</code></a></td><td>10進数の文字列は、<code>parseInt</code> や <code>parseFloat</code> ではなく <code>Number</code> で数にする。10進数でないときの <code>parseInt</code> は使える。</td><td><a href="https://google.github.io/styleguide/tsguide.html#coercing-to-numbers">Google TypeScript Style Guide</a></td></tr>
<tr><td><a href="#inline-import-type"><code>inline-import-type</code></a></td><td>型の中に <code>import('...')</code> を書かず、<code>import type</code> を使う。<code>.d.ts</code> は除く。</td><td><a href="https://google.github.io/styleguide/tsguide.html#dynamic-import-type">Google TypeScript Style Guide</a></td></tr>
<tr><td><a href="#misnamed-identifier"><code>misnamed-identifier</code></a></td><td>型の名前は <code>UpperCamelCase</code>、変数、引数、関数、クラスのメンバーは <code>lowerCamelCase</code>、<code>enum</code> の値は <code>CONSTANT_CASE</code> にする。モジュールの <code>const</code> と <code>static readonly</code> は、<code>CONSTANT_CASE</code> でもよい。<code>.tsx</code> のコンポーネントは <code>UpperCamelCase</code> でもよい。ほかの型に合わせた名前と、外部のものを表す <code>declare</code> や <code>.d.ts</code> は除く。</td><td><a href="https://google.github.io/styleguide/tsguide.html#rules-by-identifier-type">Google TypeScript Style Guide</a></td></tr>
<tr><td><a href="#nullable-alias"><code>nullable-alias</code></a></td><td>型の別名に <code>null</code> と <code>undefined</code> を入れず、別名を使う場所に書く。</td><td><a href="https://google.github.io/styleguide/tsguide.html#nullableundefined-type-aliases">Google TypeScript Style Guide</a></td></tr>
<tr><td><a href="#private-identifier"><code>private-identifier</code></a></td><td><code>#</code> で始まる名前を使わず、<code>private</code> を使う。</td><td><a href="https://google.github.io/styleguide/tsguide.html#no-private-fields">Google TypeScript Style Guide</a></td></tr>
<tr><td><a href="#static-this"><code>static-this</code></a></td><td><code>static</code> の中で <code>this</code> を使わず、クラスの名前を書く。</td><td><a href="https://google.github.io/styleguide/tsguide.html#avoid-static-this-references">Google TypeScript Style Guide</a></td></tr>
</table>

### comment

コメントと JSDoc を書かず、名前とコードで伝える。書けるのは、1行目の `#!` と、ツールが読む次のものだけ。`/// <reference ... />`、`@deprecated`、`@internal`、`@jsx` などの JSX の指定、`@vitest-environment`、`@jest-environment`、`@__PURE__`、`@__NO_SIDE_EFFECTS__`、`@vite-ignore`、`webpackChunkName:` のような webpack と Turbopack の指定。

悪い例:

```typescript
/** 半径から面積を求める。 */
export function area(radius: number): number {
  // 円周率を掛ける
  return radius * radius * Math.PI;
}
```

良い例:

```typescript
/** @deprecated `circleArea` を使う。 */
export function area(radius: number): number {
  return circleArea(radius);
}

export function circleArea(radius: number): number {
  return radius * radius * Math.PI;
}
```

### decimal-parsing

10進数の文字列は、`parseInt` や `parseFloat` ではなく `Number` で数にする。10進数でないときの `parseInt` は使える。

悪い例:

```typescript
export function readWidth(text: string): number {
  return parseInt(text, 10);
}
```

良い例:

```typescript
export function readWidth(text: string): number {
  const width = Number(text);
  if (!Number.isInteger(width)) {
    throw new Error(`not a width: ${text}`);
  }
  return width;
}

export function readColor(text: string): number {
  return parseInt(text, 16);
}
```

### inline-import-type

型の中に `import('...')` を書かず、`import type` を使う。`.d.ts` は除く。

悪い例:

```typescript
export function countPlugins(plugins: ReadonlyMap<string, import('bun').BunPlugin>): number {
  return plugins.size;
}
```

良い例:

```typescript
import type { BunPlugin } from 'bun';

export function countPlugins(plugins: ReadonlyMap<string, BunPlugin>): number {
  return plugins.size;
}
```

### misnamed-identifier

型の名前は `UpperCamelCase`、変数、引数、関数、クラスのメンバーは `lowerCamelCase`、`enum` の値は `CONSTANT_CASE` にする。モジュールの `const` と `static readonly` は、`CONSTANT_CASE` でもよい。`.tsx` のコンポーネントは `UpperCamelCase` でもよい。ほかの型に合わせた名前と、外部のものを表す `declare` や `.d.ts` は除く。

悪い例:

```typescript
export interface shape {
  sides: number;
}

export function count_sides(Shape: shape): number {
  return Shape.sides;
}
```

良い例:

```typescript
export interface Shape {
  sides: number;
}

export const MAX_SIDES = 12;

export function countSides(shape: Shape): number {
  return Math.min(shape.sides, MAX_SIDES);
}
```

### nullable-alias

型の別名に `null` と `undefined` を入れず、別名を使う場所に書く。

悪い例:

```typescript
export type Color = 'blue' | 'red' | undefined;

export function paint(color: Color): string {
  return color ?? 'none';
}
```

良い例:

```typescript
export type Color = 'blue' | 'red';

export function paint(color: Color | undefined): string {
  return color ?? 'none';
}
```

### private-identifier

`#` で始まる名前を使わず、`private` を使う。

悪い例:

```typescript
export class Counter {
  #count = 0;

  increase(): number {
    this.#count += 1;
    return this.#count;
  }
}
```

良い例:

```typescript
export class Counter {
  private count = 0;

  increase(): number {
    this.count += 1;
    return this.count;
  }
}
```

### static-this

`static` の中で `this` を使わず、クラスの名前を書く。

悪い例:

```typescript
export class Circle {
  private static readonly unit = 1;

  constructor(readonly radius: number) {}

  static createUnit(): Circle {
    return new Circle(this.unit);
  }
}
```

良い例:

```typescript
export class Circle {
  private static readonly unit = 1;

  constructor(readonly radius: number) {}

  static createUnit(): Circle {
    return new Circle(Circle.unit);
  }
}
```
