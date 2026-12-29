import type { Comment, Context, ESTree, Plugin, Rule } from '@oxlint/plugins';

const MESSAGES = {
  comment: 'コメントは禁止です。削除してください。',
  decimalParsing:
    '`parseInt` と `parseFloat` で10進数を読むのは禁止です。`Number` を使ってください。',
  inlineImportType: '型の中の `import()` は禁止です。`import type` を使ってください。',
  misnamedIdentifier: '名前の形が、種類に合っていません。',
  nullableAlias:
    '型の別名に `null` か `undefined` が入っています。別名を使う場所に書いてください。',
  privateIdentifier: '`#` で始まる名前は禁止です。`private` を使ってください。',
  staticThis: '`static` の中の `this` は禁止です。クラスの名前を書いてください。',
};

const COMMENTS_FOR_TOOLS = [
  /^\/\s*<reference\s[^>]*\/>\s*$/,
  /^[\s*]*@deprecated\b(?:\{@link\b|[^@])*$/,
  /^[\s*]*@internal[\s*]*$/,
  /^[\s*]*@jsx(?:Frag|ImportSource|Runtime)?\s+\S+[\s*]*$/,
  /^[\s*]*@(?:jest|vitest)-environment\s+\S+[\s*]*$/,
  /^\s*[#@]__(?:NO_SIDE_EFFECTS|PURE)__\s*$/,
  /^\s*@vite-ignore\s*$/,
  /^\s*(?:turbopack|webpack)[A-Z]\w*:/,
];

const LOWER_CAMEL_CASE = /^_?[a-z][A-Za-z0-9]*\$?$|^_[0-9]*$/;

const MEMBER_CASE = /^[a-z][A-Za-z0-9]*\$?$/;

const UPPER_CAMEL_CASE = /^[A-Z][A-Za-z0-9]*$/;

const CONSTANT_CASE = /^[A-Z][A-Z0-9]*(?:_[A-Z0-9]+)*$/;

type FunctionNode = ESTree.ArrowFunctionExpression | ESTree.Function;

type Member = ESTree.AccessorProperty | ESTree.MethodDefinition | ESTree.PropertyDefinition;

const comment: Rule = {
  create(context) {
    return {
      Program(): void {
        for (const found of context.sourceCode.getAllComments()) {
          if (!isForTools(found)) {
            context.report({ loc: found.loc, message: MESSAGES.comment });
          }
        }
      },
    };
  },
};

const decimalParsing: Rule = {
  create(context) {
    return {
      CallExpression(node): void {
        const name = readFunctionName(node.callee);
        const radix = node.arguments[1];
        const isDecimal = radix === undefined || (radix.type === 'Literal' && radix.value === 10);
        if (name === 'parseFloat' || (name === 'parseInt' && isDecimal)) {
          context.report({ node, message: MESSAGES.decimalParsing });
        }
      },
    };
  },
};

const inlineImportType: Rule = {
  create(context) {
    return {
      TSImportType(node): void {
        if (!isDeclarationFile(context)) {
          context.report({ node, message: MESSAGES.inlineImportType });
        }
      },
    };
  },
};

const misnamedIdentifier: Rule = {
  create(context) {
    const isJsx = context.filename.endsWith('.tsx');
    const check = (node: ESTree.Node, name: string, forms: readonly RegExp[]): void => {
      const isExternal = isDeclarationFile(context) || isAmbient(node);
      if (!isExternal && !forms.some((form) => form.test(name))) {
        context.report({ node, message: MESSAGES.misnamedIdentifier });
      }
    };
    const checkType = (id: ESTree.BindingIdentifier | null): void => {
      if (id !== null) {
        check(id, id.name, [UPPER_CAMEL_CASE]);
      }
    };
    const checkParameters = (node: FunctionNode): void => {
      for (const parameter of node.params) {
        for (const id of listNames(parameter)) {
          check(id, id.name, [LOWER_CAMEL_CASE]);
        }
      }
    };
    const checkFunction = (node: ESTree.Function): void => {
      if (node.id !== null) {
        const forms = isJsx ? [LOWER_CAMEL_CASE, UPPER_CAMEL_CASE] : [LOWER_CAMEL_CASE];
        check(node.id, node.id.name, forms);
      }
      checkParameters(node);
    };
    const checkMember = (node: Member): void => {
      if (node.computed || node.key.type !== 'Identifier' || followsAnotherType(node)) {
        return;
      }
      const isConstant = node.type === 'PropertyDefinition' && node.static && node.readonly;
      const forms = isConstant ? [MEMBER_CASE, CONSTANT_CASE] : [MEMBER_CASE];
      check(node.key, node.key.name, forms);
    };
    return {
      AccessorProperty: checkMember,
      ArrowFunctionExpression: checkParameters,
      CatchClause(node): void {
        for (const id of node.param === null ? [] : listNames(node.param)) {
          check(id, id.name, [LOWER_CAMEL_CASE]);
        }
      },
      ClassDeclaration(node): void {
        checkType(node.id);
      },
      ClassExpression(node): void {
        checkType(node.id);
      },
      FunctionDeclaration: checkFunction,
      FunctionExpression: checkFunction,
      MethodDefinition: checkMember,
      PropertyDefinition: checkMember,
      TSEnumDeclaration(node): void {
        checkType(node.id);
      },
      TSEnumMember(node): void {
        if (node.id.type === 'Identifier') {
          check(node.id, node.id.name, [CONSTANT_CASE]);
        }
      },
      TSInterfaceDeclaration(node): void {
        checkType(node.id);
      },
      TSTypeAliasDeclaration(node): void {
        checkType(node.id);
      },
      TSTypeParameter(node): void {
        checkType(node.name);
      },
      VariableDeclarator(node): void {
        const forms = [LOWER_CAMEL_CASE];
        if (isModuleConstant(node)) {
          forms.push(CONSTANT_CASE);
          if (isJsx) {
            forms.push(UPPER_CAMEL_CASE);
          }
        }
        for (const id of listNames(node.id)) {
          if (id.name !== readAliasedName(node.init)) {
            check(id, id.name, forms);
          }
        }
      },
    };
  },
};

const nullableAlias: Rule = {
  create(context) {
    return {
      TSTypeAliasDeclaration(node): void {
        const type = node.typeAnnotation;
        const types = type.type === 'TSUnionType' ? type.types : [type];
        const empty = types.find((part) =>
          ['TSNullKeyword', 'TSUndefinedKeyword'].includes(part.type),
        );
        if (empty !== undefined) {
          context.report({ node: empty, message: MESSAGES.nullableAlias });
        }
      },
    };
  },
};

const privateIdentifier: Rule = {
  create(context) {
    const check = (node: Member): void => {
      if (node.key.type === 'PrivateIdentifier') {
        context.report({ node: node.key, message: MESSAGES.privateIdentifier });
      }
    };
    return {
      AccessorProperty: check,
      MethodDefinition: check,
      PropertyDefinition: check,
    };
  },
};

const staticThis: Rule = {
  create(context) {
    return {
      ThisExpression(node): void {
        if (isInStatic(node)) {
          context.report({ node, message: MESSAGES.staticThis });
        }
      },
    };
  },
};

export const plugin: Plugin = {
  meta: { name: 'conventions' },
  rules: {
    comment,
    'decimal-parsing': decimalParsing,
    'inline-import-type': inlineImportType,
    'misnamed-identifier': misnamedIdentifier,
    'nullable-alias': nullableAlias,
    'private-identifier': privateIdentifier,
    'static-this': staticThis,
  },
};

function isForTools(found: Comment): boolean {
  if (found.type === 'Shebang') {
    return true;
  }
  return COMMENTS_FOR_TOOLS.some((form) => form.test(found.value));
}

function isDeclarationFile(context: Context): boolean {
  return /\.d\.[cm]?ts$/.test(context.filename);
}

function readFunctionName(callee: ESTree.Expression): string | null {
  if (callee.type === 'Identifier') {
    return callee.name;
  }
  if (callee.type !== 'MemberExpression' || callee.computed) {
    return null;
  }
  const isNumber = callee.object.type === 'Identifier' && callee.object.name === 'Number';
  return isNumber && callee.property.type === 'Identifier' ? callee.property.name : null;
}

function readAliasedName(value: ESTree.Expression | null): string | null {
  if (value?.type === 'Identifier') {
    return value.name;
  }
  const isProperty = value?.type === 'MemberExpression' && !value.computed;
  return isProperty && value.property.type === 'Identifier' ? value.property.name : null;
}

function isAmbient(node: ESTree.Node): boolean {
  for (let outer: ESTree.Node | null = node; outer !== null; outer = outer.parent) {
    if ('declare' in outer && outer.declare === true) {
      return true;
    }
  }
  return false;
}

function isModuleConstant(node: ESTree.VariableDeclarator): boolean {
  const declaration = node.parent;
  if (declaration.type !== 'VariableDeclaration' || declaration.kind !== 'const') {
    return false;
  }
  return ['ExportNamedDeclaration', 'Program'].includes(declaration.parent.type);
}

function followsAnotherType(node: Member): boolean {
  const owner = node.parent.parent;
  const isImplementing =
    owner !== null && 'implements' in owner && Boolean(owner.implements?.length);
  return node.override === true || isImplementing;
}

function listNames(pattern: ESTree.Node): ESTree.BindingIdentifier[] {
  switch (pattern.type) {
    case 'ArrayPattern':
      return pattern.elements.flatMap((element) => (element === null ? [] : listNames(element)));
    case 'AssignmentPattern':
      return listNames(pattern.left);
    case 'Identifier':
      return [pattern as ESTree.BindingIdentifier];
    case 'ObjectPattern':
      return pattern.properties.flatMap((property) => {
        if (property.type === 'RestElement') {
          return listNames(property);
        }
        return property.shorthand ? [] : listNames(property.value);
      });
    case 'RestElement':
      return listNames(pattern.argument);
    case 'TSParameterProperty':
      return listNames(pattern.parameter);
    default:
      return [];
  }
}

function isInStatic(node: ESTree.Node): boolean {
  let inner = node;
  for (let outer = node.parent; outer !== null; outer = outer.parent) {
    if (outer.type === 'StaticBlock') {
      return true;
    }
    if (outer.type === 'AccessorProperty' || outer.type === 'PropertyDefinition') {
      return outer.static && outer.value === inner;
    }
    if (outer.type === 'FunctionDeclaration' || outer.type === 'FunctionExpression') {
      return outer.parent.type === 'MethodDefinition' && outer.parent.static;
    }
    inner = outer;
  }
  return false;
}
