import { tsPlugin } from '@sveltejs/acorn-typescript';
import { Parser } from 'acorn';
import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';

interface SourcePosition {
  readonly line: number;
}

interface SourceLocation {
  readonly start: SourcePosition;
  readonly end: SourcePosition;
}

interface AstNode {
  readonly type: string;
  readonly start: number;
  readonly end: number;
  readonly loc?: SourceLocation | null;
  readonly body?: unknown;
  readonly consequent?: unknown;
}

interface CheckContext {
  readonly file: string;
  readonly lineOffset: number;
  readonly lines: readonly string[];
}

interface BlankCheck {
  readonly atEdge: boolean;
  readonly lineNumber: number;
  readonly message: string;
}

interface StatementEntry {
  readonly count: number;
  readonly index: number;
  readonly node: AstNode;
  readonly parentType: string;
}

const STATEMENT_TYPES = new Set(
  'ExpressionStatement ImportDeclaration VariableDeclaration ReturnStatement IfStatement ForStatement ForOfStatement ForInStatement WhileStatement DoWhileStatement SwitchStatement TryStatement ThrowStatement FunctionDeclaration ClassDeclaration ExportNamedDeclaration ExportDefaultDeclaration ExportAllDeclaration LabeledStatement'.split(
    ' ',
  ),
);

const SCRIPT_PATTERN = /<script[^>]*>(?<script>[\s\S]*?)<\/script>/gu;
const IGNORED_KEYS = new Set(['end', 'loc', 'range', 'start']);
const parser = Parser.extend(tsPlugin());

const collectFiles = (directory: string): string[] => {
  const entries = readdirSync(directory, { withFileTypes: true });
  const result: string[] = [];

  for (const entry of entries) {
    const path = join(directory, entry.name);

    if (entry.isDirectory()) {
      result.push(...collectFiles(path));
    } else {
      result.push(path);
    }
  }

  return result;
};

const isAstNode = (value: unknown): value is AstNode =>
  typeof value === 'object' &&
  value !== null &&
  'type' in value &&
  typeof value.type === 'string' &&
  'start' in value &&
  typeof value.start === 'number' &&
  'end' in value &&
  typeof value.end === 'number';

const childNodes = (value: unknown): AstNode[] => {
  if (!Array.isArray(value)) {
    return [];
  }

  const items: AstNode[] = [];

  for (const item of value) {
    if (isAstNode(item)) {
      items.push(item);
    }
  }

  return items;
};

const parseScript = (text: string): AstNode | undefined => {
  try {
    const ast: unknown = parser.parse(text, {
      ecmaVersion: 'latest',
      locations: true,
      sourceType: 'module',
    });

    return isAstNode(ast) ? ast : undefined;
  } catch {
    return undefined;
  }
};

const isBlank = (context: CheckContext, lineNumber: number): boolean => {
  const line = context.lines[lineNumber - 1];

  return line !== undefined && line.trim().length === 0;
};

const missingBlankIssues = (context: CheckContext, check: BlankCheck): string[] => {
  if (check.atEdge || isBlank(context, check.lineNumber)) {
    return [];
  }

  return [`${context.file}:${check.lineNumber} — ${check.message}`];
};

const statementLines = (
  context: CheckContext,
  node: AstNode,
): readonly [number, number] | undefined => {
  if (node.type === 'ImportDeclaration' || node.loc === undefined || node.loc === null) {
    return undefined;
  }

  const start = node.loc.start.line + context.lineOffset;
  const end = node.loc.end.line + context.lineOffset;

  return start === end ? undefined : [start, end];
};

const checkStatement = (context: CheckContext, entry: StatementEntry): string[] => {
  const { count, index, node, parentType } = entry;
  const lines = statementLines(context, node);

  if (lines === undefined) {
    return [];
  }

  const [start, end] = lines;
  const parentIsEdge = parentType === 'BlockStatement' || parentType === 'Program';

  const before = missingBlankIssues(context, {
    atEdge: index === 0 && parentIsEdge,
    lineNumber: start - 1,
    message: `add a blank line before multiline ${node.type}`,
  });

  const after = missingBlankIssues(context, {
    atEdge: index === count - 1 && parentIsEdge,
    lineNumber: end + 1,
    message: `add a blank line after multiline ${node.type}`,
  });

  return [...before, ...after];
};

const checkStatementList = (
  context: CheckContext,
  nodes: readonly AstNode[],
  parentType: string,
): string[] => {
  const statements: AstNode[] = [];

  for (const node of nodes) {
    if (STATEMENT_TYPES.has(node.type) || node.type === 'ImportDeclaration') {
      statements.push(node);
    }
  }

  const issues: string[] = [];

  for (const [index, node] of statements.entries()) {
    issues.push(
      ...checkStatement(context, {
        count: statements.length,
        index,
        node,
        parentType,
      }),
    );
  }

  return issues;
};

const collectDirectIssues = (context: CheckContext, node: AstNode): string[] => {
  if (node.type === 'Program' || node.type === 'BlockStatement') {
    return checkStatementList(context, childNodes(node.body), node.type);
  }

  if (node.type === 'SwitchCase') {
    return checkStatementList(context, childNodes(node.consequent), 'SwitchCase');
  }

  return [];
};

const astNodesFromValue = (value: unknown): AstNode[] => {
  if (Array.isArray(value)) {
    return childNodes(value);
  }

  return isAstNode(value) ? [value] : [];
};

const childAstNodes = (node: AstNode): AstNode[] => {
  const children: AstNode[] = [];

  for (const [key, value] of Object.entries(node)) {
    if (!IGNORED_KEYS.has(key)) {
      children.push(...astNodesFromValue(value));
    }
  }

  return children;
};

const collectNodeIssues = (context: CheckContext, node: AstNode): string[] => {
  const issues = collectDirectIssues(context, node);

  for (const child of childAstNodes(node)) {
    issues.push(...collectNodeIssues(context, child));
  }

  return issues;
};

const checkScript = (file: string, text: string, lineOffset: number): string[] => {
  const ast = parseScript(text);

  if (ast === undefined) {
    return [`${file}: could not parse script`];
  }

  const context: CheckContext = {
    file,
    lineOffset,
    lines: readFileSync(file, 'utf8').split(/\r?\n/u),
  };

  return collectNodeIssues(context, ast);
};

const checkFile = (file: string): string[] => {
  const content = readFileSync(file, 'utf8');

  if (!file.endsWith('.svelte')) {
    return checkScript(file, content, 0);
  }

  const issues: string[] = [];

  for (const match of content.matchAll(SCRIPT_PATTERN)) {
    const script = match.groups?.script ?? '';

    if (script.trim().length > 0) {
      const lineOffset = content.slice(0, match.index).split('\n').length - 1;

      issues.push(...checkScript(file, script, lineOffset));
    }
  }

  return issues;
};

const main = (): void => {
  const root = join(import.meta.dirname, '..');

  const files = [
    ...collectFiles(join(root, 'src')),
    ...collectFiles(join(root, 'scripts')),
    join(root, 'terrazzo.config.ts'),
    join(root, 'vite.config.ts'),
  ].filter(
    (file) =>
      (file.endsWith('.ts') && !file.endsWith('.d.ts') && !file.endsWith('.generated.ts')) ||
      file.endsWith('.svelte'),
  );

  const issues = files.flatMap((file) => checkFile(file));

  if (issues.length > 0) {
    process.stderr.write(
      `${issues.join('\n')}\n\nSurround multiline statements with blank lines; see .agents/conventions/typescript.md.\n`,
    );

    process.exitCode = 1;
  }
};

main();
