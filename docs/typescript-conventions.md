# TypeScript コーディング規約

[Google TypeScript Style Guide](https://google.github.io/styleguide/tsguide.html) に従う。TypeScript には言語公式のスタイルガイドがないため、Google のガイドを基準にする。

ただし、コメントについてはガイドに従わず、Rust や Python と同じ独自の規約を使う。ガイドは公開 API に JSDoc を書くよう求めているが、この規約では、ツールが読み取るコメントしか書けない。

## ガイドの項目と検査

[`oxlint` の設定](../crates/tools/src/typescript/oxlint.json)では、ガイドに根拠があるルールと、不具合を検出するルールだけを有効にし、ガイドが許可している書き方を禁止するルールは有効にしない。不具合を検出するルールとして有効にするのは、`correctness` カテゴリ（書き方だけを指摘する2つのルールは除く）と `typescript/no-misused-promises` である。

| ガイドの項目                                                                                                                | 検査                                                                                                                                                                                                                                                                                         |
| --------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [Whitespace characters](https://google.github.io/styleguide/tsguide.html#whitespace-characters)                             | `oxfmt`、`no-irregular-whitespace`                                                                                                                                                                                                                                                           |
| [Exports](https://google.github.io/styleguide/tsguide.html#exports)                                                         | `import/no-default-export`（ツールがデフォルトエクスポートを要求する `*.config.*` と、`.d.ts` は対象外）、`import/no-mutable-exports`、`typescript/no-extraneous-class`                                                                                                                      |
| [Import and export type](https://google.github.io/styleguide/tsguide.html#import-and-export-type)                           | [`inline-import-type`](#inline-import-type)、`typescript/consistent-type-exports`                                                                                                                                                                                                            |
| [Use modules not namespaces](https://google.github.io/styleguide/tsguide.html#use-modules-not-namespaces)                   | `typescript/no-namespace`（`declare` を付けた宣言は対象外）、`typescript/no-require-imports`、`typescript/triple-slash-reference`                                                                                                                                                            |
| [Local variable declarations](https://google.github.io/styleguide/tsguide.html#local-variable-declarations)                 | `no-var`、`one-var`、`prefer-const`                                                                                                                                                                                                                                                          |
| [Array literals](https://google.github.io/styleguide/tsguide.html#array-literals)                                           | `no-array-constructor`、`unicorn/new-for-builtins`、`unicorn/no-new-array`                                                                                                                                                                                                                   |
| [Object literals](https://google.github.io/styleguide/tsguide.html#object-literals)                                         | `guard-for-in`、`no-object-constructor`、`typescript/no-for-in-array`                                                                                                                                                                                                                        |
| [Classes](https://google.github.io/styleguide/tsguide.html#classes)                                                         | [`private-identifier`](#private-identifier)、[`static-this`](#static-this)、`no-extend-native`、`no-useless-constructor`、`typescript/explicit-member-accessibility`、`typescript/parameter-properties`、`typescript/prefer-readonly`                                                        |
| [Functions](https://google.github.io/styleguide/tsguide.html#functions)                                                     | `func-style`、`prefer-arrow-callback`、`prefer-rest-params`、`prefer-spread`、`typescript/unbound-method`                                                                                                                                                                                    |
| [Primitive literals](https://google.github.io/styleguide/tsguide.html#primitive-literals)                                   | [`decimal-parsing`](#decimal-parsing)、`no-extra-boolean-cast`、`no-implicit-coercion`、`no-multi-str`、`oxfmt`（引用符は `'`）                                                                                                                                                              |
| [Control structures](https://google.github.io/styleguide/tsguide.html#control-structures)                                   | `curly`、`no-cond-assign`                                                                                                                                                                                                                                                                    |
| [Exception handling](https://google.github.io/styleguide/tsguide.html#exception-handling)                                   | `no-empty`、`typescript/only-throw-error`、`typescript/prefer-promise-reject-errors`、`unicorn/throw-new-error`                                                                                                                                                                              |
| [Switch statements](https://google.github.io/styleguide/tsguide.html#switch-statements)                                     | `default-case`、`default-case-last`、`no-fallthrough`                                                                                                                                                                                                                                        |
| [Equality checks](https://google.github.io/styleguide/tsguide.html#equality-checks)                                         | `eqeqeq`（`null` との比較は対象外）                                                                                                                                                                                                                                                          |
| [Type and non-nullability assertions](https://google.github.io/styleguide/tsguide.html#type-and-non-nullability-assertions) | `typescript/consistent-type-assertions`                                                                                                                                                                                                                                                      |
| [Disallowed features](https://google.github.io/styleguide/tsguide.html#disallowed-features)                                 | `no-debugger`、`no-eval`、`no-new-func`、`no-new-wrappers`、`no-with`、`oxc/no-const-enum`、`oxfmt`（文末の `;`）                                                                                                                                                                            |
| [Naming](https://google.github.io/styleguide/tsguide.html#naming)                                                           | [`misnamed-identifier`](#misnamed-identifier)                                                                                                                                                                                                                                                |
| [Type system](https://google.github.io/styleguide/tsguide.html#type-system)                                                 | [`nullable-alias`](#nullable-alias)、`typescript/array-type`、`typescript/consistent-type-definitions`、`typescript/explicit-module-boundary-types`、`typescript/no-empty-object-type`、`typescript/no-explicit-any`、`typescript/no-inferrable-types`、`typescript/no-wrapper-object-types` |
| [Toolchain requirements](https://google.github.io/styleguide/tsguide.html#toolchain-requirements)                           | `tsc`、[`comment`](#comment)（`@ts-ignore` などの禁止を含む）                                                                                                                                                                                                                                |

[`oxfmt` の設定](../crates/tools/src/typescript/oxfmt.json)は、引用符だけをガイドに合わせ、ほかは既定値のままにする。1行の長さはガイドに規定がないため、既定値の100文字を使う。

テストコード（`test`、`tests`、`__tests__` のいずれかのフォルダにあるファイルと、`*.test.*`、`*.spec.*`）では、エクスポートする関数の型注釈を検査しない。

## `oxlint` の組み込みルールにない規約

<table>
<tr><th>規約</th><th>内容</th><th>根拠</th></tr>
<tr><td><a href="#comment"><code>comment</code></a></td><td>コメントと JSDoc は書かず、名前とコードで意図を伝える。例外として書けるのは、1行目の shebang（<code>#!</code>）と、ツールが読み取るコメントだけである。ツールが読み取るコメントは、<code>/// &lt;reference ... /&gt;</code>、<code>@deprecated</code>、<code>@internal</code>、<code>@jsx</code> などの JSX の指定、<code>@vitest-environment</code>、<code>@jest-environment</code>、<code>@__PURE__</code>、<code>@__NO_SIDE_EFFECTS__</code>、<code>@vite-ignore</code>、<code>webpackChunkName:</code> のような webpack と Turbopack の指定である。</td><td>独自</td></tr>
<tr><td><a href="#decimal-parsing"><code>decimal-parsing</code></a></td><td>10進数の文字列を数値に変換する場合は、<code>parseInt</code> や <code>parseFloat</code> ではなく <code>Number</code> を使う。10進数以外の文字列には、<code>parseInt</code> を使ってもよい。</td><td><a href="https://google.github.io/styleguide/tsguide.html#coercing-to-numbers">Google TypeScript Style Guide</a></td></tr>
<tr><td><a href="#inline-import-type"><code>inline-import-type</code></a></td><td>型の中に <code>import('...')</code> を書かず、<code>import type</code> でインポートする。<code>.d.ts</code> は対象外とする。</td><td><a href="https://google.github.io/styleguide/tsguide.html#dynamic-import-type">Google TypeScript Style Guide</a></td></tr>
<tr><td><a href="#misnamed-identifier"><code>misnamed-identifier</code></a></td><td>型の名前は <code>UpperCamelCase</code>、<code>enum</code> の値の名前は <code>CONSTANT_CASE</code> にする。変数、引数、関数、クラスのメンバーの名前は <code>lowerCamelCase</code> にする。ただし、モジュールレベルの <code>const</code> と <code>static readonly</code> のプロパティは <code>CONSTANT_CASE</code>、<code>.tsx</code> のコンポーネントは <code>UpperCamelCase</code> でもよい。<code>override</code> や <code>implements</code> などでほかの定義に合わせた名前と、外部の API を表す <code>declare</code> や <code>.d.ts</code> の宣言は対象外とする。</td><td><a href="https://google.github.io/styleguide/tsguide.html#rules-by-identifier-type">Google TypeScript Style Guide</a></td></tr>
<tr><td><a href="#nullable-alias"><code>nullable-alias</code></a></td><td>型エイリアスの定義に <code>null</code> や <code>undefined</code> を含めず、型エイリアスを使う側に書く。</td><td><a href="https://google.github.io/styleguide/tsguide.html#nullableundefined-type-aliases">Google TypeScript Style Guide</a></td></tr>
<tr><td><a href="#private-identifier"><code>private-identifier</code></a></td><td><code>#</code> で始まる名前ではなく、<code>private</code> 修飾子を使う。</td><td><a href="https://google.github.io/styleguide/tsguide.html#no-private-fields">Google TypeScript Style Guide</a></td></tr>
<tr><td><a href="#static-this"><code>static-this</code></a></td><td><code>static</code> メンバーの中では <code>this</code> を使わず、クラス名を書く。</td><td><a href="https://google.github.io/styleguide/tsguide.html#avoid-static-this-references">Google TypeScript Style Guide</a></td></tr>
</table>

### comment

コメントと JSDoc は書かず、名前とコードで意図を伝える。例外として書けるのは、1行目の shebang（`#!`）と、ツールが読み取るコメントだけである。ツールが読み取るコメントは、`/// <reference ... />`、`@deprecated`、`@internal`、`@jsx` などの JSX の指定、`@vitest-environment`、`@jest-environment`、`@__PURE__`、`@__NO_SIDE_EFFECTS__`、`@vite-ignore`、`webpackChunkName:` のような webpack と Turbopack の指定である。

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

10進数の文字列を数値に変換する場合は、`parseInt` や `parseFloat` ではなく `Number` を使う。10進数以外の文字列には、`parseInt` を使ってもよい。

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

型の中に `import('...')` を書かず、`import type` でインポートする。`.d.ts` は対象外とする。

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

型の名前は `UpperCamelCase`、`enum` の値の名前は `CONSTANT_CASE` にする。変数、引数、関数、クラスのメンバーの名前は `lowerCamelCase` にする。ただし、モジュールレベルの `const` と `static readonly` のプロパティは `CONSTANT_CASE`、`.tsx` のコンポーネントは `UpperCamelCase` でもよい。`override` や `implements` などでほかの定義に合わせた名前と、外部の API を表す `declare` や `.d.ts` の宣言は対象外とする。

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

型エイリアスの定義に `null` や `undefined` を含めず、型エイリアスを使う側に書く。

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

`#` で始まる名前ではなく、`private` 修飾子を使う。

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

`static` メンバーの中では `this` を使わず、クラス名を書く。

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
