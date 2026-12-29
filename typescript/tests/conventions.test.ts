import { afterAll, beforeAll, expect, test } from 'bun:test';
import { cpSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

import { plugin } from '../conventions';

interface Diagnostic {
  code: string;
  filename: string;
  labels: Array<{ span: { line: number } }>;
}

const PROJECT = join(import.meta.dir, '..');

const SETTINGS = join(PROJECT, '../crates/tools/src/typescript');

const DOCUMENT = readFileSync(join(PROJECT, '../docs/typescript-conventions.md'), 'utf8');

const NAMES = Object.keys(plugin.rules);

const SOURCES: Record<string, string> = {
  'comments.ts': `#!/usr/bin/env bun
/// <reference types="bun" />
/** @deprecated {@link b} */
/**
 * @deprecated x
 */
/** @internal */
/** @jsxImportSource preact */
// @vitest-environment jsdom
/* @__PURE__ */
/* #__NO_SIDE_EFFECTS__ */
/* @vite-ignore */
/* webpackChunkName: "a" */
export const a = ['// a', \`/* \${1} */\`, /[/*]/];
// a
/* a */
/** @deprecated a @param b */
/** @internal a */
// @ts-expect-error
// <reference types="bun" />
`,
  'components.tsx': `export function Panel({ user_id }: { user_id: string }): string {
  return user_id;
}
export const Button = (): string => '';
export const text = <p>// a{/* b */}</p>;
export function a(Bad: string): string { const Worse = Bad + 1; return Worse; }
`,
  'external.d.ts': `declare const a_b: import('bun').BunPlugin;
`,
  'names.ts': `import * as Library from 'library';
export const { Shorthand, long_name: longName } = Library;
export const Alias = Library.Alias;
export const items$ = [1].map((_, _index) => _index);
export class Text<T> implements Library.Shape {
  static readonly MAX_SIZE = 1;
  library_name = 1;
  constructor(private readonly size: T) {}
}
export class Label extends Library.Base { override base_name = 1; }
declare global { var __injected: string; }
export const Bad = 1;
export const { a: Worse } = Library;
export let MAX = 1;
export class Broken { _hidden = 1; NAME = 2; }
export enum Color { RED, Blue }
export type alias<item> = item;
try { Library.run(); } catch (Failure) {}
`,
  'numbers.ts': `export const a = [parseInt('f', 16), Number.parseInt('1', 2), Library.parseInt('1')];
export const b = parseInt('1');
export const c = Number.parseInt('1', 10);
export const d = Number.parseFloat('1');
`,
  'this.ts': `export class A {
  static a(): unknown { return function (this: string) { return this; }; }
  b = this;
  static c = (): unknown => this;
  static { this.c(); }
}
`,
};

let directory = '';
let diagnostics: Diagnostic[] = [];

beforeAll(() => {
  directory = mkdtempSync(join(tmpdir(), 'conventions-'));
  for (const name of ['conventions.js', 'conventions.json']) {
    cpSync(join(SETTINGS, name), join(directory, name));
  }
  cpSync(join(PROJECT, 'conventions.ts'), join(directory, 'conventions.ts'));
  mkdirSync(join(directory, 'sources'));
  const examples = NAMES.flatMap((name) => [
    [`${name}-bad.ts`, readExample(name, '悪い例')],
    [`${name}-good.ts`, readExample(name, '良い例')],
  ]);
  for (const [name, text] of [...Object.entries(SOURCES), ...examples]) {
    writeFileSync(join(directory, 'sources', name ?? ''), text ?? '');
  }
  const oxlint = join(PROJECT, 'node_modules/oxlint/bin/oxlint');
  const options = ['--config', '../conventions.json', '--format', 'json', '.'];
  const command = [process.execPath, oxlint, ...options];
  const result = Bun.spawnSync(command, { cwd: join(directory, 'sources') });
  ({ diagnostics } = JSON.parse(result.stdout.toString()) as { diagnostics: Diagnostic[] });
});

afterAll(() => {
  rmSync(directory, { recursive: true });
});

function readExample(name: string, title: string): string {
  const [, section = ''] = DOCUMENT.split(`\n### ${name}\n`);
  const [, block = ''] = section.split(`\n${title}:\n\n\`\`\`typescript\n`);
  const [code = ''] = block.split('```\n');
  return code;
}

function find(filename: string): string[] {
  const found = diagnostics.filter((diagnostic) => diagnostic.filename === filename);
  const places = found.map(({ code, labels }) => {
    const convention = /^conventions\((.+)\)$/.exec(code)?.[1] ?? code;
    return { convention, line: labels[0]?.span.line ?? 0 };
  });
  places.sort((left, right) => left.line - right.line);
  return places.map(({ convention, line }) => `${line}:${convention}`);
}

function at(convention: string, lines: number[]): string[] {
  return lines.map((line) => `${line}:${convention}`);
}

test('every convention is enabled and has a section and a row', () => {
  const settings = JSON.parse(readFileSync(join(SETTINGS, 'conventions.json'), 'utf8')) as {
    rules: Record<string, string>;
  };
  expect(Object.keys(settings.rules)).toEqual(NAMES.map((name) => `conventions/${name}`));
  const sections = DOCUMENT.split('\n### ').slice(1);
  expect(sections.map((section) => section.split('\n')[0] ?? '')).toEqual(NAMES);
  const rows = [
    ...DOCUMENT.matchAll(/<tr><td><a href="#(.+?)"><code>\1<\/code><\/a><\/td><td>(.+?)<\/td>/g),
  ];
  const contents = rows.map(([, , content = '']) =>
    content
      .replaceAll(/<\/?code>/g, '`')
      .replaceAll('&lt;', '<')
      .replaceAll('&gt;', '>'),
  );
  expect(contents).toEqual(sections.map((section) => section.split('\n')[2] ?? ''));
});

test.each(NAMES)('the examples of %s show only that convention', (name) => {
  expect(readExample(name, '悪い例')).not.toBe('');
  expect(readExample(name, '良い例')).not.toBe('');
  const broken = find(`${name}-bad.ts`).map((place) => place.split(':')[1]);
  expect([...new Set(broken)]).toEqual([name]);
  expect(find(`${name}-good.ts`)).toEqual([]);
});

test('only comments for tools are allowed', () => {
  expect(find('comments.ts')).toEqual(at('comment', [15, 16, 17, 18, 19, 20]));
});

test('components may have the names of types', () => {
  const names = at('misnamed-identifier', [6, 6]);
  expect(find('components.tsx')).toEqual([...at('comment', [5]), ...names]);
});

test('names that others decide are allowed', () => {
  expect(find('external.d.ts')).toEqual([]);
  const lines = [12, 13, 14, 15, 15, 16, 17, 17, 18];
  expect(find('names.ts')).toEqual(at('misnamed-identifier', lines));
});

test('numbers that are not decimal may be parsed', () => {
  expect(find('numbers.ts')).toEqual(at('decimal-parsing', [2, 3, 4]));
});

test('only the class itself may not be this', () => {
  expect(find('this.ts')).toEqual(at('static-this', [4, 5]));
});
